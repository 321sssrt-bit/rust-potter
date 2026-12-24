//! 单文件离线 HTML 阅读器：内嵌全部 199 章、Rust 对照、全量预跑试演与故事簿。
use super::{book_cn, escape as esc};
use crate::{BOOK_TITLES, Event, Frame, House, Journey, Person, SceneRef, Status, TimeLoop};
use std::io::{self, Result, Write};

mod lab;
mod register;

/// 写出包含整部书及索引的单文件 HTML。章节锚点为 `#c{总回次}`，幕为 `#c{总回次}-s{幕号}`。
pub fn write(out: &mut impl Write, book: &Journey) -> io::Result<()> {
    let mut toolbar = String::from(include_str!("toolbar.html"));
    let mut jump = Vec::new();
    lab::jump_options(&mut jump, book)?;
    let mut presets = Vec::new();
    lab::presets(&mut presets, book)?;
    toolbar = toolbar
        .replace(
            "<!--JUMP_OPTIONS-->",
            &String::from_utf8(jump).map_err(|e| io::Error::other(e.to_string()))?,
        )
        .replace(
            "<!--PRESETS-->",
            &String::from_utf8(presets).map_err(|e| io::Error::other(e.to_string()))?,
        );

    writeln!(
        out,
        r##"<!doctype html>
<html lang="zh-Hans">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<meta name="description" content="哈利·波特 Rust 全七部重写：199 章正文、2,550 条可试演指令与离线故事簿。">
<title>哈利·波特 · Rust 七部全卷</title>
<style>{}</style>
</head>
<body>
{}
<main>"##,
        include_str!("reader.css"),
        toolbar
    )?;
    for r in &book.records {
        chapter(out, book, r)?;
    }
    writeln!(out, "</main>")?;
    register::write(out, book)?;
    writeln!(
        out,
        r#"<footer><p>哈利·波特 · Rust 全七部重写 · 七部 199 章</p></footer>
<script>{}</script>
</body></html>"#,
        include_str!("reader.js")
    )
}

fn chapter(out: &mut impl Write, book: &Journey, record: &crate::Record) -> io::Result<()> {
    let c = record.chapter;
    let n = c.number;
    let book_title = BOOK_TITLES[(c.book - 1) as usize];
    writeln!(
        out,
        r##"<article id="c{n}" data-number="{n}" data-book="{b}" data-bc="{b}.{bc}" aria-labelledby="title{n}">
<header class="mast">
<svg class="crest" viewBox="0 0 180 120" aria-hidden="true">
  <path d="M14 106 L14 74 L24 74 L24 58 L31 42 L38 58 L38 74 L52 74 L52 50 L64 50 L64 34 L73 16 L82 34 L82 50 L96 50 L96 68 L112 68 L112 44 L121 26 L130 44 L130 68 L146 68 L146 82 L166 82 L166 106 Z"/>
  <path d="M98 4 L90 16 L99 16 L93 28" class="bolt"/>
  <path d="M8 106 H172"/>
</svg>
<div class="heading">
<p class="folio">第{book_cn}部《{book_title}》 · {b}.{bc} · 总第{n}回</p>
<h1 id="title{n}" tabindex="-1">{title}</h1>
<p class="subtitle">{sub}</p>
</div>
</header><div class="leaf">"##,
        book_cn = book_cn(c.book),
        book_title = esc(book_title),
        b = c.book,
        bc = c.book_chapter,
        title = esc(c.title),
        sub = esc(c.subtitle)
    )?;
    for (i, f) in record.frames.iter().enumerate() {
        let k = i + 1;
        let at = SceneRef {
            number: n,
            book: c.book,
            book_chapter: c.book_chapter,
            scene: k,
            place: f.scene.place,
        };
        writeln!(
            out,
            r##"<section class="scene" id="c{n}-s{k}" tabindex="-1">
<h2><a href="#c{n}-s{k}"><span>{k:02}</span>{}</a></h2>"##,
            esc(at.place)
        )?;
        events(out, book, at, f)?;
        for p in f.scene.paragraphs {
            writeln!(out, "<p>{}</p>", esc(p))?;
        }
        writeln!(out, "</section>")?;
    }
    writeln!(out, r#"<nav class="turn" aria-label="第{n}章翻页">"#)?;
    if let Some(prev) = n.checked_sub(1).and_then(|m| book.record(m)) {
        writeln!(
            out,
            r##"<a href="#c{}"><small>← 上一章</small>{}</a>"##,
            prev.chapter.number,
            esc(prev.chapter.title)
        )?;
    } else {
        writeln!(out, "<span></span>")?;
    }
    if let Some(next) = n.checked_add(1).and_then(|m| book.record(m)) {
        writeln!(
            out,
            r##"<a href="#c{}"><small>下一章 →</small>{}</a>"##,
            next.chapter.number,
            esc(next.chapter.title)
        )?;
    } else {
        writeln!(
            out,
            r##"<a href="#c1"><small>全书完</small>回到开篇 ↺</a>"##
        )?;
    }
    writeln!(out, "</nav></div></article>")?;
    Ok(())
}

fn events(out: &mut impl Write, book: &Journey, at: SceneRef, f: &Frame) -> io::Result<()> {
    let s = &f.state;
    writeln!(
        out,
        r#"<aside aria-label="本幕 Rust 指令" class="trace"><header><span>Rust 对照</span><span>第 {} 幕 · {} 条指令</span></header>"#,
        at.scene,
        f.scene.events.len()
    )?;
    for (i, &(event, source)) in f.scene.events.iter().enumerate() {
        let (op, args) = source.split_at(source.find('(').unwrap_or(source.len()));
        writeln!(
            out,
            r#"<div class="instruction"><code><b>{}</b>{}</code>"#,
            esc(op),
            esc(args)
        )?;
        let link = match event {
            Event::起因(name) => book
                .threads()
                .iter()
                .find(|t| t.name == name && t.start == at)
                .and_then(|t| t.resolution.map(|(end, _)| ("后果", end))),
            Event::了结(name, _) => book
                .threads()
                .iter()
                .find(|t| t.name == name && t.resolution.is_some_and(|(end, _)| end == at))
                .map(|t| ("前因", t.start)),
            _ => None,
        };
        if let Some((what, to)) = link {
            write!(
                out,
                r##"<a class="thread-link" data-trace="1" href="#c{}-s{}">{what} · 第{}部第{}章</a>"##,
                to.number, to.scene, to.book, to.book_chapter
            )?;
        }
        lab::button(out, book, at, i + 1)?;
        writeln!(out, "</div>")?;
    }

    writeln!(
        out,
        r#"<details class="scene-state"><summary>幕末状态与未了伏笔</summary>"#
    )?;
    let scores = House::ALL
        .iter()
        .map(|&h| format!("{h} {}", s.house_cup().scores[h as usize]))
        .collect::<Vec<_>>()
        .join(" · ");
    let loop_desc = match s.time_loop() {
        TimeLoop::常态 => "常态".to_owned(),
        TimeLoop::回溯中 { hours } => format!("回溯中 {hours} 小时"),
    };
    writeln!(
        out,
        "<div class=\"state-line\">第 {} 学年 · {scores} · 时间环 {loop_desc}</div>",
        s.year()
    )?;
    writeln!(
        out,
        "<div class=\"state-line\">已毁魂器 {}/7 · 老魔杖效忠 {}</div>",
        s.destroyed_horcruxes().len(),
        esc(s.elder_master().unwrap_or("无"))
    )?;
    for &p in Person::ALL {
        let status = s.status(p);
        if status == Status::未现 {
            continue;
        }
        write!(
            out,
            "<div class=\"st-person\"><strong>{p}</strong>　{status}"
        )?;
        if let Some(face) = s.face(p) {
            write!(out, " · {}相", esc(face))?;
        }
        let spells: Vec<String> = s.known_spells(p).map(|sp| sp.to_string()).collect();
        if !spells.is_empty() {
            write!(out, "<small>{}</small>", esc(&spells.join("、")))?;
        }
        writeln!(out, "</div>")?;
    }
    let open: Vec<&str> = s.pending().iter().copied().collect();
    writeln!(
        out,
        "<div class=\"state-line pending-line\">未了伏笔（{}）　{}</div></details></aside>",
        open.len(),
        if open.is_empty() {
            "无".to_owned()
        } else {
            esc(&open.join("、")).into_owned()
        }
    )?;
    Ok(())
}

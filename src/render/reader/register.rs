//! 故事簿：七部目录、七大魂器与老魔杖、36 件器物、人物行迹、咒语表、前因后果与学院杯。
use super::{Event, Journey, Result, SceneRef, Write, esc};

pub(super) fn write(out: &mut impl Write, book: &Journey) -> Result<()> {
    writeln!(
        out,
        r#"
<dialog id="shelf" aria-label="目录与故事簿"></dialog>
<div id="register">
<header class="reg-head"><h2>哈利·波特 · 故事簿</h2><button type="button" class="close reg-close" aria-label="关闭">×</button>
<nav class="tabs" aria-label="查阅栏目">
<button type="button" data-tab="toc">目录</button>
<button type="button" data-tab="horcrux">魂器魔杖</button>
<button type="button" data-tab="items">器物</button>
<button type="button" data-tab="people">人物</button>
<button type="button" data-tab="spells">咒语</button>
<button type="button" data-tab="threads">伏笔</button>
<button type="button" data-tab="cup">学院杯</button>
<button type="button" data-tab="search">搜索</button>
</nav>
<input type="search" placeholder="筛选当前栏目" autocomplete="off" aria-label="筛选当前栏目或搜索全书">
<div class="note" aria-live="polite"></div></header>
<div class="listings">
<section id="toc"><h3>七部目录</h3>"#
    )?;
    for b in 1..=7u8 {
        let chapters: Vec<_> = book
            .records
            .iter()
            .filter(|r| r.chapter.book == b)
            .collect();
        writeln!(
            out,
            r#"<details class="volume" data-book="{b}" open><summary>第{b}部《{}》<small>{} 章</small></summary>"#,
            esc(crate::BOOK_TITLES[(b - 1) as usize]),
            chapters.len()
        )?;
        for r in chapters {
            let c = r.chapter;
            let n = c.number;
            writeln!(
                out,
                r##"<a class="entry chapter-link" href="#c{n}" data-ch="{n}" data-bc="{}.{}"><em>{}·{}</em><div>{}<small>总第{n}回 · {}</small></div></a>"##,
                c.book,
                c.book_chapter,
                c.book,
                c.book_chapter,
                esc(c.title),
                esc(c.subtitle)
            )?;
        }
        writeln!(out, "</details>")?;
    }

    writeln!(out, r#"</section><section id="horcrux"><h3>七大魂器</h3>"#)?;
    for &h in crate::Horcrux::ALL {
        if let Some((at, d)) = book.horcruxes().iter().find(|(_, d)| d.horcrux == h) {
            writeln!(out, r#"<div class="entry">"#)?;
            row(
                out,
                *at,
                &format!("{h}　已销毁"),
                &format!("{} · {}", d.destroyer, d.bane),
            )?;
            writeln!(out, "</div>")?;
        }
    }
    writeln!(out, "<h3>老魔杖效忠链</h3>")?;
    for (at, from, to) in book.wand_masters() {
        writeln!(out, r#"<div class="entry">"#)?;
        let label = match from {
            Some(old) => format!("{old} → {to}"),
            None => format!("初次认主 → {to}"),
        };
        row(out, *at, &label, "效忠变更")?;
        writeln!(out, "</div>")?;
    }
    writeln!(
        out,
        r#"<details class="entry"><summary>老魔杖物理交接<small>持有人账本</small></summary>"#
    )?;
    for m in book.transfers(crate::Artifact::老魔杖) {
        row(
            out,
            m.at,
            &format!("{} → {}", m.from.unwrap_or("入册"), m.to.unwrap_or("未知")),
            "物理交接",
        )?;
    }
    writeln!(out, "</details>")?;

    writeln!(
        out,
        r#"</section><section id="items"><h3>器物流转（{} 件）</h3>"#,
        crate::Artifact::ALL.len()
    )?;
    for &item in crate::Artifact::ALL {
        let moves: Vec<_> = book.transfers(item).collect();
        writeln!(
            out,
            r#"<details class="entry"><summary>{item}<small>{} 笔 · 终归 {}</small></summary>"#,
            moves.len(),
            esc(book.end.owner(item).unwrap_or("未入册"))
        )?;
        for m in moves {
            row(
                out,
                m.at,
                &format!(
                    "{} → {}",
                    m.from.unwrap_or("（新入册）"),
                    m.to.unwrap_or("（脱落）")
                ),
                "流转",
            )?;
        }
        writeln!(out, "</details>")?;
    }

    writeln!(out, r#"</section><section id="people"><h3>人物行迹</h3>"#)?;
    for &p in crate::Person::ALL {
        let status = book.end.status(p);
        let face = book
            .end
            .face(p)
            .map_or(String::new(), |f| format!(" · {f}相"));
        writeln!(
            out,
            r#"<details class="entry"><summary>{p}<small>{status}{face}</small></summary>"#
        )?;
        for (at, ev, code) in book.identities(p) {
            let label = match ev {
                Event::转身(_, a, b) => format!("{a} → {b}"),
                Event::饮复方汤剂(_, f) => format!("饮复方汤剂 · 易容为 {f}"),
                Event::药效消退(_) => "药效消退 · 恢复本相".to_owned(),
                _ => code.to_owned(),
            };
            row(out, at, &label, "身份/易容")?;
        }
        let spells: Vec<String> = book.end.known_spells(p).map(|s| s.to_string()).collect();
        if !spells.is_empty() {
            writeln!(
                out,
                r#"<p class="mini-note">终局已会：{}</p>"#,
                esc(&spells.join("、"))
            )?;
        }
        writeln!(out, "</details>")?;
    }

    writeln!(out, r#"</section><section id="spells"><h3>咒语表</h3>"#)?;
    for &sp in crate::Spell::ALL {
        let history: Vec<_> = book.spell_history(sp).collect();
        writeln!(
            out,
            r#"<details class="entry"><summary>{sp}<small>{} 条记录</small></summary>"#,
            history.len()
        )?;
        for (at, who, ev, _) in history {
            let verb = match ev {
                Event::习得(..) => "习得",
                Event::施咒(..) => "施咒",
                _ => continue,
            };
            row(out, at, &format!("{who} · {verb}"), "咒语")?;
        }
        writeln!(out, "</details>")?;
    }

    writeln!(out, r#"</section><section id="threads"><h3>前因后果</h3>"#)?;
    for t in book.threads() {
        writeln!(out, r#"<div class="entry thread-entry">"#)?;
        row(out, t.start, t.name, "起因")?;
        if let Some((at, end)) = t.resolution {
            row(out, at, &format!("→ {end}"), "后果")?;
            writeln!(
                out,
                r##"<div class="cross-links"><a href="#c{}-s{}">↑ 起点</a><a href="#c{}-s{}">↓ 结局</a></div>"##,
                t.start.number, t.start.scene, at.number, at.scene
            )?;
        } else {
            writeln!(out, r#"<p class="mini-note">→ 未了结</p>"#)?;
        }
        writeln!(out, "</div>")?;
    }

    writeln!(out, r#"</section><section id="cup"><h3>七学年学院杯</h3>"#)?;
    for year in 1..=7u8 {
        match book
            .end
            .house_cup()
            .champions
            .iter()
            .find(|&&(y, _)| y == year)
        {
            Some(&(_, h)) => writeln!(
                out,
                r#"<div class="entry cup-row"><strong>第{year}学年</strong><span>{h}</span></div>"#
            )?,
            None => writeln!(
                out,
                r#"<div class="entry cup-row"><strong>第{year}学年</strong><span>无颁杯事件记录</span></div>"#
            )?,
        }
    }
    writeln!(
        out,
        r#"<h3>魁地奇赛果（{} 场）</h3>"#,
        book.end.quidditch().results.len()
    )?;
    for m in &book.end.quidditch().results {
        writeln!(
            out,
            r#"<div class="entry match-row"><strong>{} {} : {} {}</strong><small>抓飞贼：{}（{}） · 胜方：{}</small></div>"#,
            esc(m.home),
            m.home_score,
            m.away_score,
            esc(m.away),
            esc(m.snitch_team),
            esc(m.seeker),
            esc(m.winner)
        )?;
    }
    writeln!(
        out,
        r#"</section><section id="search"><h3>全文搜索</h3><div id="search-results"></div></section>
</div></div>"#
    )
}

fn row(out: &mut impl Write, at: SceneRef, label: &str, tag: &str) -> Result<()> {
    writeln!(
        out,
        r##"<a class="sub" href="#c{}-s{}">{}<small>{} · 第{}部第{}章（总第{}回） · {}</small></a>"##,
        at.number,
        at.scene,
        esc(label),
        tag,
        at.book,
        at.book_chapter,
        at.number,
        esc(at.place)
    )
}

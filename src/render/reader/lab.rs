//! 导出时由 Rust 对全书每条指令调用 `rehearse` 并预埋结果；网页只负责展示，不另写状态规则。
use super::{Journey, Result, SceneRef, Write, esc};
use crate::{Event, Horcrux, House, Person, Rehearsal, State, TimeLoop, Verdict};

/// 提取该指令直接牵动的一项状态字段，取自 `rehearse` 真实快照。
fn fact(event: Event, s: &State) -> (String, String) {
    use Event::*;
    match event {
        转身(p, ..) => (format!("{p} · 身份"), s.status(p).to_string()),
        饮复方汤剂(p, _) | 药效消退(p) => (
            format!("{p} · 易容"),
            s.face(p).unwrap_or("本相").to_owned(),
        ),
        习得(p, sp) | 施咒(p, sp) => (
            format!("{p} · {sp}"),
            if s.knows(p, sp) {
                "已学会"
            } else {
                "未学会"
            }
            .to_owned(),
        ),
        得物(item, _) | 易手(item, ..) | 动用(item, _) => (
            format!("{item} · 持有人"),
            s.owner(item).unwrap_or("未入册").to_owned(),
        ),
        起因(name) => (
            format!("伏笔「{name}」"),
            if s.pending().contains(name) {
                "已埋下 · 未结"
            } else {
                "未埋下"
            }
            .to_owned(),
        ),
        了结(name, _) => (
            format!("伏笔「{name}」"),
            if s.pending().contains(name) {
                "仍未结"
            } else {
                "已了结"
            }
            .to_owned(),
        ),
        学年(..) => ("当前学年".into(), format!("第 {} 学年", s.year())),
        加分(h, ..) | 扣分(h, ..) | 颁学院杯(h) => {
            let wins = s
                .house_cup()
                .champions
                .iter()
                .filter(|&&(_, champ)| champ == h)
                .count();
            (
                format!("学院杯 · {h}"),
                format!("{} 分 · 冠军 {wins} 次", s.house_cup().scores[h as usize]),
            )
        }
        开赛(..) | 进球(..) | 捕飞贼(..) => {
            let q = s.quidditch();
            let value = if let Some((h, a, hs, aws)) = q.active {
                format!("{h} {hs} : {aws} {a}")
            } else if let Some(last) = q.results.last() {
                format!(
                    "{} {} : {} {}",
                    last.home, last.home_score, last.away_score, last.away
                )
            } else {
                "尚未开赛".to_owned()
            };
            ("魁地奇比分".into(), value)
        }
        拨动时间(..) | 闭合时间环(..) => (
            "时间转换器".into(),
            match s.time_loop() {
                TimeLoop::常态 => "常态".to_owned(),
                TimeLoop::回溯中 { hours } => format!("回溯中 · {hours} 小时"),
            },
        ),
        魔杖认主(_) | 魔杖易主(..) => (
            "老魔杖 · 效忠主人".into(),
            s.elder_master().unwrap_or("无").to_owned(),
        ),
        毁魂(h, ..) => (
            format!("魂器 · {h}"),
            format!(
                "{}（全书已毁 {}/7）",
                if s.destroyed_horcruxes().contains_key(&h) {
                    "已销毁"
                } else {
                    "未销毁"
                },
                s.destroyed_horcruxes().len()
            ),
        ),
        终局对决 => (
            "终局对决".into(),
            if s.final_duel_won() {
                "已分出胜负 · 胜"
            } else {
                "尚未分出胜负"
            }
            .to_owned(),
        ),
    }
}

/// 八个经典名场面的编号（1..=8）。
fn preset_kind(book: u8, bc: u8, event: Event) -> Option<u8> {
    use Event::*;
    match (book, bc, event) {
        (1, 17, 加分(House::格兰芬多, 10, _)) => Some(1),
        (2, 17, 毁魂(Horcrux::日记, ..)) => Some(2),
        (3, 21, 拨动时间(..)) => Some(3),
        (4, 8, 捕飞贼(..)) => Some(4),
        (4, 35, 药效消退(Person::小巴蒂)) => Some(5),
        (6, 27, 魔杖易主(_, "德拉科")) => Some(6),
        (7, 23, 魔杖易主("德拉科", "哈利")) => Some(7),
        (7, 36, 毁魂(Horcrux::纳吉尼, ..)) => Some(8),
        _ => None,
    }
}

fn preset_label(kind: u8) -> &'static str {
    match kind {
        1 => "1.17 纳威加分",
        2 => "2.17 毁魂日记",
        3 => "3.21 拨动时间",
        4 => "4.8 世界杯飞贼",
        5 => "4.35 药效消退",
        6 => "6.27 魔杖易主",
        7 => "7.23 庄园易主",
        8 => "7.36 斩纳吉尼",
        _ => "试演",
    }
}

fn variants(kind: Option<u8>, event: Event) -> Vec<(&'static str, Event)> {
    use Event::*;
    match (kind, event) {
        (Some(1), 加分(h, _, reason)) => vec![
            ("改加 5 分", 加分(h, 5, reason)),
            ("改加给斯莱特林", 加分(House::斯莱特林, 10, reason)),
        ],
        (Some(2), 毁魂(h, _, bane)) => vec![("改用别人持毒牙", 毁魂(h, "罗恩", bane))],
        (Some(4), 捕飞贼(..)) => {
            vec![("改为爱尔兰抓飞贼", 捕飞贼("爱尔兰", "爱尔兰找球手"))]
        }
        (Some(6), 魔杖易主(from, _)) => vec![("改易主斯内普", 魔杖易主(from, "斯内普"))],
        _ => Vec::new(),
    }
}

pub(super) fn button(
    out: &mut impl Write,
    book: &Journey,
    at: SceneRef,
    step: usize,
) -> Result<()> {
    let (n, k) = (at.number, at.scene);
    let Some(skip) = book.rehearse(n, k, step, None) else {
        return Ok(());
    };
    let kind = preset_kind(at.book, at.book_chapter, skip.original);
    write!(
        out,
        r#"<button type="button" class="try" id="c{n}-s{k}-e{step}" data-place="第{b}部第{bc}章（总第{n}回）第{k}幕 · {place} · 第{step}条""#,
        b = at.book,
        bc = at.book_chapter,
        place = esc(at.place)
    )?;
    write_verdict_attrs(
        out,
        &skip,
        skip.original,
        book.records.last().map_or(n, |r| r.chapter.number),
    )?;
    write!(out, ">试演</button>")?;

    for (caption, event) in variants(kind, skip.original) {
        if let Some(trial) = book.rehearse(n, k, step, Some(event)) {
            write!(
                out,
                r#"<span hidden class="alternative" data-caption="{caption}" data-expr="{}" "#,
                esc(&format!("{event:?}"))
            )?;
            write_verdict_attrs(
                out,
                &trial,
                event,
                book.records.last().map_or(n, |r| r.chapter.number),
            )?;
            write!(out, "></span>")?;
        }
    }
    Ok(())
}

fn write_verdict_attrs(
    out: &mut impl Write,
    trial: &Rehearsal,
    display_event: Event,
    last_chapter: u16,
) -> Result<()> {
    let (name, before) = fact(display_event, &trial.before);
    let (_, after) = fact(display_event, &trial.after);
    write!(
        out,
        r#"data-name="{}" data-before="{}" data-after="{}" data-count="{}" "#,
        esc(&name),
        esc(&before),
        esc(&after),
        trial.followed
    )?;
    match &trial.verdict {
        Verdict::Rejected(why) => write!(out, r#"data-result="reject" data-why="{}""#, esc(why)),
        Verdict::Conflict(err) => {
            write!(
                out,
                r#"data-result="conflict" data-where="c{}-s{}" data-stop="第{}部第{}章（总第{}回）第{}幕" data-code="{}" data-why="{}""#,
                err.chapter,
                err.scene,
                err.book,
                err.book_chapter,
                err.chapter,
                err.scene,
                esc(err.code),
                esc(&err.reason)
            )?;
            if err.step > 0 {
                write!(
                    out,
                    r#" data-line="c{}-s{}-e{}""#,
                    err.chapter, err.scene, err.step
                )?;
            }
            Ok(())
        }
        Verdict::Unfinished(why) => write!(
            out,
            r#"data-result="unfinished" data-where="c{last_chapter}" data-stop="总第{last_chapter}回末合卷终审" data-why="{}""#,
            esc(why)
        ),
        Verdict::Consistent => write!(out, r#"data-result="ok""#),
    }
}

/// 输出试演弹窗里的八个经典预设按钮。
pub(super) fn presets(out: &mut impl Write, book: &Journey) -> Result<()> {
    let mut found: [Option<String>; 8] = Default::default();
    for r in &book.records {
        for (si, frame) in r.frames.iter().enumerate() {
            for (ei, &(ev, _)) in frame.scene.events.iter().enumerate() {
                if let Some(kind) = preset_kind(r.chapter.book, r.chapter.book_chapter, ev)
                    && let Some(slot) = found.get_mut((kind - 1) as usize)
                    && slot.is_none()
                {
                    *slot = Some(format!("c{}-s{}-e{}", r.chapter.number, si + 1, ei + 1));
                }
            }
        }
    }
    for (idx, id) in found.iter().enumerate() {
        let kind = (idx + 1) as u8;
        match id {
            Some(id) => writeln!(
                out,
                r#"<button type="button" class="preset" data-target="{id}">{}</button>"#,
                preset_label(kind)
            )?,
            None => writeln!(
                out,
                r#"<span class="preset-missing">{}</span>"#,
                preset_label(kind)
            )?,
        }
    }
    Ok(())
}

/// 顶栏「跳章」下拉框的七部 `<optgroup>` 选项。
pub(super) fn jump_options(out: &mut impl Write, book: &Journey) -> Result<()> {
    for b in 1..=7u8 {
        writeln!(
            out,
            r#"<optgroup label="第{}部《{}》">"#,
            crate::render::book_cn(b),
            crate::render::escape(crate::BOOK_TITLES[(b - 1) as usize])
        )?;
        for r in book.records.iter().filter(|r| r.chapter.book == b) {
            let c = r.chapter;
            writeln!(
                out,
                r#"<option value="{}">{}</option>"#,
                c.number,
                esc(&format!("{}. {}", c.book_chapter, c.title))
            )?;
        }
        writeln!(out, "</optgroup>")?;
    }
    Ok(())
}

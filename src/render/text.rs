//! 命令行纯文本渲染：与网页、EPUB 读取同一个 `Journey`。
use super::{book_cn, numeral};
use crate::{
    Artifact, BOOK_TITLES, CLOSING_OWNERS, Event, Horcrux, House, Journey, Person, Record,
    SceneRef, Spell, State, Status, TimeLoop, Verdict,
};
use std::io::{self, Write};

pub fn toc(out: &mut impl Write, book: &Journey) -> io::Result<()> {
    for b in 1..=7u8 {
        writeln!(
            out,
            "\n第{}部《{}》",
            book_cn(b),
            BOOK_TITLES[(b - 1) as usize]
        )?;
        for r in book.records.iter().filter(|r| r.chapter.book == b) {
            let c = r.chapter;
            writeln!(
                out,
                "  {b}.{}　总第{:>3}回　{} · {}",
                c.book_chapter, c.number, c.title, c.subtitle
            )?;
        }
    }
    Ok(())
}

pub fn show(out: &mut impl Write, r: &Record, trace: bool) -> io::Result<()> {
    let c = r.chapter;
    writeln!(
        out,
        "\n第{}部《{}》第{}章（总第{}回）\n{} · {}\n",
        book_cn(c.book),
        BOOK_TITLES[(c.book - 1) as usize],
        c.book_chapter,
        c.number,
        c.title,
        c.subtitle
    )?;
    for (i, f) in r.frames.iter().enumerate() {
        let k = i + 1;
        writeln!(out, "〔第{k}幕 · {place}〕", place = f.scene.place)?;
        if trace {
            writeln!(
                out,
                "〔幕号坐标 {b}.{bc}.{k} / 总回坐标 {n}.{k}〕",
                b = c.book,
                bc = c.book_chapter,
                n = c.number
            )?;
        }
        writeln!(out)?;
        for p in f.scene.paragraphs {
            writeln!(out, "　　{p}\n")?;
        }
        if trace {
            for (step, &(_, code)) in f.scene.events.iter().enumerate() {
                let step = step + 1;
                writeln!(
                    out,
                    "    [{step}] {code}　（omit {b}.{bc}.{k}.{step} / {n}.{k}.{step}）",
                    b = c.book,
                    bc = c.book_chapter,
                    n = c.number
                )?;
            }
            brief_state(out, &f.state)?;
            writeln!(out)?;
        }
    }
    Ok(())
}

fn brief_state(out: &mut impl Write, s: &State) -> io::Result<()> {
    let faces: Vec<String> = Person::ALL
        .iter()
        .filter_map(|&p| s.face(p).map(|f| format!("{p}→{f}")))
        .collect();
    let elder = s.elder_master().unwrap_or("无");
    let loop_desc = match s.time_loop() {
        TimeLoop::常态 => "常态".to_owned(),
        TimeLoop::回溯中 { hours } => format!("回溯中 {hours} 小时"),
    };
    writeln!(
        out,
        "  幕末状态：学年 {} · 魂器已毁 {}/7 · 老魔杖主人 {elder} · 时间环 {loop_desc} · 未结伏笔 {} 条",
        s.year(),
        s.destroyed_horcruxes().len(),
        s.pending().len()
    )?;
    if !faces.is_empty() {
        writeln!(out, "  易容：{}", faces.join("、"))?;
    }
    let scores = House::ALL
        .iter()
        .map(|&h| format!("{h} {}", s.house_cup().scores[h as usize]))
        .collect::<Vec<_>>()
        .join(" · ");
    writeln!(out, "  学院杯：{scores}")
}

pub fn state(out: &mut impl Write, s: &State) -> io::Result<()> {
    let appeared = Person::ALL
        .iter()
        .filter(|&&p| s.status(p) != Status::未现)
        .count();
    writeln!(out, "〔学年与计时〕")?;
    writeln!(out, "学年：第 {} 学年", s.year())?;
    let loop_desc = match s.time_loop() {
        TimeLoop::常态 => "常态".to_owned(),
        TimeLoop::回溯中 { hours } => format!("回溯中（{hours} 小时）"),
    };
    writeln!(out, "时间转换器：{loop_desc}")?;

    writeln!(out, "\n〔人物身份与易容（已出场 {appeared} 人）〕")?;
    for &p in Person::ALL {
        let status = s.status(p);
        if status == Status::未现 {
            continue;
        }
        write!(out, "  {p}　{status}")?;
        if let Some(face) = s.face(p) {
            write!(out, "　易容为「{face}」")?;
        }
        writeln!(out, "　已会咒语 {} 个", s.known_spells(p).count())?;
    }

    writeln!(out, "\n〔学院杯〕")?;
    for &h in House::ALL {
        writeln!(out, "  {h}　当前积分 {}", s.house_cup().scores[h as usize])?;
    }
    let champs: Vec<String> = s
        .house_cup()
        .champions
        .iter()
        .map(|&(year, h)| format!("第{year}学年 {h}"))
        .collect();
    writeln!(
        out,
        "  已颁学院杯：{}",
        if champs.is_empty() {
            "无".to_owned()
        } else {
            champs.join("、")
        }
    )?;
    match s.quidditch().active {
        Some((home, away, hs, as_)) => {
            writeln!(out, "  进行中的魁地奇：{home} {hs} : {as_} {away}")?
        }
        None => writeln!(
            out,
            "  魁地奇：无进行中的比赛（已完赛 {} 场）",
            s.quidditch().results.len()
        )?,
    }

    writeln!(
        out,
        "\n〔魂器台账（已毁 {}/7）〕",
        s.destroyed_horcruxes().len()
    )?;
    for &h in Horcrux::ALL {
        match s.destroyed_horcruxes().get(&h) {
            Some(&(by, bane)) => writeln!(out, "  {h}　已毁　{by} · {bane}")?,
            None => writeln!(out, "  {h}　未毁")?,
        }
    }

    writeln!(out, "\n〔老魔杖〕")?;
    writeln!(
        out,
        "  效忠主人：{}　物理持有人：{}",
        s.elder_master().unwrap_or("无"),
        s.owner(Artifact::老魔杖).unwrap_or("未入册")
    )?;

    writeln!(out, "\n〔已入册器物归属〕")?;
    for (&item, &owner) in s.owners() {
        writeln!(out, "  {item}　{owner}")?;
    }
    for &(item, expected) in CLOSING_OWNERS {
        if s.owner(item).is_none() {
            writeln!(out, "  {item}　尚未入册（合卷应归 {expected}）")?;
        }
    }

    writeln!(out, "\n〔未结伏笔 {} 条〕", s.pending().len())?;
    if s.pending().is_empty() {
        writeln!(out, "  无")?;
    } else {
        for name in s.pending() {
            writeln!(out, "  · {name}")?;
        }
    }
    Ok(())
}

fn excerpt(text: &str, term: &str) -> Option<String> {
    let (left, right) = text.split_once(term)?;
    let prefix: String = left
        .chars()
        .rev()
        .take(14)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let suffix: String = right.chars().take(22).collect();
    let lead_ellipsis = left.chars().count() > 14;
    let tail_ellipsis = right.chars().count() > 22;
    Some(format!(
        "{}{}{}{}{}",
        if lead_ellipsis { "…" } else { "" },
        prefix,
        term,
        suffix,
        if tail_ellipsis { "…" } else { "" }
    ))
}

pub fn find(out: &mut impl Write, book: &Journey, term: &str) -> io::Result<usize> {
    let mut count = 0;
    for r in &book.records {
        let c = r.chapter;
        if c.title.contains(term) || c.subtitle.contains(term) {
            writeln!(
                out,
                "{}.{}（总{}回）　章名　{} · {}",
                c.book, c.book_chapter, c.number, c.title, c.subtitle
            )?;
            count += 1;
        }
        for (i, f) in r.frames.iter().enumerate() {
            let s = f.scene;
            let hit = s
                .paragraphs
                .iter()
                .copied()
                .chain(s.events.iter().map(|&(_, code)| code))
                .chain([s.place])
                .find_map(|text| excerpt(text, term));
            if let Some(snippet) = hit {
                writeln!(
                    out,
                    "{}.{}-{}（总{}回）　{}　{}",
                    c.book,
                    c.book_chapter,
                    i + 1,
                    c.number,
                    s.place,
                    snippet
                )?;
                count += 1;
            }
        }
    }
    writeln!(out, "共 {count} 处匹配")?;
    Ok(count)
}

fn write_at(out: &mut impl Write, at: SceneRef, label: &str) -> io::Result<()> {
    writeln!(out, "  {label}　{at}")
}

pub fn person(out: &mut impl Write, book: &Journey, who: Person) -> io::Result<()> {
    let end = &book.end;
    writeln!(out, "〔{who}〕终局身份：{}", end.status(who))?;
    match end.face(who) {
        Some(face) => writeln!(out, "终局易容：{face}")?,
        None => writeln!(out, "终局面貌：本相")?,
    }
    writeln!(out, "\n身份与易容行迹：")?;
    let mut id_count = 0;
    for (at, _, code) in book.identities(who) {
        write_at(out, at, code)?;
        id_count += 1;
    }
    if id_count == 0 {
        writeln!(out, "  无身份或易容变更记录")?;
    }

    writeln!(out, "\n咒语学习/施放全史：")?;
    let mut spell_count = 0;
    for (at, event, code) in book.events() {
        if let Some((p, _)) = event.spell_use()
            && p == who
        {
            write_at(out, at, code)?;
            spell_count += 1;
        }
    }
    if spell_count == 0 {
        writeln!(out, "  无咒语学习或施放记录")?;
    }
    let known: Vec<String> = end.known_spells(who).map(|s| s.to_string()).collect();
    writeln!(
        out,
        "\n终局已会咒语（{}）：{}",
        known.len(),
        if known.is_empty() {
            "无".to_owned()
        } else {
            known.join("、")
        }
    )
}

pub fn spell(out: &mut impl Write, book: &Journey, what: Spell) -> io::Result<()> {
    writeln!(out, "〔咒语 · {what}〕")?;
    let mut count = 0;
    for (at, who, event, code) in book.spell_history(what) {
        let verb = match event {
            Event::习得(..) => "习得",
            Event::施咒(..) => "施咒",
            _ => continue,
        };
        write_at(out, at, &format!("{who} · {verb}　{code}"))?;
        count += 1;
    }
    writeln!(out, "共 {count} 条记录")
}

pub fn artifact(out: &mut impl Write, book: &Journey, item: Artifact) -> io::Result<()> {
    writeln!(
        out,
        "〔器物 · {item}〕终局持有人：{}",
        book.end.owner(item).unwrap_or("未入册")
    )?;
    let mut count = 0;
    for m in book.transfers(item) {
        writeln!(
            out,
            "  {:>2}. {} → {}　{}",
            count + 1,
            m.from.unwrap_or("（新入册）"),
            m.to.unwrap_or("（脱落）"),
            m.at
        )?;
        count += 1;
    }
    if count == 0 {
        writeln!(out, "  全书中未发生得物或易手事件")?;
    } else {
        writeln!(out, "共 {count} 笔流转")?;
    }
    Ok(())
}

pub fn horcrux(out: &mut impl Write, book: &Journey) -> io::Result<()> {
    writeln!(
        out,
        "〔七大魂器销毁台账（已毁 {} / {}）〕",
        book.horcruxes().len(),
        Horcrux::ALL.len()
    )?;
    for (i, &h) in Horcrux::ALL.iter().enumerate() {
        match book.horcruxes().iter().find(|(_, d)| d.horcrux == h) {
            Some((at, d)) => writeln!(
                out,
                "  {}. {h}　执行者 {} · 销毁手段 {}　{}",
                i + 1,
                d.destroyer,
                d.bane,
                at
            )?,
            None => writeln!(out, "  {}. {h}　未销毁", i + 1)?,
        }
    }
    writeln!(out, "\n〔老魔杖效忠链〕")?;
    for (i, (at, from, to)) in book.wand_masters().iter().enumerate() {
        match from {
            Some(old) => writeln!(out, "  {}. {old} → {to}　{at}", i + 1)?,
            None => writeln!(out, "  {}. 初次认主 → {to}　{at}", i + 1)?,
        }
    }
    writeln!(
        out,
        "当前效忠主人：{}　物理持有人：{}",
        book.end.elder_master().unwrap_or("无"),
        book.end.owner(Artifact::老魔杖).unwrap_or("未入册")
    )
}

pub fn houses(out: &mut impl Write, book: &Journey) -> io::Result<()> {
    writeln!(out, "〔七学年学院杯冠军记录〕")?;
    for year in 1..=7u8 {
        match book
            .end
            .house_cup()
            .champions
            .iter()
            .find(|&&(y, _)| y == year)
        {
            Some(&(_, h)) => writeln!(out, "  第{year}学年　冠军：{h}")?,
            None => writeln!(out, "  第{year}学年　无颁学院杯事件记录")?,
        }
    }
    writeln!(
        out,
        "\n〔魁地奇赛果记录（共 {} 场）〕",
        book.end.quidditch().results.len()
    )?;
    for (i, m) in book.end.quidditch().results.iter().enumerate() {
        writeln!(
            out,
            "  {:>2}. {} {} : {} {}　抓飞贼：{}（{}）　胜方：{}",
            i + 1,
            m.home,
            m.home_score,
            m.away_score,
            m.away,
            m.snitch_team,
            m.seeker,
            m.winner
        )?;
    }
    Ok(())
}

pub fn threads(out: &mut impl Write, book: &Journey, word: &str) -> io::Result<()> {
    let mut count = 0;
    for t in book.threads() {
        let matched = word.is_empty()
            || t.name.contains(word)
            || t.resolution.is_some_and(|(_, end)| end.contains(word));
        if !matched {
            continue;
        }
        count += 1;
        writeln!(out, "  {count:>3}. {}　起因于 {}", t.name, t.start)?;
        match t.resolution {
            Some((at, end)) => writeln!(out, "       → {end}　{at}")?,
            None => writeln!(out, "       → 未了结")?,
        }
    }
    writeln!(out, "共 {count} 条伏笔链")
}

pub fn rehearsal(
    out: &mut impl Write,
    _book: &Journey,
    step: usize,
    t: &crate::Rehearsal,
) -> io::Result<()> {
    writeln!(
        out,
        "试演位置：第{}部第{}章（总第{}回）第{}幕 · {}",
        t.at.book, t.at.book_chapter, t.at.number, t.at.scene, t.at.place
    )?;
    writeln!(out, "原指令：  {}", t.source)?;
    writeln!(
        out,
        "原坐标：  部.章.幕.指令 = {}.{}.{}.{} ｜ 回.幕.指令 = {}.{}.{}",
        t.at.book, t.at.book_chapter, t.at.scene, step, t.at.number, t.at.scene, step
    )?;
    match &t.verdict {
        Verdict::Rejected(why) => {
            writeln!(out, "结果：Rejected（当场拒绝）")?;
            writeln!(out, "原因：{why}")?;
            writeln!(out, "之后又顺利执行了 {} 条指令", t.followed)
        }
        Verdict::Conflict(err) => {
            writeln!(out, "结果：Conflict（后续冲突）")?;
            writeln!(out, "之后又顺利执行了 {} 条指令", t.followed)?;
            write!(
                out,
                "第一处冲突：第{}部第{}章（总第{}回）第{}幕",
                err.book, err.book_chapter, err.chapter, err.scene
            )?;
            if err.step > 0 {
                write!(out, "第{}条指令", err.step)?;
            }
            writeln!(out)?;
            writeln!(out, "冲突指令：{}", err.code)?;
            writeln!(out, "冲突原因：{}", err.reason)?;
            writeln!(
                out,
                "定位提示：第{}部第{}章第{}幕，对应场景锚点 #c{}-s{}",
                err.book, err.book_chapter, err.scene, err.chapter, err.scene
            )
        }
        Verdict::Unfinished(why) => {
            writeln!(out, "结果：Unfinished（合卷未过）")?;
            writeln!(
                out,
                "之后又顺利执行了 {} 条指令（后文全部跑完，卡在合卷终审）",
                t.followed
            )?;
            writeln!(out, "原因：{why}")
        }
        Verdict::Consistent => {
            writeln!(out, "结果：Consistent（全部通过）")?;
            writeln!(
                out,
                "之后又顺利执行了 {} 条指令，并通过了合卷终审 finish()",
                t.followed
            )
        }
    }
}

/// 中文数字回次显示辅助。
pub fn chapter_label(number: u16) -> String {
    format!("第{}回", numeral(number))
}

//! 面向源码与状态调试的单文件离线页：嵌入 35 个真实 `.rs` 文件、199 章状态与全书删指令试演结果。
use std::collections::BTreeMap;
use std::io::{self, Write};

use crate::{
    Artifact, BOOK_TITLES, Horcrux, House, Journey, Person, Rehearsal, Spell, State, TimeLoop,
    Verdict,
};

mod json;
mod source;

use json::J;
use source::{BOOK_GROUP, EVENT_OPS, Snip};

fn merge(a: J, b: J) -> J {
    match (a, b) {
        (J::Obj(mut a), J::Obj(b)) => {
            a.extend(b);
            J::Obj(a)
        }
        _ => unreachable!("仅合并 JSON 对象"),
    }
}

fn state_json(s: &State) -> J {
    let mut people = J::obj();
    let mut faces = J::obj();
    let mut spells = J::obj();
    for &p in Person::ALL {
        let name = p.to_string();
        people = people.with(&name, s.status(p).to_string());
        if let Some(face) = s.face(p) {
            faces = faces.with(&name, face);
        }
        let learned: Vec<String> = s.known_spells(p).map(|sp| sp.to_string()).collect();
        if !learned.is_empty() {
            spells = spells.with(&name, J::Arr(learned.into_iter().map(J::from).collect()));
        }
    }
    let mut owners = J::obj();
    for (item, owner) in s.owners() {
        owners = owners.with(&item.to_string(), *owner);
    }
    let mut scores = J::obj();
    for &h in House::ALL {
        scores = scores.with(&h.to_string(), s.house_cup().scores[h as usize]);
    }
    let champions: Vec<J> = s
        .house_cup()
        .champions
        .iter()
        .map(|&(year, h)| J::Arr(vec![J::from(year), J::from(h.to_string())]))
        .collect();
    let q = s.quidditch();
    let active = q.active.map_or(J::Null, |(home, away, hs, aws)| {
        J::Arr(vec![
            J::from(home),
            J::from(away),
            J::from(hs),
            J::from(aws),
        ])
    });
    let last = q.results.last().map_or(J::Null, |m| {
        J::obj()
            .with("home", m.home)
            .with("away", m.away)
            .with("hs", m.home_score)
            .with("as", m.away_score)
            .with("winner", m.winner)
    });
    let time_loop = match s.time_loop() {
        TimeLoop::常态 => "常态".to_owned(),
        TimeLoop::回溯中 { hours } => format!("回溯中 · {hours} 小时"),
    };
    let horcruxes: Vec<J> = s
        .destroyed_horcruxes()
        .keys()
        .map(|h| J::from(h.to_string()))
        .collect();
    let pending: Vec<J> = s.pending().iter().map(|name| J::from(*name)).collect();
    J::obj()
        .with("year", s.year())
        .with("elder_master", s.elder_master())
        .with("horcruxes", J::Arr(horcruxes))
        .with(
            "house_cup",
            J::obj()
                .with("scores", scores)
                .with("champions", J::Arr(champions)),
        )
        .with(
            "quidditch",
            J::obj()
                .with("active", active)
                .with("last", last)
                .with("played", q.results.len()),
        )
        .with("time_loop", time_loop)
        .with("harry_survived_avada", s.harry_survived_avada())
        .with("final_duel_won", s.final_duel_won())
        .with("faces", faces)
        .with("people", people)
        .with("spells", spells)
        .with("owners", owners)
        .with("pending", J::Arr(pending))
}

struct ChapterIndex {
    locs: Vec<Vec<Vec<source::EventLoc>>>,
    file_of: Vec<&'static str>,
    line_of: Vec<usize>,
    folds_of: Vec<Vec<J>>,
}

struct FlatCall {
    ch: u16,
    bc: u8,
    file: &'static str,
    line: usize,
    op: String,
    code: &'static str,
}

fn build_index(book: &Journey, scanned: &[source::ScannedBook]) -> ChapterIndex {
    let mut locs = Vec::with_capacity(book.records.len());
    let mut file_of = Vec::with_capacity(book.records.len());
    let mut line_of = Vec::with_capacity(book.records.len());
    let mut folds_of = Vec::with_capacity(book.records.len());
    for r in &book.records {
        let num = r.chapter.number;
        let sc = scanned
            .iter()
            .find(|s| s.chapter_lines.iter().any(|(n, _)| *n == num))
            .expect("每章都能在某书稿文件中找到 回!");
        let (_, line) = sc
            .chapter_lines
            .iter()
            .find(|&&(n, _)| n == num)
            .copied()
            .unwrap();
        file_of.push(sc.path);
        line_of.push(line);
        let mut ch_locs = Vec::with_capacity(r.frames.len());
        let mut ch_folds = Vec::new();
        for (si, frame) in r.frames.iter().enumerate() {
            let mut scene_locs: Vec<source::EventLoc> = sc
                .events
                .iter()
                .filter(|e| e.chapter_num == num && e.scene == si + 1)
                .cloned()
                .collect();
            scene_locs.sort_by_key(|e| e.step);
            assert_eq!(
                scene_locs.len(),
                frame.scene.events.len(),
                "第{num}回第{}幕",
                si + 1
            );
            for (ei, (ev_loc, &(_, code))) in
                scene_locs.iter().zip(frame.scene.events.iter()).enumerate()
            {
                assert_eq!(ev_loc.step, ei + 1);
                assert!(ev_loc.end >= ev_loc.line);
                assert!(
                    code.starts_with(&ev_loc.op),
                    "指令 {code} 与源码 {} 不匹配",
                    ev_loc.op
                );
            }
            ch_locs.push(scene_locs);
            for f in sc
                .folds
                .iter()
                .filter(|f| f.chapter_num == num && f.scene == si + 1)
            {
                let chars: usize = frame
                    .scene
                    .paragraphs
                    .iter()
                    .map(|p| p.chars().count())
                    .sum();
                ch_folds.push(J::Arr(vec![
                    J::from(f.start),
                    J::from(f.end),
                    J::from(frame.scene.paragraphs.len()),
                    J::from(chars),
                ]));
            }
        }
        locs.push(ch_locs);
        folds_of.push(ch_folds);
    }
    ChapterIndex {
        locs,
        file_of,
        line_of,
        folds_of,
    }
}

fn trial_json(
    trial: &Rehearsal,
    ch_file: &str,
    ev_line: usize,
    ev_code: &str,
    index: &ChapterIndex,
    finish_line: usize,
) -> J {
    let base = |result: &str| {
        J::obj()
            .with("result", result)
            .with("followed", trial.followed)
    };
    match &trial.verdict {
        Verdict::Rejected(why) => base("rejected")
            .with("stop", "本条指令执行被拒绝")
            .with("where_file", ch_file)
            .with("where_line", ev_line)
            .with("code", ev_code)
            .with("why", why.as_str()),
        Verdict::Conflict(err) => {
            let chapter_idx = err.chapter.checked_sub(1).map(|n| n as usize);
            let found = chapter_idx
                .and_then(|n| index.locs.get(n))
                .and_then(|s| s.get(err.scene.checked_sub(1)?))
                .and_then(|e| e.get(err.step.checked_sub(1)?));
            let wf = chapter_idx
                .and_then(|n| index.file_of.get(n).copied())
                .unwrap_or(ch_file);
            let wl = found.map_or_else(
                || {
                    chapter_idx
                        .and_then(|n| index.line_of.get(n).copied())
                        .unwrap_or(ev_line)
                },
                |loc| loc.line,
            );
            base("conflict")
                .with(
                    "stop",
                    format!(
                        "{}.{}.{}.{}",
                        err.book, err.book_chapter, err.scene, err.step
                    ),
                )
                .with("where_file", wf)
                .with("where_line", wl)
                .with("code", err.code)
                .with("why", err.reason.as_str())
        }
        Verdict::Unfinished(why) => base("unfinished")
            .with("stop", "finish()")
            .with("where_file", "src/journey.rs")
            .with("where_line", finish_line)
            .with("code", "")
            .with("why", why.as_str()),
        Verdict::Consistent => base("consistent")
            .with("stop", "finish()")
            .with("where_file", ch_file)
            .with("where_line", ev_line)
            .with("code", ev_code)
            .with("why", "后续指令与 State::finish() 均通过"),
    }
}

fn event_variants() -> BTreeMap<&'static str, (String, usize)> {
    let mut out = BTreeMap::new();
    let lines: Vec<&str> = source::raw_file("src/rules.rs").lines().collect();
    let Some(e) = source::block("src/rules.rs", "pub enum Event") else {
        return out;
    };
    let start = e.line - 1;
    let end = (start + e.code.lines().count() + 2).min(lines.len());
    for name in EVENT_OPS {
        for (i, l) in lines.iter().enumerate().take(end).skip(start) {
            let t = l.trim();
            if let Some(rest) = t.strip_prefix(name)
                && (rest.starts_with('(') || rest.starts_with(','))
            {
                out.insert(name, (t.trim_end_matches(',').to_string(), i + 1));
                break;
            }
        }
    }
    out
}

fn str_list<I: Iterator<Item = String>>(iter: I) -> J {
    J::Arr(iter.map(J::from).collect())
}

fn data_json(book: &Journey) -> String {
    let scanned = source::scan_all_books();
    let index = build_index(book, &scanned);
    let snippets = source::snippets();
    let finish_line = snippets
        .iter()
        .find(|(k, _)| *k == "finish")
        .map_or(1, |(_, s)| s.line);

    let book_paths: Vec<&'static str> = source::FILES
        .iter()
        .filter(|(_, g, _)| *g == BOOK_GROUP)
        .map(|(p, _, _)| *p)
        .collect();
    let mut range_of: BTreeMap<&'static str, String> = BTreeMap::new();
    for path in &book_paths {
        let bcs: Vec<(u8, u8)> = book
            .records
            .iter()
            .filter(|r| index.file_of[r.chapter.number as usize - 1] == *path)
            .map(|r| (r.chapter.book, r.chapter.book_chapter))
            .collect();
        if let (Some(&(b, first)), Some(&(_, last))) = (bcs.first(), bcs.last()) {
            range_of.insert(path, format!("{b}.{first}–{last}"));
        }
    }

    let files: Vec<J> = source::FILES
        .iter()
        .map(|(path, group, text)| {
            let mut fold_rows = Vec::new();
            if *group == BOOK_GROUP {
                for (fs, fpath) in index.folds_of.iter().zip(&index.file_of) {
                    if fpath == path {
                        fold_rows.extend(fs.iter().cloned());
                    }
                }
            }
            J::obj()
                .with("path", *path)
                .with("group", *group)
                .with("range", range_of.get(path).map_or("", String::as_str))
                .with("text", *text)
                .with("folds", J::Arr(fold_rows))
        })
        .collect();

    let mut chapters = Vec::with_capacity(book.records.len());
    let mut all_flat: Vec<FlatCall> = Vec::with_capacity(2550);
    for r in &book.records {
        let c = r.chapter;
        let n = c.number;
        let ch_file = index.file_of[n as usize - 1];
        let ch_line = index.line_of[n as usize - 1];
        let st = state_json(&r.frames.last().expect("每章至少一幕").state);
        let scene_places: Vec<J> = r.frames.iter().map(|f| J::from(f.scene.place)).collect();
        let mut ev_items = Vec::new();
        for (si, frame) in r.frames.iter().enumerate() {
            for (ei, &(_, code)) in frame.scene.events.iter().enumerate() {
                let loc = &index.locs[n as usize - 1][si][ei];
                let op = loc.op.clone();
                all_flat.push(FlatCall {
                    ch: n,
                    bc: c.book_chapter,
                    file: ch_file,
                    line: loc.line,
                    op: op.clone(),
                    code,
                });
                let trial = book
                    .rehearse(n, si + 1, ei + 1, None)
                    .expect("回放已验证的指令都能试演");
                ev_items.push(
                    J::obj()
                        .with("op", op)
                        .with("scene", si + 1)
                        .with("step", ei + 1)
                        .with("line", loc.line)
                        .with("code", code)
                        .with(
                            "trial",
                            trial_json(&trial, ch_file, loc.line, code, &index, finish_line),
                        ),
                );
            }
        }
        let ch_obj = J::obj()
            .with("number", n)
            .with("book", c.book)
            .with("bc", c.book_chapter)
            .with("title", c.title)
            .with("book_title", BOOK_TITLES[(c.book - 1) as usize])
            .with("file", ch_file)
            .with("line", ch_line)
            .with("scenes", J::Arr(scene_places));
        chapters.push(merge(
            merge(ch_obj, st),
            J::obj().with("events", J::Arr(ev_items)),
        ));
    }

    let variants = event_variants();
    let arms = source::arms();
    let mut ops = Vec::with_capacity(EVENT_OPS.len());
    for name in EVENT_OPS {
        let arm = arms
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, s)| s)
            .expect("每个 Event 都有 act 分支");
        let matching: Vec<&FlatCall> = all_flat.iter().filter(|e| e.op == name).collect();
        let count = matching.len();
        let calls: Vec<J> = matching
            .into_iter()
            .take(30)
            .map(|e| {
                J::obj()
                    .with("ch", e.ch)
                    .with("bc", e.bc)
                    .with("file", e.file)
                    .with("line", e.line)
                    .with("code", e.code)
            })
            .collect();
        let (variant, variant_line) = variants
            .get(name)
            .cloned()
            .unwrap_or_else(|| (name.to_string(), 1));
        ops.push(
            J::obj()
                .with("name", name)
                .with("count", count)
                .with("variant", variant)
                .with("variant_line", variant_line)
                .with("act_line", arm.line)
                .with("arm", arm.json())
                .with("calls", J::Arr(calls)),
        );
    }

    let arm_snip =
        |name: &str| -> Snip { arms.iter().find(|(n, _)| *n == name).unwrap().1.clone() };
    let mech = |id: &str, title: &str, rel_ops: &[&str], snips: Vec<Snip>| {
        J::obj()
            .with("id", id)
            .with("title", title)
            .with("ops", rel_ops.to_vec())
            .with("snips", snips.iter().map(Snip::json).collect::<Vec<_>>())
    };
    let mechanisms = vec![
        mech(
            "permits",
            "Status::permits",
            &["转身"],
            vec![source::block("src/rules.rs", "pub fn permits").unwrap()],
        ),
        mech(
            "assert_spells",
            "const fn assert_spells",
            &["习得", "施咒"],
            vec![
                source::block("src/abilities.rs", "pub const fn assert_spells").unwrap(),
                source::block("src/abilities.rs", "pub const fn apply").unwrap(),
            ],
        ),
        mech(
            "house_cup",
            "HouseCup",
            &["加分", "扣分", "颁学院杯"],
            vec![
                source::block("src/rules.rs", "pub struct HouseCup").unwrap(),
                source::block("src/rules.rs", "impl HouseCup").unwrap(),
            ],
        ),
        mech(
            "quidditch",
            "Quidditch",
            &["开赛", "进球", "捕飞贼"],
            vec![
                source::block("src/rules.rs", "pub struct Quidditch").unwrap(),
                source::block("src/rules.rs", "impl Quidditch").unwrap(),
            ],
        ),
        mech(
            "time_loop",
            "TimeLoop",
            &["拨动时间", "闭合时间环"],
            vec![
                source::block("src/rules.rs", "pub enum TimeLoop").unwrap(),
                arm_snip("拨动时间"),
                arm_snip("闭合时间环"),
            ],
        ),
        mech(
            "horcrux_wand",
            "Horcrux & ElderWand",
            &["毁魂", "魔杖认主", "魔杖易主"],
            vec![
                source::block("src/rules.rs", "names! { pub enum Horcrux").unwrap(),
                source::block("src/rules.rs", "pub struct HorcruxDestruction").unwrap(),
                arm_snip("魔杖易主"),
                arm_snip("毁魂"),
            ],
        ),
        mech(
            "finish",
            "State::finish",
            &[],
            vec![source::block("src/journey.rs", "pub fn finish").unwrap()],
        ),
        mech(
            "rehearse",
            "Journey::rehearse",
            &[],
            vec![
                source::block("src/rehearsal.rs", "pub fn rehearse(").unwrap(),
                source::block("src/rehearsal.rs", "pub enum Verdict").unwrap(),
            ],
        ),
    ];

    let mut snips_obj = J::obj();
    for (key, snip) in &snippets {
        snips_obj = snips_obj.with(key, snip.json());
    }

    let catalog = J::obj()
        .with(
            "people",
            str_list(Person::ALL.iter().map(ToString::to_string)),
        )
        .with(
            "spells",
            str_list(Spell::ALL.iter().map(ToString::to_string)),
        )
        .with(
            "artifacts",
            str_list(Artifact::ALL.iter().map(ToString::to_string)),
        )
        .with(
            "houses",
            str_list(House::ALL.iter().map(ToString::to_string)),
        )
        .with(
            "horcruxes",
            str_list(Horcrux::ALL.iter().map(ToString::to_string)),
        );

    let root = J::obj()
        .with("files", J::Arr(files))
        .with("snips", snips_obj)
        .with("initial", state_json(&State::default()))
        .with("chapters", J::Arr(chapters))
        .with("ops", J::Arr(ops))
        .with("mechanisms", J::Arr(mechanisms))
        .with("catalog", catalog);
    let text = root.text();
    debug_assert!(!text.contains("</script>"));
    text
}

/// 写出单文件离线代码展示页（内嵌源码、状态快照、试演结果、CSS 与 JS，零外部请求）。
pub fn write(out: &mut impl Write, book: &Journey) -> io::Result<()> {
    let data = data_json(book);
    let html = include_str!("page.html")
        .replace("/*__CODE_CSS__*/", include_str!("code.css"))
        .replace("/*__CODE_DATA__*/", &data)
        .replace("/*__CODE_JS__*/", include_str!("code.js"));
    out.write_all(html.as_bytes())
}

#[cfg(test)]
mod tests {
    #[test]
    fn json_contains_all_sources() {
        let book = crate::run().unwrap();
        let text = super::data_json(&book);
        assert!(!text.contains("</script>"));
        assert!(text.contains("pub struct State"));
        assert!(text.contains("pub const fn assert_spells"));
        for (path, _, _) in super::source::FILES {
            assert!(text.contains(path));
        }
        assert_eq!(super::source::ENGINE_GROUP, "engine");
    }
}

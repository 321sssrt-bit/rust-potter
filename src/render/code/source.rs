//! 编译期嵌入全部 35 个真实 `.rs` 文件，并用括号配平与词法扫描定位片段、章节和每条事件的行号。
use super::json::J;

pub const ENGINE_GROUP: &str = "engine";
pub const BOOK_GROUP: &str = "book";

pub const FILES: [(&str, &str, &str); 35] = [
    ("src/rules.rs", ENGINE_GROUP, include_str!("../../rules.rs")),
    (
        "src/abilities.rs",
        ENGINE_GROUP,
        include_str!("../../abilities.rs"),
    ),
    (
        "src/journey.rs",
        ENGINE_GROUP,
        include_str!("../../journey.rs"),
    ),
    (
        "src/rehearsal.rs",
        ENGINE_GROUP,
        include_str!("../../rehearsal.rs"),
    ),
    ("src/index.rs", ENGINE_GROUP, include_str!("../../index.rs")),
    (
        "src/book/mod.rs",
        ENGINE_GROUP,
        include_str!("../../book/mod.rs"),
    ),
    (
        "src/book/ending.rs",
        ENGINE_GROUP,
        include_str!("../../book/ending.rs"),
    ),
    (
        "src/book/b1_1.rs",
        BOOK_GROUP,
        include_str!("../../book/b1_1.rs"),
    ),
    (
        "src/book/b1_2.rs",
        BOOK_GROUP,
        include_str!("../../book/b1_2.rs"),
    ),
    (
        "src/book/b1_3.rs",
        BOOK_GROUP,
        include_str!("../../book/b1_3.rs"),
    ),
    (
        "src/book/b2_1.rs",
        BOOK_GROUP,
        include_str!("../../book/b2_1.rs"),
    ),
    (
        "src/book/b2_2.rs",
        BOOK_GROUP,
        include_str!("../../book/b2_2.rs"),
    ),
    (
        "src/book/b2_3.rs",
        BOOK_GROUP,
        include_str!("../../book/b2_3.rs"),
    ),
    (
        "src/book/b3_1.rs",
        BOOK_GROUP,
        include_str!("../../book/b3_1.rs"),
    ),
    (
        "src/book/b3_2.rs",
        BOOK_GROUP,
        include_str!("../../book/b3_2.rs"),
    ),
    (
        "src/book/b3_3.rs",
        BOOK_GROUP,
        include_str!("../../book/b3_3.rs"),
    ),
    (
        "src/book/b4_1.rs",
        BOOK_GROUP,
        include_str!("../../book/b4_1.rs"),
    ),
    (
        "src/book/b4_2.rs",
        BOOK_GROUP,
        include_str!("../../book/b4_2.rs"),
    ),
    (
        "src/book/b4_3.rs",
        BOOK_GROUP,
        include_str!("../../book/b4_3.rs"),
    ),
    (
        "src/book/b4_4.rs",
        BOOK_GROUP,
        include_str!("../../book/b4_4.rs"),
    ),
    (
        "src/book/b4_5.rs",
        BOOK_GROUP,
        include_str!("../../book/b4_5.rs"),
    ),
    (
        "src/book/b5_1.rs",
        BOOK_GROUP,
        include_str!("../../book/b5_1.rs"),
    ),
    (
        "src/book/b5_2.rs",
        BOOK_GROUP,
        include_str!("../../book/b5_2.rs"),
    ),
    (
        "src/book/b5_3.rs",
        BOOK_GROUP,
        include_str!("../../book/b5_3.rs"),
    ),
    (
        "src/book/b5_4.rs",
        BOOK_GROUP,
        include_str!("../../book/b5_4.rs"),
    ),
    (
        "src/book/b5_5.rs",
        BOOK_GROUP,
        include_str!("../../book/b5_5.rs"),
    ),
    (
        "src/book/b6_1.rs",
        BOOK_GROUP,
        include_str!("../../book/b6_1.rs"),
    ),
    (
        "src/book/b6_2.rs",
        BOOK_GROUP,
        include_str!("../../book/b6_2.rs"),
    ),
    (
        "src/book/b6_3.rs",
        BOOK_GROUP,
        include_str!("../../book/b6_3.rs"),
    ),
    (
        "src/book/b6_4.rs",
        BOOK_GROUP,
        include_str!("../../book/b6_4.rs"),
    ),
    (
        "src/book/b7_1.rs",
        BOOK_GROUP,
        include_str!("../../book/b7_1.rs"),
    ),
    (
        "src/book/b7_2.rs",
        BOOK_GROUP,
        include_str!("../../book/b7_2.rs"),
    ),
    (
        "src/book/b7_3.rs",
        BOOK_GROUP,
        include_str!("../../book/b7_3.rs"),
    ),
    (
        "src/book/b7_4.rs",
        BOOK_GROUP,
        include_str!("../../book/b7_4.rs"),
    ),
    (
        "src/book/b7_5.rs",
        BOOK_GROUP,
        include_str!("../../book/b7_5.rs"),
    ),
];

pub const EVENT_OPS: [&str; 23] = [
    "转身",
    "饮复方汤剂",
    "药效消退",
    "习得",
    "施咒",
    "得物",
    "易手",
    "动用",
    "起因",
    "了结",
    "学年",
    "加分",
    "扣分",
    "颁学院杯",
    "开赛",
    "进球",
    "捕飞贼",
    "拨动时间",
    "闭合时间环",
    "魔杖认主",
    "魔杖易主",
    "毁魂",
    "终局对决",
];

pub fn raw_file(path: &str) -> &'static str {
    FILES
        .iter()
        .find(|(p, _, _)| *p == path)
        .unwrap_or_else(|| panic!("未知源码文件 {path}"))
        .2
}

#[derive(Debug, Clone)]
pub struct Snip {
    pub file: &'static str,
    pub line: usize,
    pub code: String,
}

impl Snip {
    pub fn json(&self) -> J {
        J::obj()
            .with("file", self.file)
            .with("line", self.line)
            .with("code", self.code.as_str())
    }
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// 单行净括号增减，跳过字符串、字符字面量、生命周期与行注释。
fn depth(line: &str) -> i32 {
    let mut depth = 0;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                while let Some(d) = chars.next() {
                    if d == '\\' {
                        chars.next();
                    } else if d == '"' {
                        break;
                    }
                }
            }
            '/' if chars.peek() == Some(&'/') => break,
            '\'' => {
                let rest: Vec<char> = chars.clone().take(3).collect();
                if rest.get(1) == Some(&'\'') {
                    chars.nth(1);
                } else if rest.first() == Some(&'\\') && rest.get(2) == Some(&'\'') {
                    chars.nth(2);
                }
            }
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' => depth -= 1,
            _ => {}
        }
    }
    depth
}

/// 按行首（含文档注释/属性）提取代码块，返回去掉公共缩进后的源码与真实起始行号。
pub fn block(name: &'static str, head: &str) -> Option<Snip> {
    let lines: Vec<&str> = raw_file(name).lines().collect();
    let at = lines
        .iter()
        .position(|l| l.trim_start().starts_with(head))?;
    let ind = indent(lines[at]);
    let mut start = at;
    while start > 0 {
        let prev = lines[start - 1];
        let t = prev.trim_start();
        if indent(prev) == ind
            && (t.starts_with("///") || t.starts_with("#[") || t.starts_with("// "))
        {
            start -= 1;
        } else {
            break;
        }
    }
    let mut level = 0;
    let mut end = at;
    for (i, l) in lines.iter().enumerate().skip(at) {
        level += depth(l);
        end = i;
        if level <= 0 {
            break;
        }
    }
    let code = lines[start..=end]
        .iter()
        .map(|l| l.get(ind..).unwrap_or(l.trim_start()))
        .collect::<Vec<_>>()
        .join("\n");
    Some(Snip {
        file: name,
        line: start + 1,
        code,
    })
}

/// `State::act` 中每个 `Event` 变体对应的 match 分支源码及精确起始行。
pub fn arms() -> Vec<(&'static str, Snip)> {
    let act = block("src/journey.rs", "pub fn act").expect("State::act 存在");
    let lines: Vec<&str> = act.code.lines().collect();
    let m = lines
        .iter()
        .position(|l| l.trim() == "match event {")
        .expect("act 含 match event");
    let base = indent(lines[m]) + 4;
    let mut starts = Vec::new();
    let mut close = lines.len();
    for (i, l) in lines.iter().enumerate().skip(m + 1) {
        if indent(l) == base - 4 && l.trim() == "}" {
            close = i;
            break;
        }
        if indent(l) == base && !l.trim_start().starts_with('}') && l.contains("=>") {
            starts.push(i);
        }
    }
    let mut out = Vec::new();
    for (n, &s) in starts.iter().enumerate() {
        let e = starts.get(n + 1).copied().unwrap_or(close);
        let code = lines[s..e]
            .iter()
            .map(|l| l.get(base..).unwrap_or(l.trim_start()))
            .collect::<Vec<_>>()
            .join("\n");
        let pattern = lines[s].split("=>").next().unwrap_or("");
        for alt in pattern.split('|') {
            let name: String = alt
                .trim()
                .chars()
                .take_while(|c| !matches!(c, '(' | ' '))
                .collect();
            if let Some(known) = EVENT_OPS.iter().copied().find(|&k| k == name) {
                out.push((
                    known,
                    Snip {
                        file: act.file,
                        line: act.line + s,
                        code: code.clone(),
                    },
                ));
            }
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokKind {
    Ident,
    Str,
    Punct(char),
    Other,
}

#[derive(Debug, Clone)]
struct Tok {
    kind: TokKind,
    text: String,
    line: usize,
    end_line: usize,
}

fn is_ident_char(c: char) -> bool {
    c == '_' || c.is_alphanumeric() || (c as u32) >= 0x80
}

fn lex(src: &str) -> Vec<Tok> {
    let bytes = src.as_bytes();
    let mut i = 0;
    let mut line = 1usize;
    let mut toks = Vec::new();
    while i < bytes.len() {
        let c = src[i..].chars().next().unwrap();
        if c.is_whitespace() {
            if c == '\n' {
                line += 1;
            }
            i += c.len_utf8();
            continue;
        }
        if src[i..].starts_with("//") {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if src[i..].starts_with("/*") {
            let mut depth_c = 1usize;
            i += 2;
            while i < bytes.len() && depth_c > 0 {
                if src[i..].starts_with("/*") {
                    depth_c += 1;
                    i += 2;
                } else if src[i..].starts_with("*/") {
                    depth_c -= 1;
                    i += 2;
                } else {
                    let ch = src[i..].chars().next().unwrap();
                    if ch == '\n' {
                        line += 1;
                    }
                    i += ch.len_utf8();
                }
            }
            continue;
        }
        if c == '"' {
            let start = i;
            let start_line = line;
            i += 1;
            while i < bytes.len() {
                let ch = src[i..].chars().next().unwrap();
                if ch == '\\' {
                    i += 1;
                    if i < bytes.len() {
                        let next = src[i..].chars().next().unwrap();
                        if next == '\n' {
                            line += 1;
                        }
                        i += next.len_utf8();
                    }
                } else if ch == '"' {
                    i += 1;
                    break;
                } else {
                    if ch == '\n' {
                        line += 1;
                    }
                    i += ch.len_utf8();
                }
            }
            toks.push(Tok {
                kind: TokKind::Str,
                text: src[start..i].to_string(),
                line: start_line,
                end_line: line,
            });
            continue;
        }
        if c == 'r' && i + 1 < bytes.len() {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] == b'#' {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'"' {
                let hashes = j - (i + 1);
                let closer = format!("\"{}", "#".repeat(hashes));
                let start = i;
                let start_line = line;
                i = src[j + 1..]
                    .find(&closer)
                    .map_or(bytes.len(), |off| j + 1 + off + closer.len());
                let seg = &src[start..i];
                line += seg.matches('\n').count();
                toks.push(Tok {
                    kind: TokKind::Str,
                    text: seg.to_string(),
                    line: start_line,
                    end_line: line,
                });
                continue;
            }
        }
        if c == '\'' {
            let after = i + 1;
            if after < bytes.len() {
                let ch = src[after..].chars().next().unwrap();
                if ch == '\\' {
                    if let Some(rel) = src[after + 1..].find('\'') {
                        i = after + 1 + rel + 1;
                    } else {
                        i += 1;
                    }
                } else {
                    let cl = ch.len_utf8();
                    if bytes.get(after + cl) == Some(&b'\'') {
                        i = after + cl + 1;
                    } else {
                        i = after;
                        while i < bytes.len() {
                            let ic = src[i..].chars().next().unwrap();
                            if is_ident_char(ic) {
                                i += ic.len_utf8();
                            } else {
                                break;
                            }
                        }
                    }
                }
            } else {
                i += 1;
            }
            continue;
        }
        if is_ident_char(c) {
            let start = i;
            let start_line = line;
            while i < bytes.len() {
                let ic = src[i..].chars().next().unwrap();
                if is_ident_char(ic) {
                    i += ic.len_utf8();
                } else {
                    break;
                }
            }
            toks.push(Tok {
                kind: TokKind::Ident,
                text: src[start..i].to_string(),
                line: start_line,
                end_line: line,
            });
            continue;
        }
        let is_punct = matches!(c, '(' | ')' | '[' | ']' | '{' | '}' | ',' | '!');
        let kind = if is_punct {
            TokKind::Punct(c)
        } else {
            TokKind::Other
        };
        toks.push(Tok {
            kind,
            text: if is_punct {
                c.to_string()
            } else {
                String::new()
            },
            line,
            end_line: line,
        });
        i += c.len_utf8();
    }
    toks
}

fn pairs_of(toks: &[Tok]) -> Vec<Option<usize>> {
    let mut pairs = vec![None; toks.len()];
    let mut stack: Vec<(char, usize)> = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        match t.kind {
            TokKind::Punct('(' | '[' | '{') => stack.push((t.text.chars().next().unwrap(), i)),
            TokKind::Punct(')' | ']' | '}') => {
                let close = t.text.chars().next().unwrap();
                let want = match close {
                    ')' => '(',
                    ']' => '[',
                    '}' => '{',
                    _ => unreachable!(),
                };
                if let Some(pos) = stack.iter().rposition(|&(open, _)| open == want) {
                    let (_, open_idx) = stack.remove(pos);
                    pairs[open_idx] = Some(i);
                    pairs[i] = Some(open_idx);
                }
            }
            _ => {}
        }
    }
    pairs
}

#[derive(Debug, Clone)]
pub struct EventLoc {
    pub chapter_num: u16,
    pub scene: usize,
    pub step: usize,
    pub op: String,
    pub line: usize,
    pub end: usize,
}

#[derive(Debug, Clone)]
pub struct FoldSpan {
    pub chapter_num: u16,
    pub scene: usize,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone)]
pub struct ScannedBook {
    pub path: &'static str,
    pub chapter_lines: Vec<(u16, usize)>,
    pub events: Vec<EventLoc>,
    pub folds: Vec<FoldSpan>,
}

/// 扫描单个 `bX_Y.rs`：定位每个 `回!` 与 `幕!` 指令数组里的每条事件起止行，以及幕尾正文行区间。
pub fn scan_book(path: &'static str, src: &str) -> ScannedBook {
    let toks = lex(src);
    let pairs = pairs_of(&toks);
    let mut chapter_lines = Vec::new();
    let mut events = Vec::new();
    let mut folds = Vec::new();
    let mut i = 0;
    while i + 2 < toks.len() {
        let is_hui = matches!(&toks[i].kind, TokKind::Ident)
            && toks[i].text == "回"
            && matches!(toks[i + 1].kind, TokKind::Punct('!'))
            && matches!(toks[i + 2].kind, TokKind::Punct('('));
        if !is_hui {
            i += 1;
            continue;
        }
        let open = i + 2;
        let Some(close) = pairs[open] else { break };
        let num: u16 = toks[open + 1].text.parse().expect("回! 首参为总回次整数");
        chapter_lines.push((num, toks[i].line));
        let mut rel_depth = 0i32;
        let mut scene_counter = 0usize;
        let mut k = open + 1;
        while k < close {
            match toks[k].kind {
                TokKind::Punct('(' | '[' | '{') => rel_depth += 1,
                TokKind::Punct(')' | ']' | '}') => rel_depth -= 1,
                _ => {}
            }
            let is_mu = rel_depth == 0
                && matches!(&toks[k].kind, TokKind::Ident)
                && toks[k].text == "幕"
                && k + 2 < close
                && matches!(toks[k + 1].kind, TokKind::Punct('!'))
                && matches!(toks[k + 2].kind, TokKind::Punct('('));
            if is_mu {
                scene_counter += 1;
                let scene = scene_counter;
                let m_open = k + 2;
                let m_close = pairs[m_open].expect("幕! 括号配平");
                let mut d = 0i32;
                let mut m = m_open + 1;
                let mut b_open = None;
                while m < m_close {
                    if matches!(toks[m].kind, TokKind::Punct('[')) && d == 0 {
                        b_open = Some(m);
                        break;
                    }
                    match toks[m].kind {
                        TokKind::Punct('(' | '[' | '{') => d += 1,
                        TokKind::Punct(')' | ']' | '}') => d -= 1,
                        _ => {}
                    }
                    m += 1;
                }
                let b_open = b_open.expect("幕! 含事件数组");
                let b_close = pairs[b_open].expect("事件数组括号配平");
                let mut segs = Vec::new();
                let mut start = b_open + 1;
                let mut sd = 0i32;
                let mut q = b_open + 1;
                while q < b_close {
                    match toks[q].kind {
                        TokKind::Punct('(' | '[' | '{') => sd += 1,
                        TokKind::Punct(')' | ']' | '}') => sd -= 1,
                        _ => {}
                    }
                    if sd == 0 && matches!(toks[q].kind, TokKind::Punct(',')) {
                        if start < q {
                            segs.push((start, q));
                        }
                        start = q + 1;
                    }
                    q += 1;
                }
                if start < b_close {
                    segs.push((start, b_close));
                }
                for (step_idx, &(a, b)) in segs.iter().enumerate() {
                    let op = toks[a..b]
                        .iter()
                        .find(|t| matches!(t.kind, TokKind::Ident))
                        .map_or_else(String::new, |t| t.text.clone());
                    events.push(EventLoc {
                        chapter_num: num,
                        scene,
                        step: step_idx + 1,
                        op,
                        line: toks[a].line,
                        end: toks[b - 1].end_line,
                    });
                }
                let pstr: Vec<&Tok> = toks[b_close + 1..m_close]
                    .iter()
                    .filter(|t| matches!(t.kind, TokKind::Str))
                    .collect();
                if !pstr.is_empty() {
                    folds.push(FoldSpan {
                        chapter_num: num,
                        scene,
                        start: pstr[0].line,
                        end: pstr[pstr.len() - 1].end_line,
                    });
                }
                k = m_close;
            }
            k += 1;
        }
        i = close;
    }
    ScannedBook {
        path,
        chapter_lines,
        events,
        folds,
    }
}

pub fn scan_all_books() -> Vec<ScannedBook> {
    FILES
        .iter()
        .filter(|(_, group, _)| *group == BOOK_GROUP)
        .map(|(path, _, text)| scan_book(path, text))
        .collect()
}

/// 所有切片键及其定位（键名同时供前端 `snips` 索引使用）。
pub fn snippets() -> Vec<(&'static str, Snip)> {
    let defs: [(&str, &str); 14] = [
        ("State", "pub struct State"),
        ("Event", "pub enum Event"),
        ("permits", "pub fn permits"),
        ("assert_spells", "pub const fn assert_spells"),
        ("HouseCup", "pub struct HouseCup"),
        ("Quidditch", "pub struct Quidditch"),
        ("TimeLoop", "pub enum TimeLoop"),
        ("Horcrux", "names! { pub enum Horcrux"),
        ("act", "pub fn act"),
        ("finish", "pub fn finish"),
        ("rehearse", "pub fn rehearse("),
        ("幕", "macro_rules! 幕"),
        ("回", "macro_rules! 回"),
        ("CLOSING_OWNERS", "pub const CLOSING_OWNERS"),
    ];
    let files: [&'static str; 14] = [
        "src/journey.rs",
        "src/rules.rs",
        "src/rules.rs",
        "src/abilities.rs",
        "src/rules.rs",
        "src/rules.rs",
        "src/rules.rs",
        "src/rules.rs",
        "src/journey.rs",
        "src/journey.rs",
        "src/rehearsal.rs",
        "src/book/mod.rs",
        "src/book/mod.rs",
        "src/book/ending.rs",
    ];
    defs.iter()
        .zip(files)
        .map(|(&(key, head), file)| {
            (
                key,
                block(file, head).unwrap_or_else(|| panic!("提取 {key} 失败")),
            )
        })
        .collect()
}

#[cfg(test)]
fn balanced(code: &str) -> bool {
    code.lines().map(depth).sum::<i32>() == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirty_five_sources_and_required_snippets() {
        assert_eq!(FILES.len(), 35);
        assert_eq!(
            FILES.iter().filter(|(_, g, _)| *g == ENGINE_GROUP).count(),
            7
        );
        assert_eq!(
            FILES.iter().filter(|(_, g, _)| *g == BOOK_GROUP).count(),
            28
        );
        let unique: std::collections::BTreeSet<_> = FILES.iter().map(|(p, _, _)| *p).collect();
        assert_eq!(unique.len(), 35);
        for (key, snip) in &snippets() {
            assert!(snip.line >= 1 && !snip.code.is_empty(), "{key}");
            assert!(balanced(&snip.code), "{key} 括号未配平");
        }
        assert!(raw_file("src/journey.rs").lines().count() > 100);
        let arm_map = arms();
        assert_eq!(arm_map.len(), 23);
        for name in EVENT_OPS {
            assert!(arm_map.iter().any(|(n, _)| *n == name), "缺分支 {name}");
        }
        let finish = block("src/journey.rs", "pub fn finish").unwrap();
        assert!(finish.code.contains("self.year != 7"));
    }

    #[test]
    fn book_scanner_finds_199_chapters_and_2550_events() {
        let book = crate::run().expect("全书回放通过");
        let scanned = scan_all_books();
        assert_eq!(scanned.len(), 28);
        assert_eq!(
            scanned.iter().map(|s| s.chapter_lines.len()).sum::<usize>(),
            199
        );
        assert_eq!(scanned.iter().map(|s| s.events.len()).sum::<usize>(), 2550);
        for r in &book.records {
            let sc = scanned
                .iter()
                .find(|s| s.chapter_lines.iter().any(|(n, _)| *n == r.chapter.number))
                .expect("每章都能定位到书稿文件");
            for (si, f) in r.frames.iter().enumerate() {
                let locs: Vec<_> = sc
                    .events
                    .iter()
                    .filter(|e| e.chapter_num == r.chapter.number && e.scene == si + 1)
                    .collect();
                assert_eq!(locs.len(), f.scene.events.len());
                for (ei, &(_, code)) in f.scene.events.iter().enumerate() {
                    let loc = locs[ei];
                    assert_eq!(loc.step, ei + 1);
                    assert!(code.starts_with(&loc.op), "{code} vs {}", loc.op);
                    let src_lines: Vec<&str> = raw_file(sc.path).lines().collect();
                    let first = src_lines[loc.line - 1].trim_start();
                    assert!(first.contains(&loc.op), "{}:{} {first}", sc.path, loc.line);
                }
                for fold in sc
                    .folds
                    .iter()
                    .filter(|f| f.chapter_num == r.chapter.number && f.scene == si + 1)
                {
                    assert!(locs.iter().all(|e| fold.end < e.line || fold.start > e.end));
                }
            }
        }
    }
}

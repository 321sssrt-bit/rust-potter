use harry_potter::render::{code, epub, reader, text};
use harry_potter::{Artifact, BOOK_TITLES, Horcrux, Journey, Person, Record, Rehearsal, Spell};
use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

const HELP: &str = "哈利·波特 · Rust 全七部重写（199 章）

坐标格式：
  总回次：1、199、1..17、all
  部.章： 6.27、7.36、7.31..7.37（1.1 也可写总回次 1）

  harry-potter [章|范围]          读正文（无参读第 1 章）
  harry-potter read <范围|all>    读指定范围正文
  harry-potter trace <范围>       逐幕对照 Rust 指令与幕末状态
  harry-potter state <章>         查某章结束时的魔法世界状态
  harry-potter toc                按七部列出全部 199 章目录
  harry-potter find <关键词>      搜索章名、短题、地点、正文与指令
  harry-potter person <人物>      查人物身份、易容与已学咒语全史
  harry-potter spell <咒语>       查谁在何处学过、用过该咒语
  harry-potter artifact <器物>    查器物全书流转链（别名 item / treasure）
  harry-potter horcrux            查七大魂器销毁台账与老魔杖效忠链
  harry-potter houses             查七学年学院杯冠军与魁地奇赛果
  harry-potter threads [关键词]   查前因后果伏笔链
  harry-potter omit <坐标>        试删一条指令：部.章.幕.指令 或 回.幕.指令（如 159.3.2）
  harry-potter html [路径]        输出单文件离线阅读器（默认 stdout）
  harry-potter code [路径]        输出源码与状态调试代码页（默认 stdout）
  harry-potter epub [路径]        输出 EPUB 3 电子书（默认 stdout，TTY 下提示重定向）
  harry-potter verify             全书回放统计并执行 State::finish() 合卷终审
  harry-potter help               显示本帮助";

fn input_err(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, msg.into())
}

fn chapter_index(book: &Journey, token: &str) -> io::Result<usize> {
    let token = token.trim();
    if let Some((b, bc)) = token.split_once('.') {
        if bc.contains('.') {
            return Err(input_err(format!("无效的部.章坐标：{token}")));
        }
        let b: u8 = b
            .parse()
            .ok()
            .filter(|&v| v >= 1)
            .ok_or_else(|| input_err(format!("无效的部号：{b}")))?;
        let bc: u8 = bc
            .parse()
            .ok()
            .filter(|&v| v >= 1)
            .ok_or_else(|| input_err(format!("无效的章号：{bc}")))?;
        return book
            .records
            .iter()
            .position(|r| r.chapter.book == b && r.chapter.book_chapter == bc)
            .ok_or_else(|| input_err(format!("书中没有第{b}部第{bc}章")));
    }
    let n: usize = token
        .parse()
        .ok()
        .filter(|&n| n >= 1 && n <= book.records.len())
        .ok_or_else(|| {
            input_err(format!(
                "总回次应在 1 到 {} 之间：{token}",
                book.records.len()
            ))
        })?;
    Ok(n - 1)
}

fn selection<'a>(book: &'a Journey, spec: &str) -> io::Result<&'a [Record]> {
    let spec = spec.trim();
    if spec == "all" {
        return Ok(&book.records);
    }
    if let Some((a, b)) = spec.split_once("..") {
        let lo = chapter_index(book, a)?;
        let hi = chapter_index(book, b)?;
        if lo > hi {
            return Err(input_err("起始章节应在结束章节之前"));
        }
        return Ok(&book.records[lo..=hi]);
    }
    let i = chapter_index(book, spec)?;
    Ok(&book.records[i..=i])
}

fn looks_like_chapter(arg: &str) -> bool {
    arg == "all" || (!arg.is_empty() && arg.chars().all(|c| c.is_ascii_digit() || c == '.'))
}

fn omit_trial(book: &Journey, spec: &str) -> io::Result<(usize, Rehearsal)> {
    let parts: Vec<&str> = spec.split('.').collect();
    if parts.len() != 3 && parts.len() != 4 {
        return Err(input_err(
            "omit 坐标须为「部.章.幕.指令」（4 段）或「回.幕.指令」（3 段）",
        ));
    }
    let nums: Option<Vec<usize>> = parts.iter().map(|p| p.parse::<usize>().ok()).collect();
    let Some(nums) = nums.filter(|ns| ns.iter().all(|&n| n >= 1)) else {
        return Err(input_err("omit 坐标各段都必须是大于等于 1 的整数"));
    };
    let (step, trial) = match nums.as_slice() {
        [n, scene, st] => {
            let n16 = u16::try_from(*n).ok();
            (*st, n16.and_then(|n| book.rehearse(n, *scene, *st, None)))
        }
        [b, bc, scene, st] => {
            let trial = match (u8::try_from(*b), u8::try_from(*bc)) {
                (Ok(b), Ok(bc)) => book.rehearse_bc(b, bc, *scene, *st, None),
                _ => None,
            };
            (*st, trial)
        }
        _ => unreachable!("段数已校验"),
    };
    let trial = trial.ok_or_else(|| {
        input_err(format!(
            "找不到该指令：{spec}（请核对章、幕与幕内指令序号是否存在）"
        ))
    })?;
    Ok((step, trial))
}

fn write_html_file(book: &Journey, path: &str) -> io::Result<()> {
    let mut f = io::BufWriter::new(std::fs::File::create(path)?);
    reader::write(&mut f, book)?;
    f.flush()
}

fn write_epub_file(book: &Journey, path: &str) -> io::Result<()> {
    let mut f = io::BufWriter::new(std::fs::File::create(path)?);
    epub::write(&mut f, book)?;
    f.flush()
}

fn write_code_file(book: &Journey, path: &str) -> io::Result<()> {
    let mut f = io::BufWriter::new(std::fs::File::create(path)?);
    code::write(&mut f, book)?;
    f.flush()
}

fn cli(args: &[String], out: &mut impl Write) -> io::Result<()> {
    let book = harry_potter::run().map_err(io::Error::other)?;
    let (cmd, arg) = match args {
        [] => ("read", "1"),
        [n] if looks_like_chapter(n) => ("read", n.as_str()),
        [cmd] => (cmd.as_str(), ""),
        [cmd, arg] => (cmd.as_str(), arg.as_str()),
        _ => return Err(input_err(HELP)),
    };
    match cmd {
        "help" | "--help" | "-h" if arg.is_empty() => writeln!(out, "{HELP}"),
        "toc" if arg.is_empty() => text::toc(out, &book),
        "read" | "trace" => {
            let spec = if arg.trim().is_empty() { "1" } else { arg };
            for record in selection(&book, spec)? {
                text::show(out, record, cmd == "trace")?;
            }
            Ok(())
        }
        "state" => {
            let spec = if arg.trim().is_empty() { "1" } else { arg };
            let rows = selection(&book, spec)?;
            let [r] = rows else {
                return Err(input_err(
                    "state 请指定单独一章，如 state 6.27 或 state 159",
                ));
            };
            let c = r.chapter;
            writeln!(
                out,
                "第{}部《{}》第{}章（总第{}回） · {} · {} 章末状态",
                c.book,
                BOOK_TITLES[(c.book - 1) as usize],
                c.book_chapter,
                c.number,
                c.title,
                c.subtitle
            )?;
            let last = r.frames.last().expect("每章至少一幕");
            text::state(out, &last.state)
        }
        "find" if !arg.trim().is_empty() => text::find(out, &book, arg.trim()).map(|_| ()),
        "person" => {
            let p = arg
                .trim()
                .parse::<Person>()
                .map_err(|_| input_err("请指定有效人物姓名，如「哈利」「赫敏」「伏地魔」"))?;
            text::person(out, &book, p)
        }
        "spell" => {
            let sp = arg
                .trim()
                .parse::<Spell>()
                .map_err(|_| input_err("请指定咒语名，如「呼神护卫」「荧光闪烁」"))?;
            text::spell(out, &book, sp)
        }
        "artifact" | "item" | "treasure" => {
            let item = arg
                .trim()
                .parse::<Artifact>()
                .map_err(|_| input_err("请指定器物名，如「老魔杖」「隐形衣」「格兰芬多宝剑」"))?;
            text::artifact(out, &book, item)
        }
        "horcrux" if arg.is_empty() => text::horcrux(out, &book),
        "houses" if arg.is_empty() => text::houses(out, &book),
        "threads" => text::threads(out, &book, arg.trim()),
        "omit" => {
            let (step, trial) = omit_trial(&book, arg.trim())?;
            text::rehearsal(out, &book, step, &trial)
        }
        "html" => {
            if arg.trim().is_empty() {
                reader::write(out, &book)
            } else {
                write_html_file(&book, arg.trim())
            }
        }
        "code" => {
            if arg.trim().is_empty() {
                code::write(out, &book)
            } else {
                write_code_file(&book, arg.trim())
            }
        }
        "epub" => {
            if arg.trim().is_empty() {
                if io::stdout().is_terminal() {
                    return Err(input_err(
                        "epub 是二进制电子书，请重定向到文件，例如：harry-potter epub > book.epub（或直接 harry-potter epub book.epub）",
                    ));
                }
                epub::write(out, &book)
            } else {
                write_epub_file(&book, arg.trim())
            }
        }
        "verify" if arg.is_empty() => {
            book.end.finish().map_err(io::Error::other)?;
            if book.records.len() != 199 {
                return Err(input_err(format!(
                    "合卷状态通过，但当前为 {} 章而非全书 199 章",
                    book.records.len()
                )));
            }
            let (scenes, events, chars) = book.counts();
            let items_registered = Artifact::ALL
                .iter()
                .filter(|&&item| book.end.owner(item).is_some())
                .count();
            writeln!(
                out,
                "合卷终审通过（State::finish() 返回 Ok）：{} 章 · {} 幕 · {} 条强校验指令 · 正文 {} 字",
                book.records.len(),
                scenes,
                events,
                chars
            )?;
            writeln!(
                out,
                "器物 {} 件（已入册 {}） · 伏笔 {} 条（未结 {}） · 魂器已毁 {}/{}",
                Artifact::ALL.len(),
                items_registered,
                book.threads().len(),
                book.end.pending().len(),
                book.end.destroyed_horcruxes().len(),
                Horcrux::ALL.len()
            )?;
            writeln!(
                out,
                "学院杯已颁 {} 次 · 魁地奇完赛 {} 场 · 老魔杖效忠记录 {} 次 · 当前效忠 {}",
                book.end.house_cup().champions.len(),
                book.end.quidditch().results.len(),
                book.wand_masters().len(),
                book.end.elder_master().unwrap_or("无")
            )?;
            Ok(())
        }
        _ => Err(input_err(HELP)),
    }
}

fn main() -> ExitCode {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let result =
        cli(&std::env::args().skip(1).collect::<Vec<_>>(), &mut out).and_then(|()| out.flush());
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

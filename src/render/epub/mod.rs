//! EPUB 3 导出：199 章正文、SVG 封面、NCX/NAV 双目录与卷末四份索引。
mod archive;

use super::{book_cn, escape as esc};
use crate::{Artifact, BOOK_TITLES, Horcrux, Journey, Record, SceneRef};
use archive::Archive;
use std::fmt::Write as _;
use std::io::{self, Write};

const CONTAINER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container" version="1.0">
  <rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>
"#;

const START: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" lang="zh-Hans" xml:lang="zh-Hans">
<head><link href="body.css" rel="stylesheet" type="text/css"/>"#;
const END: &str = "</body></html>\n";

fn head(title: &str, body_class: &str) -> String {
    format!(
        r#"{START}<title>{}</title></head><body class="{body_class}">"#,
        esc(title)
    )
}

fn chapter(r: &Record) -> String {
    let c = r.chapter;
    let mut s = head(&format!("第{}章　{}", c.book_chapter, c.title), "chapter");
    write!(
        s,
        r#"<section epub:type="chapter"><header><p class="volume">第{}部《{}》 · 第{}部第{}章（总第{}回）</p><h1>{}</h1><p class="subtitle">{}</p></header>"#,
        book_cn(c.book),
        esc(BOOK_TITLES[(c.book - 1) as usize]),
        c.book,
        c.book_chapter,
        c.number,
        esc(c.title),
        esc(c.subtitle)
    )
    .unwrap();
    for (i, frame) in r.frames.iter().enumerate() {
        let k = i + 1;
        write!(
            s,
            r#"<section id="s{k}"><h2><span>{k:02}　</span>{}</h2>"#,
            esc(frame.scene.place)
        )
        .unwrap();
        for p in frame.scene.paragraphs {
            writeln!(s, "<p>{}</p>", esc(p)).unwrap();
        }
        s.push_str("</section>\n");
    }
    write!(s, "</section>{END}").unwrap();
    s
}

fn linked(s: &mut String, at: SceneRef, label: &str, sub: &str) {
    write!(
        s,
        r#"<div class="entry"><a href="c{}.xhtml#s{}">{}<small>{} · 第{}部第{}章第{}幕 · {}</small></a></div>"#,
        at.number,
        at.scene,
        esc(label),
        esc(sub),
        at.book,
        at.book_chapter,
        at.scene,
        esc(at.place)
    )
    .unwrap();
}

fn index_page(book: &Journey) -> String {
    let mut s = head("卷末索引 · 魂器、老魔杖、器物与前因后果", "index");
    s.push_str(
        r##"<section epub:type="backmatter"><h1>卷末索引</h1>
<nav epub:type="toc" id="appendix-nav"><ol>
<li><a href="#sec-horcrux">一、七大魂器</a></li>
<li><a href="#sec-wand">二、老魔杖</a></li>
<li><a href="#sec-artifacts">三、器物流转</a></li>
<li><a href="#sec-threads">四、前因后果</a></li>
</ol></nav>"##,
    );
    write!(
        s,
        r#"<section id="sec-horcrux"><h2>一、七大魂器</h2><p class="note-line">已销毁 {}/7 · 终局对决 {}</p>"#,
        book.horcruxes().len(),
        if book.end.final_duel_won() {
            "已获胜"
        } else {
            "未获胜"
        }
    )
    .unwrap();
    for &h in Horcrux::ALL {
        match book.horcruxes().iter().find(|(_, d)| d.horcrux == h) {
            Some((at, d)) => linked(
                &mut s,
                *at,
                &format!("{h}　已销毁"),
                &format!("执行者 {} · 销毁手段 {}", d.destroyer, d.bane),
            ),
            None => {
                write!(
                    s,
                    r#"<div class="entry"><p class="note-line">{h}　未销毁</p></div>"#
                )
                .unwrap();
            }
        }
    }
    s.push_str("</section>\n");

    s.push_str(r#"<section id="sec-wand"><h2>二、老魔杖</h2><h3>效忠链</h3>"#);
    for (i, (at, from, to)) in book.wand_masters().iter().enumerate() {
        let label = match from {
            Some(old) => format!("{}. {old} → {to}", i + 1),
            None => format!("{}. 初次认主 → {to}", i + 1),
        };
        linked(&mut s, *at, &label, "老魔杖效忠变更");
    }
    s.push_str("<h3>物理持物流转</h3>");
    for m in book.transfers(Artifact::老魔杖) {
        linked(
            &mut s,
            m.at,
            &format!("{} → {}", m.from.unwrap_or("入册"), m.to.unwrap_or("未知")),
            "老魔杖物理交接",
        );
    }
    s.push_str("</section>\n");

    write!(
        s,
        r#"<section id="sec-artifacts"><h2>三、器物流转</h2><p class="note-line">共 {} 件器物</p>"#,
        Artifact::ALL.len()
    )
    .unwrap();
    for &item in Artifact::ALL {
        writeln!(s, "<h3>{}</h3>", esc(&item.to_string())).unwrap();
        for m in book.transfers(item) {
            linked(
                &mut s,
                m.at,
                &format!(
                    "{} → {}",
                    m.from.unwrap_or("（新入册）"),
                    m.to.unwrap_or("未知")
                ),
                &item.to_string(),
            );
        }
    }
    s.push_str("</section>\n");

    s.push_str(r#"<section id="sec-threads"><h2>四、前因后果</h2>"#);
    for t in book.threads() {
        linked(&mut s, t.start, t.name, "伏笔起因");
        match t.resolution {
            Some((at, end)) => {
                linked(
                    &mut s,
                    at,
                    &format!("→ {end}"),
                    &format!("呼应前因：{}", t.name),
                );
            }
            None => write!(
                s,
                r#"<div class="entry"><p class="note-line">→ 未了结：{}</p></div>"#,
                esc(t.name)
            )
            .unwrap(),
        }
    }
    write!(s, "</section></section>{END}").unwrap();
    s
}

fn nav(book: &Journey) -> String {
    let mut s = head("目录", "nav");
    s.push_str(r#"<nav epub:type="toc" id="toc"><h1>目录</h1><ol>"#);
    for b in 1..=7u8 {
        write!(
            s,
            r#"<li><span>第{}部《{}》</span><ol>"#,
            book_cn(b),
            esc(BOOK_TITLES[(b - 1) as usize])
        )
        .unwrap();
        for r in book.records.iter().filter(|r| r.chapter.book == b) {
            let c = r.chapter;
            write!(
                s,
                r#"<li><a href="c{}.xhtml">{}.{}　{}<small>总第{}回 · {}</small></a></li>"#,
                c.number,
                c.book,
                c.book_chapter,
                esc(c.title),
                c.number,
                esc(c.subtitle)
            )
            .unwrap();
        }
        s.push_str("</ol></li>\n");
    }
    s.push_str(
        r#"<li><span>卷末附录</span><ol>
<li><a href="index.xhtml">卷末索引（魂器 / 老魔杖 / 器物 / 前因后果）</a></li>
</ol></li></ol></nav>
<nav epub:type="landmarks" id="landmarks" hidden="hidden"><h2>导览</h2><ol>
<li><a epub:type="cover" href="cover.xhtml">封面</a></li>
<li><a epub:type="toc" href="nav.xhtml">目录</a></li>
<li><a epub:type="bodymatter" href="c1.xhtml">正文</a></li>
<li><a epub:type="backmatter" href="index.xhtml">卷末索引</a></li>
</ol></nav>"#,
    );
    write!(s, "{END}").unwrap();
    s
}

fn ncx(book: &Journey) -> String {
    let mut s = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1" xml:lang="zh-Hans">
<head><meta name="dtb:uid" content="urn:uuid:harry-potter-rust-v2-199"/><meta name="dtb:depth" content="1"/><meta name="dtb:totalPageCount" content="0"/><meta name="dtb:maxPageNumber" content="0"/></head>
<docTitle><text>哈利·波特 · Rust 七部全卷</text></docTitle>
<navMap>
<navPoint id="cover-point" playOrder="1"><navLabel><text>封面</text></navLabel><content src="cover.xhtml"/></navPoint>
"#,
    );
    let mut order = 2;
    for r in &book.records {
        let c = r.chapter;
        write!(
            s,
            r#"<navPoint id="ch-{}-point" playOrder="{order}"><navLabel><text>{}.{} {}</text></navLabel><content src="c{}.xhtml"/></navPoint>"#,
            c.number, c.book, c.book_chapter, esc(c.title), c.number
        )
        .unwrap();
        order += 1;
    }
    write!(
        s,
        r#"<navPoint id="index-point" playOrder="{order}"><navLabel><text>卷末索引</text></navLabel><content src="index.xhtml"/></navPoint>
</navMap></ncx>
"#
    )
    .unwrap();
    s
}

fn package(book: &Journey) -> String {
    let mut s = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid" xml:lang="zh-Hans">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:identifier id="uid">urn:uuid:harry-potter-rust-v2-199</dc:identifier>
<dc:title>哈利·波特（Rust 全七部 199 章）</dc:title>
<dc:language>zh-Hans</dc:language>
<dc:creator>哈利·波特 Rust 重写项目</dc:creator>
<dc:description>全七部 199 章，含七大魂器、老魔杖、36 件器物与前因后果索引。</dc:description>
<meta property="dcterms:modified">2026-12-23T00:00:00Z</meta>
<meta name="cover" content="cover-image"/>
</metadata>
<manifest>
<item id="css" href="body.css" media-type="text/css"/>
<item id="cover-image" href="cover.svg" media-type="image/svg+xml" properties="cover-image"/>
<item id="cover" href="cover.xhtml" media-type="application/xhtml+xml"/>
<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
<item id="index" href="index.xhtml" media-type="application/xhtml+xml"/>"#,
    );
    let mut spine = String::from(r#"<spine toc="ncx"><itemref idref="cover"/>"#);
    for r in &book.records {
        let n = r.chapter.number;
        write!(
            s,
            r#"<item id="c{n}" href="c{n}.xhtml" media-type="application/xhtml+xml"/>"#
        )
        .unwrap();
        write!(spine, r#"<itemref idref="c{n}"/>"#).unwrap();
    }
    spine.push_str(r#"<itemref idref="index"/></spine>"#);
    writeln!(s, "</manifest>{spine}</package>").unwrap();
    s
}

/// 导出 EPUB 3。使用固定时间戳，重复导出字节完全一致。
pub fn write(out: &mut impl Write, book: &Journey) -> io::Result<()> {
    if book.records.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "无法导出空书"));
    }
    let mut zip = Archive::new(out);
    zip.add("mimetype", "application/epub+zip")?;
    zip.add("META-INF/container.xml", CONTAINER)?;
    zip.add("OEBPS/content.opf", package(book))?;
    zip.add("OEBPS/body.css", include_str!("body.css"))?;
    zip.add("OEBPS/cover.svg", include_str!("cover.svg"))?;
    zip.add(
        "OEBPS/cover.xhtml",
        format!(
            r#"{}<section epub:type="cover" class="cover"><p><img src="cover.svg" alt="哈利·波特 · Rust 七部全卷封面"/></p></section>{END}"#,
            head("封面", "cover-page")
        ),
    )?;
    zip.add("OEBPS/nav.xhtml", nav(book))?;
    zip.add("OEBPS/toc.ncx", ncx(book))?;
    for r in &book.records {
        zip.add(&format!("OEBPS/c{}.xhtml", r.chapter.number), chapter(r))?;
    }
    zip.add("OEBPS/index.xhtml", index_page(book))?;
    zip.finish()
}

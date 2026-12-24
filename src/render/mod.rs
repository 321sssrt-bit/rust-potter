//! 终端、离线网页与 EPUB 共用同一次 `Journey` 回放结果。
//! 终端、离线网页与 EPUB 共用同一次 `Journey` 回放结果。
pub mod code;
pub mod epub;
pub mod reader;
pub mod text;

/// 第几部的中文数字（一 至 七）。
pub fn book_cn(book: u8) -> &'static str {
    match book {
        1 => "一",
        2 => "二",
        3 => "三",
        4 => "四",
        5 => "五",
        6 => "六",
        7 => "七",
        _ => "外",
    }
}

/// 1..=999 的中文数字写法。
pub fn numeral(n: u16) -> String {
    const DIGIT: [&str; 10] = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    if n < 10 {
        return DIGIT[n as usize].to_owned();
    }
    if n < 20 {
        return format!(
            "十{}",
            if n % 10 == 0 {
                ""
            } else {
                DIGIT[(n % 10) as usize]
            }
        );
    }
    if n < 100 {
        return format!(
            "{}十{}",
            DIGIT[(n / 10) as usize],
            if n % 10 == 0 {
                ""
            } else {
                DIGIT[(n % 10) as usize]
            }
        );
    }
    let tail = n % 100;
    if tail == 0 {
        return format!("{}百", DIGIT[(n / 100) as usize]);
    }
    if tail < 10 {
        return format!("{}百零{}", DIGIT[(n / 100) as usize], DIGIT[tail as usize]);
    }
    format!("{}百{}", DIGIT[(n / 100) as usize], numeral(tail))
}

pub fn escape(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains(['&', '<', '>', '"']) {
        return text.into();
    }
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .into()
}

#[cfg(test)]
mod tests {
    #[test]
    fn chinese_numerals_and_escape() {
        assert_eq!(super::numeral(1), "一");
        assert_eq!(super::numeral(10), "十");
        assert_eq!(super::numeral(17), "十七");
        assert_eq!(super::numeral(20), "二十");
        assert_eq!(super::numeral(199), "一百九十九");
        assert_eq!(
            super::escape("<a & \"b\">"),
            "&lt;a &amp; &quot;b&quot;&gt;"
        );
        assert_eq!(super::book_cn(7), "七");
    }
}

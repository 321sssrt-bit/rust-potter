use crate::Event;

mod ending;
pub use ending::CLOSING_OWNERS;

pub const BOOK_TITLES: [&str; 7] = [
    "哈利·波特与魔法石",
    "哈利·波特与密室",
    "哈利·波特与阿兹卡班的囚徒",
    "哈利·波特与火焰杯",
    "哈利·波特与凤凰社",
    "哈利·波特与混血王子",
    "哈利·波特与死亡圣器",
];

#[derive(Debug)]
pub struct Chapter {
    pub number: u16,
    pub book: u8,
    pub book_chapter: u8,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub scenes: &'static [Scene],
}

#[derive(Debug)]
pub struct Scene {
    pub place: &'static str,
    pub paragraphs: &'static [&'static str],
    pub events: &'static [(Event, &'static str)],
}

/// 用地点、至少一条事件和至少一段正文写一幕，并保留指令的源码文本。
#[macro_export]
macro_rules! 幕 {
    ($place:literal, [$($event:expr),+ $(,)?], $($text:literal),+ $(,)?) => {
        $crate::Scene {
            place: $place,
            paragraphs: &[$($text),+],
            events: &[$(($event, stringify!($event))),+],
        }
    };
}

/// 依次给出总回次、部次、部内章次、正章名、短题和各幕。
#[macro_export]
macro_rules! 回 {
    ($num:literal, $book:literal, $bc:literal, $title:literal, $sub:literal, $($scene:expr),+ $(,)?) => {
        $crate::Chapter {
            number: $num,
            book: $book,
            book_chapter: $bc,
            title: $title,
            subtitle: $sub,
            scenes: &[$($scene),+],
        }
    };
}

macro_rules! 装订 {
    ($($part:ident),+ $(,)?) => {
        $(mod $part;)+
        pub static BOOK: &[&[Chapter]] = &[$($part::CHAPTERS),+];
        const _: () = crate::assert_spells(BOOK);
    };
}

装订!(
    b1_1, b1_2, b1_3, b2_1, b2_2, b2_3, b3_1, b3_2, b3_3, b4_1, b4_2, b4_3, b4_4, b4_5, b5_1,
    b5_2, b5_3, b5_4, b5_5, b6_1, b6_2, b6_3, b6_4, b7_1, b7_2, b7_3, b7_4, b7_5
);

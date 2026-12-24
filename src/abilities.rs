//! 咒语表只随人物和咒语枚举扩展。装订时的编译期检查与运行期状态机共用同一规则。
use crate::{Chapter, Event, Person, Spell};

impl Event {
    pub const fn spell_use(self) -> Option<(Person, Spell)> {
        match self {
            Self::习得(who, spell) | Self::施咒(who, spell) => Some((who, spell)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Abilities([[bool; Spell::ALL.len()]; Person::ALL.len()]);

impl Abilities {
    pub const fn new() -> Self {
        Self([[false; Spell::ALL.len()]; Person::ALL.len()])
    }

    pub const fn knows(&self, who: Person, spell: Spell) -> bool {
        self.0[who as usize][spell as usize]
    }

    pub const fn apply(&mut self, event: Event) -> Result<(), &'static str> {
        let Some((who, spell)) = event.spell_use() else {
            return Ok(());
        };
        match (event, self.knows(who, spell)) {
            (Event::习得(..), false) => {
                self.0[who as usize][spell as usize] = true;
                Ok(())
            }
            (Event::习得(..), true) => Err("重复学习"),
            (_, false) => Err("尚未学会"),
            (_, true) => Ok(()),
        }
    }
}

/// 装订时遍历全书所有部、章、幕，拒绝重复学习和先用后学。
///
/// 先用后学在编译期直接报错，错误信息包含原因、章节、幕地点与原指令：
/// ```compile_fail,E0080
/// use harry_potter::{Chapter, Event::施咒, Person::哈利, Scene, Spell::荧光闪烁, assert_spells};
/// const _: () = assert_spells(&[&[Chapter {
///     number: 1, book: 1, book_chapter: 1, title: "试用荧光", subtitle: "编译期拒绝",
///     scenes: &[Scene { place: "女贞路", paragraphs: &["黑暗里亮起一点光。"],
///         events: &[(施咒(哈利, 荧光闪烁), "施咒(哈利, 荧光闪烁)")] }],
/// }]]);
/// ```
///
/// 同一咒语重复学习同样在编译期报错：
/// ```compile_fail,E0080
/// use harry_potter::{Chapter, Event::习得, Person::赫敏, Scene, Spell::阿拉霍洞开, assert_spells};
/// const _: () = assert_spells(&[&[Chapter {
///     number: 1, book: 1, book_chapter: 1, title: "重学开锁", subtitle: "编译期拒绝",
///     scenes: &[Scene { place: "城堡走廊", paragraphs: &["再念一遍咒文。"],
///         events: &[
///             (习得(赫敏, 阿拉霍洞开), "习得(赫敏, 阿拉霍洞开)"),
///             (习得(赫敏, 阿拉霍洞开), "习得(赫敏, 阿拉霍洞开)"),
///         ] }],
/// }]]);
/// ```
pub const fn assert_spells(volumes: &[&[Chapter]]) {
    let mut table = Abilities::new();
    let mut v = 0;
    while v < volumes.len() {
        let mut c = 0;
        while c < volumes[v].len() {
            let chapter = &volumes[v][c];
            let mut s = 0;
            while s < chapter.scenes.len() {
                let scene = &chapter.scenes[s];
                let mut i = 0;
                while i < scene.events.len() {
                    let (event, expr) = scene.events[i];
                    if let Err(reason) = table.apply(event) {
                        fail(
                            reason,
                            chapter.book,
                            chapter.book_chapter,
                            scene.place,
                            expr,
                        );
                    }
                    i += 1;
                }
                s += 1;
            }
            c += 1;
        }
        v += 1;
    }
}

const fn fail(reason: &str, book: u8, bc: u8, place: &str, expr: &str) -> ! {
    let mut buf = [0u8; 512];
    let mut n = 0;
    push_bytes(&mut buf, &mut n, reason.as_bytes());
    push_bytes(&mut buf, &mut n, " · 第".as_bytes());
    push_num(&mut buf, &mut n, book as u16);
    push_bytes(&mut buf, &mut n, "部第".as_bytes());
    push_num(&mut buf, &mut n, bc as u16);
    push_bytes(&mut buf, &mut n, "章 · ".as_bytes());
    push_bytes(&mut buf, &mut n, place.as_bytes());
    push_bytes(&mut buf, &mut n, " · ".as_bytes());
    push_bytes(&mut buf, &mut n, expr.as_bytes());
    if let Ok(message) = std::str::from_utf8(buf.split_at(n).0) {
        panic!("{}", message);
    }
    panic!("咒语表不一致")
}

const fn push_bytes(buf: &mut [u8; 512], n: &mut usize, bytes: &[u8]) {
    let mut i = 0;
    while i < bytes.len() {
        if *n >= buf.len() {
            return;
        }
        buf[*n] = bytes[i];
        *n += 1;
        i += 1;
    }
}

const fn push_num(buf: &mut [u8; 512], n: &mut usize, value: u16) {
    if value >= 100 {
        push_bytes(buf, n, &[b'0' + (value / 100) as u8]);
    }
    if value >= 10 {
        push_bytes(buf, n, &[b'0' + ((value / 10) % 10) as u8]);
    }
    push_bytes(buf, n, &[b'0' + (value % 10) as u8]);
}

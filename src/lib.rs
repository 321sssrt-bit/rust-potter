//! 《哈利·波特》七部 Rust 重写核心引擎。叙述与强类型剧情指令同书。
mod abilities;
mod book;
mod index;
mod journey;
mod rehearsal;
pub mod render;
mod rules;

pub use abilities::assert_spells;
pub use book::{BOOK, BOOK_TITLES, CLOSING_OWNERS, Chapter, Scene};
pub use index::{SceneRef, StoryThread, Transfer};
pub use journey::{Frame, Journey, Record, State, TraceError};
pub use rehearsal::{Rehearsal, Verdict};
pub use rules::*;

pub fn run() -> Result<Journey, TraceError> {
    Journey::replay(BOOK)
}

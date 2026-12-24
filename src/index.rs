//! 从已通过校验的事件建索引。幕末的快照无法还原同一幕内的多次易手与伏笔开合。
use crate::{Artifact, Event, HorcruxDestruction, State};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct SceneRef {
    pub number: u16,
    pub book: u8,
    pub book_chapter: u8,
    pub scene: usize,
    pub place: &'static str,
}

impl fmt::Display for SceneRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "第{}部第{}章第{}幕 · {}",
            self.book, self.book_chapter, self.scene, self.place
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Transfer {
    pub at: SceneRef,
    pub item: Artifact,
    pub from: Option<&'static str>,
    pub to: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StoryThread {
    pub name: &'static str,
    pub start: SceneRef,
    pub resolution: Option<(SceneRef, &'static str)>,
}

#[derive(Debug, Default)]
pub(crate) struct Index {
    pub transfers: Vec<Transfer>,
    pub threads: Vec<StoryThread>,
    pub horcruxes: Vec<(SceneRef, HorcruxDestruction)>,
    pub wand_masters: Vec<(SceneRef, Option<&'static str>, &'static str)>,
}

impl Index {
    pub fn apply(&mut self, at: SceneRef, event: Event, state: &mut State) -> Result<(), String> {
        let moving = match event {
            Event::得物(item, _) | Event::易手(item, ..) => Some((item, state.owner(item))),
            _ => None,
        };
        state.act(event)?;
        if let Some((item, from)) = moving {
            self.transfers.push(Transfer {
                at,
                item,
                from,
                to: state.owner(item),
            });
        }
        match event {
            Event::起因(name) => self.threads.push(StoryThread {
                name,
                start: at,
                resolution: None,
            }),
            Event::了结(name, end) => {
                let thread = self
                    .threads
                    .iter_mut()
                    .rev()
                    .find(|t| t.name == name && t.resolution.is_none())
                    .expect("state has already verified this thread is open");
                thread.resolution = Some((at, end));
            }
            Event::毁魂(horcrux, by, bane) => self.horcruxes.push((
                at,
                HorcruxDestruction {
                    horcrux,
                    destroyer: by,
                    bane,
                },
            )),
            Event::魔杖认主(who) => self.wand_masters.push((at, None, who)),
            Event::魔杖易主(from, to) => self.wand_masters.push((at, Some(from), to)),
            _ => {}
        }
        Ok(())
    }
}

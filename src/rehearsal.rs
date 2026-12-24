//! 在独立状态里替换一条指令，让后文原指令逐条通过同一组状态机检查。
use crate::{Event, Journey, SceneRef, State, TraceError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Rejected(String),
    Conflict(TraceError),
    Unfinished(String),
    Consistent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rehearsal {
    pub at: SceneRef,
    pub original: Event,
    pub source: &'static str,
    pub before: State,
    pub after: State,
    pub followed: usize,
    pub verdict: Verdict,
}

impl Journey {
    /// 替换第 `number` 总回次第 `scene` 幕第 `step` 条指令；传 `None` 表示删去这一步。
    /// 幕与幕内指令序号均从 1 开始，越界返回 `None`。
    pub fn rehearse(
        &self,
        number: u16,
        scene: usize,
        step: usize,
        replacement: Option<Event>,
    ) -> Option<Rehearsal> {
        let record = self.record(number)?;
        let s_idx = scene.checked_sub(1)?;
        let frame = record.frames.get(s_idx)?;
        let idx = step.checked_sub(1)?;
        let &(original, source) = frame.scene.events.get(idx)?;
        let mut before = match s_idx.checked_sub(1) {
            Some(prev) => record.frames[prev].state.clone(),
            None => number
                .checked_sub(1)
                .and_then(|prev| self.after(prev))
                .cloned()
                .unwrap_or_default(),
        };
        for &(event, _) in &frame.scene.events[..idx] {
            before.act(event).ok()?;
        }
        let mut after = before.clone();
        let local = match replacement {
            Some(event) => after.act(event),
            None => Ok(()),
        };
        let mut followed = 0;
        let verdict = match local {
            Err(why) => Verdict::Rejected(why),
            Ok(()) => {
                let mut future = after.clone();
                let mut conflict = None;
                'chapters: for r in &self.records {
                    if r.chapter.number < number {
                        continue;
                    }
                    for (i, f) in r.frames.iter().enumerate() {
                        let s_no = i + 1;
                        if r.chapter.number == number && s_no < scene {
                            continue;
                        }
                        let from = if r.chapter.number == number && s_no == scene {
                            step
                        } else {
                            0
                        };
                        for (offset, &(ev, code)) in f.scene.events[from..].iter().enumerate() {
                            if let Err(reason) = future.act(ev) {
                                conflict = Some(TraceError {
                                    chapter: r.chapter.number,
                                    book: r.chapter.book,
                                    book_chapter: r.chapter.book_chapter,
                                    scene: s_no,
                                    step: from + offset + 1,
                                    code,
                                    reason,
                                });
                                break 'chapters;
                            }
                            followed += 1;
                        }
                    }
                }
                match conflict {
                    Some(err) => Verdict::Conflict(err),
                    None => match future.finish() {
                        Ok(()) => Verdict::Consistent,
                        Err(why) => Verdict::Unfinished(why),
                    },
                }
            }
        };
        Some(Rehearsal {
            at: SceneRef {
                number,
                book: record.chapter.book,
                book_chapter: record.chapter.book_chapter,
                scene,
                place: frame.scene.place,
            },
            original,
            source,
            before,
            after,
            followed,
            verdict,
        })
    }

    pub fn rehearse_bc(
        &self,
        book: u8,
        book_chapter: u8,
        scene: usize,
        step: usize,
        replacement: Option<Event>,
    ) -> Option<Rehearsal> {
        let number = self.record_bc(book, book_chapter)?.chapter.number;
        self.rehearse(number, scene, step, replacement)
    }
}

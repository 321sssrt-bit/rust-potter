//! 状态机与全书重放。失败的状态变更不写入原状态。
use crate::abilities::Abilities;
use crate::index::Index;
use crate::{
    Artifact, Bane, Chapter, Event, Horcrux, HorcruxDestruction, HorcruxLedger, HouseCup, Person,
    Quidditch, Scene, SceneRef, Spell, Status, StoryThread, TimeLoop, Transfer,
};
use std::collections::BTreeMap;
use std::fmt;

type Threads = std::collections::BTreeSet<&'static str>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    people: BTreeMap<Person, Status>,
    faces: BTreeMap<Person, &'static str>,
    spells: Abilities,
    owners: BTreeMap<Artifact, &'static str>,
    threads: Threads,
    year: u8,
    house_cup: HouseCup,
    quidditch: Quidditch,
    time_loop: TimeLoop,
    elder_master: Option<&'static str>,
    destroyed_horcruxes: HorcruxLedger,
    harry_survived_avada: bool,
    final_duel_won: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            people: Person::ALL.iter().map(|&p| (p, Status::未现)).collect(),
            faces: BTreeMap::new(),
            spells: Abilities::new(),
            owners: BTreeMap::new(),
            threads: Threads::new(),
            year: 0,
            house_cup: HouseCup::default(),
            quidditch: Quidditch::default(),
            time_loop: TimeLoop::default(),
            elder_master: None,
            destroyed_horcruxes: BTreeMap::new(),
            harry_survived_avada: false,
            final_duel_won: false,
        }
    }
}

impl State {
    pub fn status(&self, who: Person) -> Status {
        self.people[&who]
    }

    pub fn face(&self, who: Person) -> Option<&'static str> {
        self.faces.get(&who).copied()
    }

    pub fn owner(&self, item: Artifact) -> Option<&'static str> {
        self.owners.get(&item).copied()
    }

    pub fn owners(&self) -> &BTreeMap<Artifact, &'static str> {
        &self.owners
    }

    pub fn knows(&self, who: Person, spell: Spell) -> bool {
        self.spells.knows(who, spell)
    }

    pub fn known_spells(&self, who: Person) -> impl Iterator<Item = Spell> + '_ {
        Spell::ALL
            .iter()
            .copied()
            .filter(move |&s| self.spells.knows(who, s))
    }

    pub fn pending(&self) -> &Threads {
        &self.threads
    }

    pub fn year(&self) -> u8 {
        self.year
    }

    pub fn house_cup(&self) -> &HouseCup {
        &self.house_cup
    }

    pub fn quidditch(&self) -> &Quidditch {
        &self.quidditch
    }

    pub fn time_loop(&self) -> TimeLoop {
        self.time_loop
    }

    pub fn elder_master(&self) -> Option<&'static str> {
        self.elder_master
    }

    pub fn destroyed_horcruxes(&self) -> &HorcruxLedger {
        &self.destroyed_horcruxes
    }

    pub fn all_horcruxes_destroyed(&self) -> bool {
        self.destroyed_horcruxes.len() == Horcrux::ALL.len()
    }

    pub fn harry_survived_avada(&self) -> bool {
        self.harry_survived_avada
    }

    pub fn final_duel_won(&self) -> bool {
        self.final_duel_won
    }

    pub fn holds(&self, item: Artifact, who: &str) -> Result<(), String> {
        match self.owner(item) {
            Some(owner) if owner == who => Ok(()),
            Some(owner) => Err(format!("{item}在{owner}处，不在{who}手中")),
            None => Err(format!("{item}尚未入册")),
        }
    }

    fn alive_on_stage(&self, who: Person) -> bool {
        !matches!(
            self.status(who),
            Status::未现 | Status::假死 | Status::已逝 | Status::消亡
        )
    }

    pub fn act(&mut self, event: Event) -> Result<(), String> {
        use Artifact as A;
        use Bane as B;
        use Event::*;
        use Horcrux as H;
        use Person::*;
        use Status as S;
        match event {
            习得(who, spell) | 施咒(who, spell) => {
                if !self.alive_on_stage(who) {
                    return Err(format!("{who}未出场或已逝/消亡，不能学习或施放{spell}"));
                }
                self.spells
                    .apply(event)
                    .map_err(|reason| format!("{who}{reason}{spell}"))?;
            }
            转身(who, old, new) => {
                let current = self.status(who);
                if current != old {
                    return Err(format!("{who}当前为「{current}」，不能按「{old}」转身"));
                }
                if !old.permits(who, new) {
                    return Err(format!("{who}不能从「{old}」转为「{new}」"));
                }
                if (who, new) == (哈利, S::假死)
                    && !self.destroyed_horcruxes.contains_key(&H::哈利伤疤)
                {
                    return Err("哈利伤疤魂器尚未被毁，哈利不能进入假死".into());
                }
                if (who, new) == (伏地魔, S::消亡)
                    && !(self.final_duel_won && self.all_horcruxes_destroyed())
                {
                    return Err("终局对决未胜或魂器未全毁，伏地魔不能消亡".into());
                }
                self.people.insert(who, new);
                if (who, old) == (哈利, S::假死) {
                    self.harry_survived_avada = true;
                }
            }
            饮复方汤剂(who, face) => {
                if !self.alive_on_stage(who) {
                    return Err(format!("{who}未出场或已不在世，不能饮复方汤剂"));
                }
                if self.faces.contains_key(&who) {
                    return Err(format!("{who}已在易容中，不能重复饮汤剂"));
                }
                if face.trim().is_empty() || face == who.to_string() {
                    return Err(format!("{who}的易容面貌无效：「{face}」"));
                }
                self.faces.insert(who, face);
            }
            药效消退(who) => {
                if self.faces.remove(&who).is_none() {
                    return Err(format!("{who}并未在易容中，药效无从消退"));
                }
            }
            得物(item, to) => {
                if to.trim().is_empty() {
                    return Err(format!("{item}的持有人不能为空"));
                }
                if self.owners.contains_key(&item) {
                    return Err(format!("{item}已经入册，不能重复得物"));
                }
                self.owners.insert(item, to);
            }
            易手(item, from, to) => {
                self.holds(item, from)?;
                if to.trim().is_empty() || to == from {
                    return Err(format!("{item}易手对象无效：「{from}」→「{to}」"));
                }
                self.owners.insert(item, to);
            }
            动用(item, who) => self.holds(item, who)?,
            起因(name) => {
                if name.trim().is_empty() || !self.threads.insert(name) {
                    return Err(format!("伏笔「{name}」为空或已在未结清单中"));
                }
            }
            了结(name, end) => {
                if end.trim().is_empty() {
                    return Err(format!("伏笔「{name}」的了结说明不能为空"));
                }
                if !self.threads.remove(name) {
                    return Err(format!("没有尚未了结的伏笔「{name}」"));
                }
            }
            学年(n, title) => {
                if n != self.year + 1 || n > 7 || title.trim().is_empty() {
                    return Err(format!(
                        "当前学年{}，不能开启第{n}学年「{title}」",
                        self.year
                    ));
                }
                self.year = n;
                self.house_cup.scores = [0; 4];
            }
            加分(h, pts, reason) => {
                if reason.trim().is_empty() {
                    return Err("加分事由不能为空".into());
                }
                self.house_cup.add(h, pts)?;
            }
            扣分(h, pts, reason) => {
                if reason.trim().is_empty() {
                    return Err("扣分事由不能为空".into());
                }
                self.house_cup.deduct(h, pts)?;
            }
            颁学院杯(h) => {
                if self.year == 0 {
                    return Err("尚未开启学年，不能颁发学院杯".into());
                }
                self.house_cup.award(self.year, h)?;
            }
            开赛(home, away) => self.quidditch.start(home, away)?,
            进球(team, pts) => self.quidditch.goal(team, pts)?,
            捕飞贼(team, seeker) => self.quidditch.catch_snitch(team, seeker)?,
            拨动时间(who, hours) => {
                self.holds(A::时间转换器, who)?;
                if hours == 0 {
                    return Err("拨动时间小时数必须大于零".into());
                }
                if self.time_loop != TimeLoop::常态 {
                    return Err("时间环尚未闭合，不能再次拨动时间转换器".into());
                }
                self.time_loop = TimeLoop::回溯中 { hours };
            }
            闭合时间环(reason) => {
                if !matches!(self.time_loop, TimeLoop::回溯中 { .. }) {
                    return Err("当前不在回溯时间环中，无需闭合".into());
                }
                if reason.trim().is_empty() {
                    return Err("闭合时间环必须写明因果缘由".into());
                }
                self.time_loop = TimeLoop::常态;
            }
            魔杖认主(who) => {
                if who.trim().is_empty() {
                    return Err("老魔杖主人姓名不能为空".into());
                }
                if self.elder_master.is_some() {
                    return Err(format!("老魔杖已有认主记录，须用魔杖易主：{who}"));
                }
                self.elder_master = Some(who);
            }
            魔杖易主(from, to) => {
                if self.elder_master != Some(from) {
                    return Err(format!("老魔杖效忠的主人不是{from}"));
                }
                if to.trim().is_empty() || to == from {
                    return Err(format!("老魔杖新主人无效：「{to}」"));
                }
                self.elder_master = Some(to);
            }
            毁魂(h, by, bane) => {
                if by.trim().is_empty() {
                    return Err("毁魂执行者不能为空".into());
                }
                if self.destroyed_horcruxes.contains_key(&h) {
                    return Err(format!("魂器{h}已经被毁，不能重复毁魂"));
                }
                if h == H::哈利伤疤 && (by != "伏地魔" || bane != B::索命咒) {
                    return Err("哈利伤疤只能由伏地魔以索命咒摧毁".into());
                }
                if bane == B::索命咒 && h != H::哈利伤疤 {
                    return Err(format!("索命咒不能用于摧毁魂器{h}"));
                }
                match bane {
                    B::格兰芬多宝剑 => self.holds(A::格兰芬多宝剑, by)?,
                    B::蛇怪毒牙 => self.holds(A::蛇怪毒牙, by)?,
                    B::厉火 | B::索命咒 => {}
                }
                self.destroyed_horcruxes.insert(h, (by, bane));
            }
            终局对决 => {
                if self.status(伏地魔) != S::黑魔王 {
                    return Err("伏地魔尚未成为黑魔王，不能进入终局对决".into());
                }
                self.holds(A::老魔杖, "伏地魔")?;
                if self.elder_master != Some("哈利") {
                    return Err("老魔杖真正效忠的主人不是哈利".into());
                }
                if !self.all_horcruxes_destroyed() {
                    return Err("七大魂器尚未全部摧毁，不能进入终局对决".into());
                }
                if self.status(哈利) == S::假死 {
                    return Err("哈利仍处于假死状态，尚未归来，不能进入终局对决".into());
                }
                if !self.harry_survived_avada {
                    return Err("哈利尚未在禁林经受索命咒并假死归来".into());
                }
                self.final_duel_won = true;
            }
        }
        Ok(())
    }

    pub fn finish(&self) -> Result<(), String> {
        if self.year != 7 {
            return Err(format!("全书学年停在第{}学年，未走完七学年", self.year));
        }
        if !self.all_horcruxes_destroyed() {
            return Err("合卷时仍有魂器未毁".into());
        }
        if !self.final_duel_won {
            return Err("终局对决尚未获胜".into());
        }
        if self.status(Person::伏地魔) != Status::消亡 {
            return Err("伏地魔在合卷时并未消亡".into());
        }
        if self.status(Person::哈利) != Status::傲罗 {
            return Err(format!(
                "哈利合卷身份为{}，应为傲罗",
                self.status(Person::哈利)
            ));
        }
        if self.elder_master != Some("哈利") {
            return Err("合卷时老魔杖的真正主人不是哈利".into());
        }
        if self.time_loop != TimeLoop::常态 {
            return Err("合卷时仍有未闭合的时间环".into());
        }
        if self.quidditch.active.is_some() {
            return Err("合卷时仍有未结束的魁地奇比赛".into());
        }
        if !self.faces.is_empty() {
            return Err(format!("合卷时仍有人未解除复方汤剂易容：{:?}", self.faces));
        }
        if !self.threads.is_empty() {
            return Err(format!("合卷时仍有未了结的伏笔：{:?}", self.threads));
        }
        for &(item, expected) in crate::CLOSING_OWNERS {
            match self.owner(item) {
                Some(actual) if actual == expected => {}
                Some(actual) => {
                    return Err(format!("{item}合卷应归{expected}，实际在{actual}处"));
                }
                None => return Err(format!("{item}尚未入册，合卷时应归{expected}")),
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceError {
    pub chapter: u16,
    pub book: u8,
    pub book_chapter: u8,
    pub scene: usize,
    pub step: usize,
    pub code: &'static str,
    pub reason: String,
}

impl fmt::Display for TraceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "第{}部第{}章（总第{}回）第{}幕 {} · {}",
            self.book, self.book_chapter, self.chapter, self.scene, self.code, self.reason
        )
    }
}

impl std::error::Error for TraceError {}

#[derive(Debug)]
pub struct Frame {
    pub scene: &'static Scene,
    pub state: State,
}

#[derive(Debug)]
pub struct Record {
    pub chapter: &'static Chapter,
    pub frames: Vec<Frame>,
}

#[derive(Debug)]
pub struct Journey {
    index: Index,
    pub records: Vec<Record>,
    pub end: State,
}

impl Journey {
    pub fn replay(volumes: &'static [&'static [Chapter]]) -> Result<Self, TraceError> {
        let mut index = Index::default();
        let mut state = State::default();
        let mut records = Vec::new();
        for volume in volumes {
            for chapter in volume.iter() {
                let number = chapter.number;
                let at_error = |scene: usize, step: usize, code: &'static str, reason: String| {
                    TraceError {
                        chapter: number,
                        book: chapter.book,
                        book_chapter: chapter.book_chapter,
                        scene,
                        step,
                        code,
                        reason,
                    }
                };
                if number as usize != records.len() + 1 || chapter.scenes.is_empty() {
                    return Err(at_error(
                        0,
                        0,
                        "开章",
                        "总回次必须从 1 连续递增且每章至少一幕".into(),
                    ));
                }
                let mut frames = Vec::new();
                for (idx, scene) in chapter.scenes.iter().enumerate() {
                    let at = SceneRef {
                        number,
                        book: chapter.book,
                        book_chapter: chapter.book_chapter,
                        scene: idx + 1,
                        place: scene.place,
                    };
                    for (ei, &(event, code)) in scene.events.iter().enumerate() {
                        index
                            .apply(at, event, &mut state)
                            .map_err(|reason| at_error(idx + 1, ei + 1, code, reason))?;
                    }
                    frames.push(Frame {
                        scene,
                        state: state.clone(),
                    });
                }
                records.push(Record { chapter, frames });
            }
        }
        Ok(Self {
            index,
            records,
            end: state,
        })
    }

    pub fn record(&self, number: u16) -> Option<&Record> {
        self.records.get(number.checked_sub(1)? as usize)
    }

    pub fn record_bc(&self, book: u8, book_chapter: u8) -> Option<&Record> {
        self.records
            .iter()
            .find(|r| r.chapter.book == book && r.chapter.book_chapter == book_chapter)
    }

    pub fn after(&self, number: u16) -> Option<&State> {
        Some(&self.record(number)?.frames.last()?.state)
    }

    pub fn after_bc(&self, book: u8, book_chapter: u8) -> Option<&State> {
        Some(&self.record_bc(book, book_chapter)?.frames.last()?.state)
    }

    pub fn finish(&self) -> Result<(), String> {
        self.end.finish()
    }

    pub fn transfers(&self, item: Artifact) -> impl Iterator<Item = &Transfer> + '_ {
        self.index
            .transfers
            .iter()
            .filter(move |entry| entry.item == item)
    }

    pub fn threads(&self) -> &[StoryThread] {
        &self.index.threads
    }

    pub fn horcruxes(&self) -> &[(SceneRef, HorcruxDestruction)] {
        &self.index.horcruxes
    }

    pub fn wand_masters(&self) -> &[(SceneRef, Option<&'static str>, &'static str)] {
        &self.index.wand_masters
    }

    pub fn events(&self) -> impl Iterator<Item = (SceneRef, Event, &'static str)> + '_ {
        self.records.iter().flat_map(|r| {
            r.frames.iter().enumerate().flat_map(move |(idx, f)| {
                let at = SceneRef {
                    number: r.chapter.number,
                    book: r.chapter.book,
                    book_chapter: r.chapter.book_chapter,
                    scene: idx + 1,
                    place: f.scene.place,
                };
                f.scene
                    .events
                    .iter()
                    .map(move |&(event, code)| (at, event, code))
            })
        })
    }

    pub fn identities(
        &self,
        who: Person,
    ) -> impl Iterator<Item = (SceneRef, Event, &'static str)> + '_ {
        self.events().filter(move |&(_, event, _)| match event {
            Event::转身(p, ..) | Event::饮复方汤剂(p, _) | Event::药效消退(p) => {
                p == who
            }
            _ => false,
        })
    }

    pub fn spell_history(
        &self,
        spell: Spell,
    ) -> impl Iterator<Item = (SceneRef, Person, Event, &'static str)> + '_ {
        self.events().filter_map(move |(at, event, code)| {
            let (who, s) = event.spell_use()?;
            (s == spell).then_some((at, who, event, code))
        })
    }

    pub fn counts(&self) -> (usize, usize, usize) {
        let (mut scenes, mut events, mut chars) = (0, 0, 0);
        for frame in self.records.iter().flat_map(|r| &r.frames) {
            scenes += 1;
            events += frame.scene.events.len();
            chars += frame
                .scene
                .paragraphs
                .iter()
                .map(|p| p.chars().count())
                .sum::<usize>();
        }
        (scenes, events, chars)
    }
}

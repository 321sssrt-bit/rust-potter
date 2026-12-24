//! 魔法世界的类型与规则。人物、咒语、器物、学院、魂器各有专属类型，不能混填。
use std::collections::BTreeMap;
use std::fmt;

macro_rules! names {
    (pub enum $name:ident { $($v:ident),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($v),+ }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$v),+];
        }

        impl std::str::FromStr for $name {
            type Err = ();
            fn from_str(name: &str) -> Result<Self, Self::Err> {
                match name.trim() {
                    $(stringify!($v) => Ok(Self::$v),)+
                    _ => Err(()),
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(match self { $(Self::$v => stringify!($v)),+ })
            }
        }
    };
}

names! { pub enum Person {
    哈利, 罗恩, 赫敏, 金妮, 纳威, 卢娜, 德拉科, 塞德里克, 弗雷德, 乔治, 珀西, 邓布利多,
    麦格, 斯内普, 海格, 小天狼星, 卢平, 穆迪, 斯拉格霍恩, 莫丽, 亚瑟, 唐克斯, 洛哈特,
    多比, 克利切, 伏地魔, 奇洛, 虫尾巴, 贝拉, 卢修斯, 小巴蒂, 乌姆里奇
} }

pub const TRIO: [Person; 3] = [Person::哈利, Person::罗恩, Person::赫敏];

names! { pub enum Status {
    未现, 寄人篱下, 学生, 退学, 毕业, 流亡, 被困, 负伤, 教授, 校长, 钥匙保管员,
    魔法部, 傲罗, 凤凰社, 食死徒, 家养小精灵, 自由精灵, 残魂, 黑魔王, 假死, 已逝, 消亡
} }

impl Status {
    /// 人物能否从当前身份或处境转为下一种。
    pub fn permits(self, who: Person, next: Self) -> bool {
        use Person::*;
        use Status::*;
        if self == next || matches!(self, 已逝 | 消亡) {
            return false;
        }
        if who == 伏地魔 {
            return matches!((self, next), (未现, 残魂) | (残魂, 黑魔王) | (黑魔王, 消亡));
        }
        if matches!(next, 残魂 | 黑魔王 | 消亡) {
            return false;
        }
        if matches!(who, 多比 | 克利切) {
            return matches!(
                (self, next),
                (未现, 家养小精灵)
                    | (家养小精灵, 自由精灵 | 负伤 | 被困 | 已逝)
                    | (自由精灵, 负伤 | 被困 | 已逝)
                    | (负伤 | 被困, 家养小精灵 | 自由精灵 | 已逝)
            );
        }
        if matches!(next, 家养小精灵 | 自由精灵) {
            return false;
        }
        if who == 哈利 {
            return matches!(
                (self, next),
                (未现, 寄人篱下)
                    | (寄人篱下, 学生 | 流亡)
                    | (学生, 寄人篱下 | 负伤 | 被困 | 流亡 | 毕业 | 傲罗)
                    | (负伤 | 被困, 学生 | 流亡 | 寄人篱下)
                    | (流亡, 学生 | 负伤 | 被困 | 假死 | 毕业 | 傲罗)
                    | (假死, 流亡 | 毕业)
                    | (毕业, 傲罗)
            );
        }
        if matches!(next, 寄人篱下 | 假死) {
            return false;
        }
        if who == 海格 {
            if (self, next) == (未现, 钥匙保管员) || next == 已逝 {
                return true;
            }
            let active = [钥匙保管员, 教授, 凤凰社, 被困, 流亡, 负伤];
            return active.contains(&self) && active.contains(&next);
        }
        if next == 钥匙保管员 {
            return false;
        }
        if (self == 校长 || next == 校长) && !matches!(who, 邓布利多 | 斯内普 | 麦格 | 乌姆里奇)
        {
            return false;
        }
        if self == 未现 {
            return matches!(
                next,
                学生 | 毕业 | 教授 | 校长 | 魔法部 | 傲罗 | 凤凰社 | 食死徒 | 被困 | 流亡
            );
        }
        if next == 已逝 {
            return true;
        }
        let alive = [
            学生, 退学, 毕业, 流亡, 被困, 负伤, 教授, 校长, 魔法部, 傲罗, 凤凰社, 食死徒,
        ];
        alive.contains(&self) && alive.contains(&next)
    }
}

names! { pub enum Spell {
    荧光闪烁, 阿拉霍洞开, 羽加迪姆勒维奥萨, 统统石化, 除你武器, 速速禁锢, 飞来咒,
    昏昏倒地, 盔甲护身, 障碍重重, 粉身碎骨, 一忘皆空, 咒立停, 清水如泉, 无声无息,
    火焰熊熊, 速速变大, 幻影显形, 呼神护卫, 滑稽滑稽, 蛇佬腔, 大脑封闭术, 摄神取念,
    阿尼马格斯, 神锋无影, 厉火咒, 闪回前咒, 赤胆忠心咒, 牢不可破的誓言,
    阿瓦达索命, 钻心剜骨, 魂魄出窍
} }

names! { pub enum Artifact {
    老魔杖, 复活石, 隐形衣, 里德尔日记, 马沃罗戒指, 斯莱特林挂坠盒, 赫奇帕奇金杯,
    拉文克劳冠冕, 冬青木魔杖, 紫杉木魔杖, 山楂木魔杖, 格兰芬多宝剑, 分院帽,
    活点地图, 时间转换器, 光轮2000, 火弩箭, 魔法石, 厄里斯魔镜, 飞天汽车,
    蛇怪毒牙, 冥想盆, 火焰杯, 三强杯, 熄灯器, 双面镜, 混血王子魔药书, 福灵剂,
    金色飞贼, 诗翁彼豆故事集, 预言球, 多比的袜子, 霍格沃茨录取信, 记忆球,
    毒项链, 假挂坠盒
} }

names! { pub enum House { 格兰芬多, 斯莱特林, 拉文克劳, 赫奇帕奇 } }

names! { pub enum Horcrux { 日记, 戒指, 挂坠盒, 金杯, 冠冕, 哈利伤疤, 纳吉尼 } }

names! { pub enum Bane { 蛇怪毒牙, 格兰芬多宝剑, 厉火, 索命咒 } }

/// 学院杯账本：按学院累计得分，严格领先者夺冠，颁杯后清零进入下一学年。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HouseCup {
    pub scores: [u16; 4],
    pub champions: Vec<(u8, House)>,
}

impl HouseCup {
    pub fn add(&mut self, house: House, pts: u16) -> Result<(), String> {
        if pts == 0 {
            return Err("加分必须大于零".into());
        }
        let score = &mut self.scores[house as usize];
        *score = score.saturating_add(pts);
        Ok(())
    }

    pub fn deduct(&mut self, house: House, pts: u16) -> Result<(), String> {
        if pts == 0 {
            return Err("扣分必须大于零".into());
        }
        let score = &mut self.scores[house as usize];
        *score = score.saturating_sub(pts);
        Ok(())
    }

    pub fn award(&mut self, year: u8, house: House) -> Result<(), String> {
        let mine = self.scores[house as usize];
        let leads = House::ALL
            .iter()
            .filter(|&&other| other != house)
            .all(|&other| mine > self.scores[other as usize]);
        if !leads {
            return Err(format!(
                "{house}得分{mine}未严格高于其余三院，不能颁发学院杯"
            ));
        }
        self.champions.push((year, house));
        self.scores = [0; 4];
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchResult {
    pub home: &'static str,
    pub away: &'static str,
    pub home_score: u16,
    pub away_score: u16,
    pub seeker: &'static str,
    pub snitch_team: &'static str,
    pub winner: &'static str,
}

/// 魁地奇赛局：追球进球十分，飞贼一百五十分，胜负看总分而非谁先抓到飞贼。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Quidditch {
    pub active: Option<(&'static str, &'static str, u16, u16)>,
    pub results: Vec<MatchResult>,
}

impl Quidditch {
    pub fn start(&mut self, home: &'static str, away: &'static str) -> Result<(), String> {
        if self.active.is_some() {
            return Err("上一场魁地奇比赛尚未结束".into());
        }
        if home.trim().is_empty() || away.trim().is_empty() || home == away {
            return Err("魁地奇对阵双方必须非空且不同".into());
        }
        self.active = Some((home, away, 0, 0));
        Ok(())
    }

    pub fn goal(&mut self, team: &'static str, pts: u16) -> Result<(), String> {
        let Some((home, away, hs, aws)) = self.active else {
            return Err("没有正在进行的魁地奇比赛".into());
        };
        if pts == 0 || pts % 10 != 0 {
            return Err(format!("进球得分{pts}不是十分整倍数"));
        }
        if team != home && team != away {
            return Err(format!("{team}不在本场对阵双方中"));
        }
        self.active = Some((
            home,
            away,
            if team == home {
                hs.saturating_add(pts)
            } else {
                hs
            },
            if team == away {
                aws.saturating_add(pts)
            } else {
                aws
            },
        ));
        Ok(())
    }

    pub fn catch_snitch(&mut self, team: &'static str, seeker: &'static str) -> Result<(), String> {
        let Some((home, away, hs, aws)) = self.active else {
            return Err("没有正在进行的魁地奇比赛".into());
        };
        if seeker.trim().is_empty() {
            return Err("抓到飞贼的找球手姓名不能为空".into());
        }
        if team != home && team != away {
            return Err(format!("{team}不在本场对阵双方中"));
        }
        let home_score = if team == home {
            hs.saturating_add(150)
        } else {
            hs
        };
        let away_score = if team == away {
            aws.saturating_add(150)
        } else {
            aws
        };
        let winner = if home_score > away_score {
            home
        } else if away_score > home_score {
            away
        } else {
            "平局"
        };
        self.results.push(MatchResult {
            home,
            away,
            home_score,
            away_score,
            seeker,
            snitch_team: team,
            winner,
        });
        self.active = None;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TimeLoop {
    #[default]
    常态,
    回溯中 {
        hours: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HorcruxDestruction {
    pub horcrux: Horcrux,
    pub destroyer: &'static str,
    pub bane: Bane,
}

/// 这些变体就是全书使用的强校验指令。对白与景物交给叙述，因果交给状态机。
///
/// 宝物不能填进咒语参数。即使哈利持有老魔杖，以下表达式也无法通过类型检查。
/// ```compile_fail,E0308
/// use harry_potter::{Artifact::老魔杖, Event::施咒, Person::哈利};
/// let _ = 施咒(哈利, 老魔杖);
/// ```
///
/// 非人物枚举也不能充当人物身份参数。
/// ```compile_fail,E0308
/// use harry_potter::{Event::转身, House::格兰芬多, Status};
/// let _ = 转身(格兰芬多, Status::未现, Status::学生);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    转身(Person, Status, Status),
    饮复方汤剂(Person, &'static str),
    药效消退(Person),
    习得(Person, Spell),
    施咒(Person, Spell),
    得物(Artifact, &'static str),
    易手(Artifact, &'static str, &'static str),
    动用(Artifact, &'static str),
    起因(&'static str),
    了结(&'static str, &'static str),
    学年(u8, &'static str),
    加分(House, u16, &'static str),
    扣分(House, u16, &'static str),
    颁学院杯(House),
    开赛(&'static str, &'static str),
    进球(&'static str, u16),
    捕飞贼(&'static str, &'static str),
    拨动时间(&'static str, u8),
    闭合时间环(&'static str),
    魔杖认主(&'static str),
    魔杖易主(&'static str, &'static str),
    毁魂(Horcrux, &'static str, Bane),
    终局对决,
}

pub type HorcruxLedger = BTreeMap<Horcrux, (&'static str, Bane)>;

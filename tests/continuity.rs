use harry_potter::Artifact::*;
use harry_potter::Event::*;
use harry_potter::Horcrux::*;
use harry_potter::House::*;
use harry_potter::Person::*;
use harry_potter::Spell::*;
use harry_potter::Status::*;
use harry_potter::{
    Artifact, Bane, CLOSING_OWNERS, Chapter, Event, Horcrux, House, Journey, Person, Quidditch,
    Scene, SceneRef, Spell, State, Status, TRIO, TimeLoop, Verdict, assert_spells, run,
};

static V1: &[Chapter] = &[
    harry_potter::回!(
        1,
        1,
        1,
        "大难不死的男孩",
        "伤疤与黑魔王",
        harry_potter::幕!(
            "女贞路",
            [
                转身(哈利, 未现, 寄人篱下),
                转身(伏地魔, 未现, 残魂),
                转身(邓布利多, 未现, 校长),
                起因("伏地魔残魂未灭"),
                起因("哈利伤疤之谜"),
                习得(哈利, 荧光闪烁),
                施咒(哈利, 荧光闪烁)
            ],
            "女贞路的夜色里落下一道绿光，随后只剩孩子的啼哭。"
        ),
        harry_potter::幕!(
            "校长室",
            [
                得物(老魔杖, "邓布利多"),
                魔杖认主("邓布利多"),
                得物(分院帽, "霍格沃茨"),
                动用(分院帽, "霍格沃茨"),
                得物(熄灯器, "罗恩")
            ],
            "老魔杖安静躺在桌后，分院帽打了个哈欠。"
        )
    ),
    harry_potter::回!(
        2,
        1,
        2,
        "对角巷与分院仪式",
        "一百五十分与十分",
        harry_potter::幕!(
            "格兰芬多塔楼",
            [
                学年(1, "魔法石"),
                转身(哈利, 寄人篱下, 学生),
                得物(隐形衣, "哈利"),
                得物(活点地图, "哈利"),
                得物(冬青木魔杖, "哈利"),
                加分(斯莱特林, 472, "斯莱特林上半学年累计"),
                加分(格兰芬多, 472, "格兰芬多上半学年累计")
            ],
            "城堡楼梯总在转弯，羊皮纸地图在烛光下展开。"
        ),
        harry_potter::幕!(
            "魁地奇球场",
            [
                开赛("格兰芬多", "斯莱特林"),
                进球("格兰芬多", 20),
                进球("斯莱特林", 60),
                捕飞贼("格兰芬多", "哈利")
            ],
            "金色飞贼掠过球门立柱，看台上一片惊呼。"
        ),
        harry_potter::幕!(
            "年终礼堂",
            [
                加分(格兰芬多, 10, "纳威挺身拦阻朋友的勇气"),
                颁学院杯(格兰芬多)
            ],
            "纳威的勇气为格兰芬多添上最后十分。"
        )
    ),
];

static V2: &[Chapter] = &[harry_potter::回!(
    3,
    2,
    1,
    "密室里的声音",
    "蛇牙与日记",
    harry_potter::幕!(
        "密室",
        [
            学年(2, "密室"),
            得物(蛇怪毒牙, "哈利"),
            毁魂(日记, "哈利", Bane::蛇怪毒牙),
            转身(赫敏, 未现, 学生),
            习得(赫敏, 阿拉霍洞开),
            施咒(赫敏, 阿拉霍洞开)
        ],
        "石柱投下长影，毒牙刺穿了日记本。"
    ),
    harry_potter::幕!(
        "斯莱特林走廊",
        [
            饮复方汤剂(哈利, "高尔"),
            转身(哈利, 学生, 负伤),
            转身(哈利, 负伤, 学生)
        ],
        "药水苦涩，镜中人换了一张圆脸。"
    ),
    harry_potter::幕!(
        "校医院",
        [药效消退(哈利), 得物(火弩箭, "哈利")],
        "一小时后镜中人恢复了哈利的模样。"
    )
)];

static V3: &[Chapter] = &[harry_potter::回!(
    4,
    3,
    1,
    "时间转换器",
    "三小时前的援手",
    harry_potter::幕!(
        "钟塔庭院",
        [
            学年(3, "阿兹卡班的囚徒"),
            得物(时间转换器, "赫敏"),
            拨动时间("赫敏", 3)
        ],
        "项链上的沙漏倒转，指针飞快地往回走。"
    ),
    harry_potter::幕!(
        "禁林边缘",
        [
            闭合时间环("救下巴克比克与小天狼星"),
            易手(时间转换器, "赫敏", "魔法部"),
            得物(诗翁彼豆故事集, "赫敏"),
            习得(哈利, 呼神护卫),
            施咒(哈利, 呼神护卫)
        ],
        "银色牡鹿穿过湖面，时间环严丝合缝地扣上。"
    )
)];

static V4: &[Chapter] = &[harry_potter::回!(
    5,
    4,
    1,
    "魁地奇世界杯",
    "克鲁姆的飞贼",
    harry_potter::幕!(
        "世界杯球场",
        [
            学年(4, "火焰杯"),
            开赛("爱尔兰", "保加利亚"),
            进球("爱尔兰", 170),
            进球("保加利亚", 10),
            捕飞贼("保加利亚", "克鲁姆")
        ],
        "克鲁姆俯冲抓到飞贼，计分牌却停在爱尔兰一百七十分。"
    ),
    harry_potter::幕!(
        "帐篷营地",
        [得物(冥想盆, "霍格沃茨")],
        "营地的篝火映着银蓝色的冥想盆边缘。"
    )
)];

static V5: &[Chapter] = &[harry_potter::回!(
    6,
    5,
    1,
    "凤凰社总部",
    "冈特家的戒指",
    harry_potter::幕!(
        "格里莫广场十二号",
        [
            学年(5, "凤凰社"),
            得物(格兰芬多宝剑, "邓布利多"),
            毁魂(戒指, "邓布利多", Bane::格兰芬多宝剑)
        ],
        "宝剑落下，戒指上的裂纹里渗出一缕黑烟。"
    )
)];

static V6: &[Chapter] = &[harry_potter::回!(
    7,
    6,
    27,
    "混血王子的魔药书",
    "天文塔上的坠落",
    harry_potter::幕!(
        "有求必应屋",
        [
            学年(6, "混血王子"),
            易手(格兰芬多宝剑, "邓布利多", "罗恩"),
            毁魂(挂坠盒, "罗恩", Bane::格兰芬多宝剑)
        ],
        "罗恩用剑柄压稳挂坠盒，一剑劈开金链。"
    ),
    harry_potter::幕!(
        "校长室",
        [
            魔杖易主("邓布利多", "德拉科"),
            易手(老魔杖, "邓布利多", "邓布利多坟墓")
        ],
        "邓布利多的手垂落，老魔杖易主而物理归属未变。"
    ),
    harry_potter::幕!(
        "天文塔",
        [
            魔杖易主("德拉科", "哈利"),
            易手(老魔杖, "邓布利多坟墓", "伏地魔"),
            转身(伏地魔, 残魂, 黑魔王)
        ],
        "伏地魔从坟冢中取走老魔杖，不知忠诚已归他人。"
    )
)];

static V7: &[Chapter] = &[harry_potter::回!(
    8,
    7,
    1,
    "禁林与终局",
    "接骨木魔杖的最后主人",
    harry_potter::幕!(
        "禁林入口",
        [
            学年(7, "死亡圣器"),
            易手(蛇怪毒牙, "哈利", "赫敏"),
            毁魂(金杯, "赫敏", Bane::蛇怪毒牙),
            毁魂(冠冕, "克拉布", Bane::厉火),
            得物(复活石, "哈利"),
            易手(复活石, "哈利", "禁林"),
            易手(格兰芬多宝剑, "罗恩", "纳威"),
            转身(哈利, 学生, 流亡)
        ],
        "赫敏砸碎金杯，冠冕在厉火中化作灰烬，哈利把复活石留在禁林。"
    ),
    harry_potter::幕!(
        "禁林空地",
        [
            毁魂(哈利伤疤, "伏地魔", Bane::索命咒),
            转身(哈利, 流亡, 假死),
            转身(哈利, 假死, 流亡),
            毁魂(纳吉尼, "纳威", Bane::格兰芬多宝剑),
            终局对决,
            易手(老魔杖, "伏地魔", "哈利")
        ],
        "绿光闪过之后，纳威挥剑斩下巨蛇头颅，老魔杖拒绝伤害真正的主人。"
    ),
    harry_potter::幕!(
        "霍格沃茨礼堂",
        [
            易手(老魔杖, "哈利", "邓布利多坟墓"),
            易手(格兰芬多宝剑, "纳威", "分院帽"),
            转身(哈利, 流亡, 毕业),
            转身(哈利, 毕业, 傲罗),
            转身(伏地魔, 黑魔王, 消亡),
            了结("伏地魔残魂未灭", "伏地魔在终局对决后彻底消亡"),
            了结("哈利伤疤之谜", "伤疤中的最后魂片已被伏地魔亲手毁去")
        ],
        "礼堂天窗透进晨光，老魔杖回到坟墓，哈利选择了傲罗的道路。"
    )
)];

static MINI_VOLUMES: &[&[Chapter]] = &[V1, V2, V3, V4, V5, V6, V7];
const _: () = assert_spells(MINI_VOLUMES);

fn locate(journey: &Journey, target: Event) -> (u16, usize, usize) {
    for record in &journey.records {
        for (s_idx, frame) in record.frames.iter().enumerate() {
            if let Some(pos) = frame.scene.events.iter().position(|(e, _)| *e == target) {
                return (record.chapter.number, s_idx + 1, pos + 1);
            }
        }
    }
    panic!("event not found in mini book: {target:?}");
}

fn act_all(state: &mut State, events: &[Event]) -> Result<(), String> {
    for &event in events {
        state.act(event)?;
    }
    Ok(())
}

#[test]
fn enum_lengths_names_and_trio() {
    assert_eq!(Person::ALL.len(), 32);
    assert_eq!(Status::ALL.len(), 22);
    assert_eq!(Spell::ALL.len(), 32);
    assert_eq!(Artifact::ALL.len(), 36);
    assert_eq!(House::ALL.len(), 4);
    assert_eq!(Horcrux::ALL.len(), 7);
    assert_eq!(Bane::ALL.len(), 4);
    assert_eq!(TRIO, [哈利, 罗恩, 赫敏]);
    for &p in Person::ALL {
        assert_eq!(p.to_string().parse::<Person>(), Ok(p));
    }
    for &s in Spell::ALL {
        assert_eq!(s.to_string().parse::<Spell>(), Ok(s));
    }
    assert_eq!("不存在的角色".parse::<Person>(), Err(()));
    assert_eq!(格兰芬多.to_string(), "格兰芬多");
}

#[test]
fn status_permits_special_roles_and_immortality_bans() {
    assert!(!学生.permits(罗恩, 学生));
    assert!(!已逝.permits(哈利, 流亡));
    assert!(!已逝.permits(罗恩, 学生));
    assert!(!消亡.permits(伏地魔, 残魂));
    assert!(!已逝.permits(哈利, 假死));

    assert!(未现.permits(伏地魔, 残魂));
    assert!(残魂.permits(伏地魔, 黑魔王));
    assert!(黑魔王.permits(伏地魔, 消亡));
    assert!(!未现.permits(伏地魔, 黑魔王));
    assert!(!黑魔王.permits(伏地魔, 流亡));
    assert!(!未现.permits(罗恩, 残魂));
    assert!(!凤凰社.permits(哈利, 黑魔王));
    assert!(!教授.permits(邓布利多, 消亡));

    assert!(未现.permits(哈利, 寄人篱下));
    assert!(寄人篱下.permits(哈利, 学生));
    assert!(学生.permits(哈利, 流亡));
    assert!(流亡.permits(哈利, 假死));
    assert!(假死.permits(哈利, 流亡));
    assert!(假死.permits(哈利, 毕业));
    assert!(毕业.permits(哈利, 傲罗));
    assert!(!未现.permits(罗恩, 寄人篱下));
    assert!(!流亡.permits(罗恩, 假死));
    assert!(!学生.permits(哈利, 假死));
    assert!(!未现.permits(哈利, 学生));

    assert!(未现.permits(多比, 家养小精灵));
    assert!(家养小精灵.permits(多比, 自由精灵));
    assert!(自由精灵.permits(多比, 负伤));
    assert!(负伤.permits(多比, 家养小精灵));
    assert!(家养小精灵.permits(克利切, 已逝));
    assert!(!未现.permits(罗恩, 家养小精灵));
    assert!(!学生.permits(哈利, 自由精灵));
    assert!(!家养小精灵.permits(多比, 教授));

    assert!(未现.permits(海格, 钥匙保管员));
    assert!(!未现.permits(海格, 教授));
    assert!(钥匙保管员.permits(海格, 教授));
    assert!(教授.permits(海格, 凤凰社));
    assert!(凤凰社.permits(海格, 被困));
    assert!(被困.permits(海格, 教授));
    assert!(流亡.permits(海格, 已逝));
    assert!(!未现.permits(罗恩, 钥匙保管员));
    assert!(!学生.permits(哈利, 钥匙保管员));

    assert!(未现.permits(邓布利多, 校长));
    assert!(食死徒.permits(斯内普, 校长));
    assert!(教授.permits(麦格, 校长));
    assert!(魔法部.permits(乌姆里奇, 校长));
    assert!(!未现.permits(罗恩, 校长));
    assert!(!教授.permits(纳威, 校长));
    assert!(!未现.permits(海格, 校长));

    assert!(未现.permits(罗恩, 学生));
    assert!(学生.permits(罗恩, 退学));
    assert!(退学.permits(罗恩, 毕业));
    assert!(毕业.permits(罗恩, 傲罗));
    assert!(学生.permits(罗恩, 食死徒));
    assert!(学生.permits(罗恩, 已逝));
    assert!(!未现.permits(罗恩, 负伤));
    assert!(!未现.permits(罗恩, 已逝));
    assert!(!未现.permits(罗恩, 退学));
}

#[test]
fn spells_and_stub_book_and_compile_time_table() {
    assert_eq!(习得(哈利, 荧光闪烁).spell_use(), Some((哈利, 荧光闪烁)));
    assert_eq!(施咒(哈利, 荧光闪烁).spell_use(), Some((哈利, 荧光闪烁)));
    assert_eq!(得物(老魔杖, "哈利").spell_use(), None);
    assert_eq!(终局对决.spell_use(), None);
    const VALID: &[&[Chapter]] = &[V1];
    assert_spells(VALID);
    assert!(!harry_potter::BOOK.is_empty());
    let current = run().expect("current assembled book must replay");
    assert!(current.records.len() >= 17);
    assert!(current.after_bc(1, 17).unwrap().knows(哈利, 蛇佬腔));
    assert_eq!(
        current
            .after_bc(1, 17)
            .unwrap()
            .house_cup()
            .champions
            .first(),
        Some(&(1, 格兰芬多))
    );
    // 真实书稿试演：删掉 1.17 纳威那 10 分，格兰芬多 472==472 平分，颁学院杯当场报错！
    let neville_step = current
        .events()
        .find_map(|(at, ev, _)| {
            if at.book == 1 && at.book_chapter == 17 && matches!(ev, 加分(格兰芬多, 10, _)) {
                let rec = current.record_bc(1, 17).unwrap();
                let frame = &rec.frames[at.scene - 1];
                let step = frame
                    .scene
                    .events
                    .iter()
                    .position(|&(e, _)| e == ev)
                    .unwrap()
                    + 1;
                Some((at.scene, step))
            } else {
                None
            }
        })
        .expect("book 1 ch 17 must contain Neville's +10 points");
    let omit_neville = current
        .rehearse_bc(1, 17, neville_step.0, neville_step.1, None)
        .unwrap();
    assert!(matches!(
        omit_neville.verdict,
        Verdict::Conflict(ref e) if e.book == 1 && e.book_chapter == 17
    ));

    let mut state = State::default();
    assert!(state.act(施咒(哈利, 荧光闪烁)).is_err());
    state.act(转身(哈利, 未现, 寄人篱下)).unwrap();
    assert!(state.act(施咒(哈利, 荧光闪烁)).is_err());
    state.act(习得(哈利, 荧光闪烁)).unwrap();
    let snapshot = state.clone();
    assert!(state.act(习得(哈利, 荧光闪烁)).is_err());
    assert_eq!(state, snapshot);
    state.act(施咒(哈利, 荧光闪烁)).unwrap();
    assert!(state.knows(哈利, 荧光闪烁));
    assert_eq!(state.known_spells(哈利).count(), 1);

    let mut other = State::default();
    other.act(转身(伏地魔, 未现, 残魂)).unwrap();
    other.act(转身(奇洛, 未现, 教授)).unwrap();
    other.act(习得(伏地魔, 阿瓦达索命)).unwrap();
    other.act(转身(奇洛, 教授, 已逝)).unwrap();
    assert!(other.act(习得(奇洛, 一忘皆空)).is_err());
    assert!(other.act(施咒(奇洛, 荧光闪烁)).is_err());
}

#[test]
fn polyjuice_rules_and_unrestored_finish() {
    let mut state = State::default();
    assert!(state.act(饮复方汤剂(哈利, "高尔")).is_err());
    state.act(转身(哈利, 未现, 寄人篱下)).unwrap();
    assert!(state.act(饮复方汤剂(哈利, "哈利")).is_err());
    assert!(state.act(饮复方汤剂(哈利, "")).is_err());
    assert!(state.act(饮复方汤剂(哈利, "   ")).is_err());
    state.act(饮复方汤剂(哈利, "高尔")).unwrap();
    assert_eq!(state.face(哈利), Some("高尔"));
    assert!(state.act(饮复方汤剂(哈利, "克拉布")).is_err());
    assert_eq!(state.face(哈利), Some("高尔"));
    assert!(state.act(药效消退(罗恩)).is_err());
    state.act(药效消退(哈利)).unwrap();
    assert_eq!(state.face(哈利), None);
    assert!(state.act(药效消退(哈利)).is_err());

    state.act(转身(罗恩, 未现, 学生)).unwrap();
    state.act(转身(罗恩, 学生, 已逝)).unwrap();
    assert!(state.act(饮复方汤剂(罗恩, "克拉布")).is_err());

    let book = Journey::replay(MINI_VOLUMES).unwrap();
    let mut end = book.end.clone();
    end.act(饮复方汤剂(哈利, "高尔")).unwrap();
    let err = end.finish().unwrap_err();
    assert!(err.contains("易容"), "unexpected finish error: {err}");
    end.act(药效消退(哈利)).unwrap();
    assert!(end.finish().is_ok());
}

#[test]
fn house_cup_points_tie_award_and_rehearsal_conflict() {
    let mut state = State::default();
    assert!(state.act(颁学院杯(格兰芬多)).is_err());
    assert!(state.act(加分(格兰芬多, 0, "零分")).is_err());
    assert!(state.act(扣分(格兰芬多, 0, "零分")).is_err());
    assert!(state.act(加分(格兰芬多, 10, "")).is_err());
    assert!(state.act(扣分(格兰芬多, 10, " ")).is_err());
    state.act(扣分(格兰芬多, 50, "超额扣分")).unwrap();
    assert_eq!(state.house_cup().scores[格兰芬多 as usize], 0);

    state.act(学年(1, "魔法石")).unwrap();
    assert!(state.act(学年(1, "重复学年")).is_err());
    assert!(state.act(学年(3, "跳学年")).is_err());
    state.act(加分(斯莱特林, 472, "斯莱特林累计")).unwrap();
    state.act(加分(格兰芬多, 472, "格兰芬多累计")).unwrap();
    assert!(state.act(颁学院杯(格兰芬多)).is_err());
    assert!(state.act(颁学院杯(斯莱特林)).is_err());
    assert!(state.house_cup().champions.is_empty());
    assert_eq!(state.house_cup().scores, [472, 472, 0, 0]);

    state.act(加分(格兰芬多, 10, "纳威的勇气")).unwrap();
    assert_eq!(state.house_cup().scores[格兰芬多 as usize], 482);
    state.act(颁学院杯(格兰芬多)).unwrap();
    assert_eq!(state.house_cup().scores, [0, 0, 0, 0]);
    assert_eq!(state.house_cup().champions, vec![(1, 格兰芬多)]);

    let book = Journey::replay(MINI_VOLUMES).unwrap();
    let target = 加分(格兰芬多, 10, "纳威挺身拦阻朋友的勇气");
    let (num, scene, step) = locate(&book, target);
    let trial = book.rehearse(num, scene, step, None).unwrap();
    assert_eq!(trial.before.house_cup().scores[格兰芬多 as usize], 472);
    assert_eq!(trial.after.house_cup().scores[格兰芬多 as usize], 472);
    assert_eq!(trial.before, trial.after);
    match &trial.verdict {
        Verdict::Conflict(err) => {
            assert_eq!(err.chapter, num);
            assert!(
                err.reason.contains("学院杯"),
                "unexpected reason: {}",
                err.reason
            );
        }
        other => panic!("deleting +10 should conflict at award, got {other:?}"),
    }
}

#[test]
fn quidditch_rules_and_world_cup_snitch_still_loses() {
    let mut q = Quidditch::default();
    assert!(q.goal("格兰芬多", 10).is_err());
    assert!(q.catch_snitch("格兰芬多", "哈利").is_err());
    assert!(q.start("", "斯莱特林").is_err());
    assert!(q.start("格兰芬多", "格兰芬多").is_err());
    q.start("格兰芬多", "斯莱特林").unwrap();
    assert!(q.start("拉文克劳", "赫奇帕奇").is_err());
    assert!(q.goal("格兰芬多", 0).is_err());
    assert!(q.goal("格兰芬多", 15).is_err());
    assert!(q.goal("拉文克劳", 10).is_err());
    assert!(q.catch_snitch("拉文克劳", "秋张").is_err());
    assert!(q.catch_snitch("格兰芬多", "").is_err());
    q.goal("格兰芬多", 150).unwrap();
    q.catch_snitch("斯莱特林", "德拉科").unwrap();
    assert_eq!(q.results[0].winner, "平局");
    assert_eq!(q.results[0].home_score, 150);
    assert_eq!(q.results[0].away_score, 150);
    assert!(q.active.is_none());

    let mut state = State::default();
    act_all(
        &mut state,
        &[
            开赛("爱尔兰", "保加利亚"),
            进球("爱尔兰", 170),
            进球("保加利亚", 10),
            捕飞贼("保加利亚", "克鲁姆"),
        ],
    )
    .unwrap();
    let result = &state.quidditch().results[0];
    assert_eq!(result.home_score, 170);
    assert_eq!(result.away_score, 160);
    assert_eq!(result.snitch_team, "保加利亚");
    assert_eq!(result.seeker, "克鲁姆");
    assert_eq!(result.winner, "爱尔兰");
    assert!(state.quidditch().active.is_none());
}

#[test]
fn time_turner_loop_rules() {
    let mut state = State::default();
    assert!(state.act(拨动时间("赫敏", 3)).is_err());
    state.act(得物(时间转换器, "赫敏")).unwrap();
    assert!(state.act(拨动时间("赫敏", 0)).is_err());
    assert!(state.act(拨动时间("哈利", 3)).is_err());
    state.act(拨动时间("赫敏", 3)).unwrap();
    assert_eq!(state.time_loop(), TimeLoop::回溯中 { hours: 3 });
    assert!(state.act(拨动时间("赫敏", 1)).is_err());
    assert!(state.act(闭合时间环("")).is_err());
    assert_eq!(state.time_loop(), TimeLoop::回溯中 { hours: 3 });
    state.act(闭合时间环("回到三小时前")).unwrap();
    assert_eq!(state.time_loop(), TimeLoop::常态);
    assert!(state.act(闭合时间环("重复闭合")).is_err());
}

fn horcrux_ready_state(skip: Option<Horcrux>) -> State {
    let mut s = State::default();
    act_all(
        &mut s,
        &[
            转身(哈利, 未现, 寄人篱下),
            转身(哈利, 寄人篱下, 学生),
            转身(哈利, 学生, 流亡),
            转身(伏地魔, 未现, 残魂),
            转身(伏地魔, 残魂, 黑魔王),
            得物(蛇怪毒牙, "哈利"),
            得物(格兰芬多宝剑, "邓布利多"),
        ],
    )
    .unwrap();
    if skip != Some(日记) {
        s.act(毁魂(日记, "哈利", Bane::蛇怪毒牙)).unwrap();
    }
    if skip != Some(戒指) {
        s.act(毁魂(戒指, "邓布利多", Bane::格兰芬多宝剑)).unwrap();
    }
    s.act(易手(格兰芬多宝剑, "邓布利多", "罗恩")).unwrap();
    if skip != Some(挂坠盒) {
        s.act(毁魂(挂坠盒, "罗恩", Bane::格兰芬多宝剑)).unwrap();
    }
    s.act(易手(蛇怪毒牙, "哈利", "赫敏")).unwrap();
    if skip != Some(金杯) {
        s.act(毁魂(金杯, "赫敏", Bane::蛇怪毒牙)).unwrap();
    }
    if skip != Some(冠冕) {
        s.act(毁魂(冠冕, "克拉布", Bane::厉火)).unwrap();
    }
    s.act(易手(格兰芬多宝剑, "罗恩", "纳威")).unwrap();
    if skip != Some(纳吉尼) {
        s.act(毁魂(纳吉尼, "纳威", Bane::格兰芬多宝剑)).unwrap();
    }
    if skip != Some(哈利伤疤) {
        s.act(毁魂(哈利伤疤, "伏地魔", Bane::索命咒)).unwrap();
        s.act(转身(哈利, 流亡, 假死)).unwrap();
        assert!(!s.harry_survived_avada());
        assert!(s.act(施咒(哈利, 荧光闪烁)).is_err());
        assert!(s.act(习得(哈利, 荧光闪烁)).is_err());
        assert!(s.act(饮复方汤剂(哈利, "高尔")).is_err());
        s.act(转身(哈利, 假死, 流亡)).unwrap();
        assert!(s.harry_survived_avada());
    }
    s
}

#[test]
fn harry_deathlike_state_blocks_magic_and_finale_until_return() {
    let mut s = horcrux_ready_state(Some(哈利伤疤));
    s.act(习得(哈利, 荧光闪烁)).unwrap();
    act_all(
        &mut s,
        &[得物(老魔杖, "伏地魔"), 魔杖认主("哈利")],
    )
    .unwrap();
    s.act(毁魂(哈利伤疤, "伏地魔", Bane::索命咒)).unwrap();
    s.act(转身(哈利, 流亡, 假死)).unwrap();
    assert!(!s.harry_survived_avada());
    assert!(
        s.act(施咒(哈利, 荧光闪烁))
            .unwrap_err()
            .contains("不能学习或施放")
    );
    assert!(s.act(习得(哈利, 盔甲护身)).is_err());
    assert!(s.act(饮复方汤剂(哈利, "高尔")).is_err());
    let duel_err = s.act(终局对决).unwrap_err();
    assert!(duel_err.contains("假死"), "unexpected duel error: {duel_err}");
    assert!(!s.final_duel_won());

    s.act(转身(哈利, 假死, 流亡)).unwrap();
    assert!(s.harry_survived_avada());
    s.act(施咒(哈利, 荧光闪烁)).unwrap();
    s.act(终局对决).unwrap();
    assert!(s.final_duel_won());
}

#[test]
fn elder_wand_physical_holding_vs_allegiance() {
    let mut s = State::default();
    s.act(魔杖认主("邓布利多")).unwrap();
    assert_eq!(s.elder_master(), Some("邓布利多"));
    assert_eq!(s.owner(老魔杖), None);
    assert!(s.act(魔杖认主("哈利")).is_err());
    s.act(魔杖易主("邓布利多", "德拉科")).unwrap();
    assert_eq!(s.elder_master(), Some("德拉科"));
    assert!(s.act(魔杖易主("邓布利多", "哈利")).is_err());
    assert!(s.act(魔杖易主("德拉科", "德拉科")).is_err());
    assert!(s.act(魔杖易主("德拉科", "")).is_err());

    let mut physical_not_voldy = horcrux_ready_state(None);
    act_all(
        &mut physical_not_voldy,
        &[
            得物(老魔杖, "伏地魔"),
            魔杖认主("哈利"),
            易手(老魔杖, "伏地魔", "哈利"),
        ],
    )
    .unwrap();
    assert_eq!(physical_not_voldy.elder_master(), Some("哈利"));
    let err = physical_not_voldy.act(终局对决).unwrap_err();
    assert!(err.contains("老魔杖"), "unexpected reason: {err}");
    physical_not_voldy
        .act(易手(老魔杖, "哈利", "伏地魔"))
        .unwrap();
    physical_not_voldy.act(终局对决).unwrap();
    assert!(physical_not_voldy.final_duel_won());

    let mut master_not_harry = horcrux_ready_state(None);
    act_all(
        &mut master_not_harry,
        &[
            得物(老魔杖, "德拉科"),
            魔杖认主("德拉科"),
            易手(老魔杖, "德拉科", "伏地魔"),
        ],
    )
    .unwrap();
    assert_eq!(master_not_harry.owner(老魔杖), Some("伏地魔"));
    assert!(master_not_harry.act(终局对决).is_err());
    master_not_harry.act(魔杖易主("德拉科", "哈利")).unwrap();
    master_not_harry.act(终局对决).unwrap();
}

#[test]
fn horcrux_banes_scar_rule_and_missing_one_blocks_finale() {
    let mut s = State::default();
    assert!(s.act(毁魂(日记, "哈利", Bane::蛇怪毒牙)).is_err());
    s.act(得物(蛇怪毒牙, "罗恩")).unwrap();
    assert!(s.act(毁魂(日记, "哈利", Bane::蛇怪毒牙)).is_err());
    s.act(易手(蛇怪毒牙, "罗恩", "哈利")).unwrap();
    s.act(毁魂(日记, "哈利", Bane::蛇怪毒牙)).unwrap();
    assert!(s.act(毁魂(日记, "哈利", Bane::蛇怪毒牙)).is_err());
    assert!(s.act(毁魂(金杯, "哈利", Bane::索命咒)).is_err());
    assert!(s.act(毁魂(冠冕, "", Bane::厉火)).is_err());

    assert!(s.act(毁魂(挂坠盒, "罗恩", Bane::格兰芬多宝剑)).is_err());
    s.act(得物(格兰芬多宝剑, "哈利")).unwrap();
    assert!(s.act(毁魂(挂坠盒, "罗恩", Bane::格兰芬多宝剑)).is_err());
    s.act(毁魂(挂坠盒, "哈利", Bane::格兰芬多宝剑)).unwrap();

    let mut scar = State::default();
    scar.act(得物(格兰芬多宝剑, "哈利")).unwrap();
    assert!(
        scar.act(毁魂(哈利伤疤, "哈利", Bane::格兰芬多宝剑))
            .is_err()
    );
    assert!(scar.act(毁魂(哈利伤疤, "伏地魔", Bane::厉火)).is_err());
    assert!(scar.act(毁魂(哈利伤疤, "伏地魔", Bane::蛇怪毒牙)).is_err());
    scar.act(毁魂(哈利伤疤, "伏地魔", Bane::索命咒)).unwrap();
    assert_eq!(
        scar.destroyed_horcruxes().get(&哈利伤疤),
        Some(&("伏地魔", harry_potter::Bane::索命咒))
    );

    let mut harry = State::default();
    act_all(
        &mut harry,
        &[
            转身(哈利, 未现, 寄人篱下),
            转身(哈利, 寄人篱下, 学生),
            转身(哈利, 学生, 流亡),
        ],
    )
    .unwrap();
    assert!(harry.act(转身(哈利, 流亡, 假死)).is_err());
    assert!(!harry.harry_survived_avada());

    for missing in [日记, 戒指, 挂坠盒, 金杯, 冠冕, 哈利伤疤, 纳吉尼] {
        let mut st = horcrux_ready_state(Some(missing));
        assert_eq!(st.destroyed_horcruxes().len(), 6);
        assert!(!st.all_horcruxes_destroyed());
        assert!(
            st.act(终局对决).is_err(),
            "missing {missing} must block duel"
        );
    }

    let mut ready = horcrux_ready_state(None);
    assert!(ready.all_horcruxes_destroyed());
    assert!(ready.act(转身(伏地魔, 黑魔王, 消亡)).is_err());
    ready.act(得物(老魔杖, "伏地魔")).unwrap();
    ready.act(魔杖认主("哈利")).unwrap();
    ready.act(终局对决).unwrap();
    ready.act(转身(伏地魔, 黑魔王, 消亡)).unwrap();
    assert_eq!(ready.status(伏地魔), 消亡);
}

#[test]
fn full_seven_year_journey_finish_and_indices() {
    let book = Journey::replay(MINI_VOLUMES).expect("seven-year mini book must replay");
    book.end.finish().expect("end state must pass finish");
    book.finish().expect("journey finish wrapper must pass");
    assert_eq!(book.records.len(), 8);
    assert_eq!(book.end.year(), 7);
    assert!(book.end.all_horcruxes_destroyed());
    assert!(book.end.final_duel_won());
    assert!(book.end.harry_survived_avada());
    assert_eq!(book.end.status(伏地魔), 消亡);
    assert_eq!(book.end.status(哈利), 傲罗);
    assert_eq!(book.end.elder_master(), Some("哈利"));
    assert_eq!(book.end.owner(老魔杖), Some("邓布利多坟墓"));
    assert_eq!(book.end.owner(时间转换器), Some("魔法部"));
    assert_eq!(book.end.owner(格兰芬多宝剑), Some("分院帽"));
    assert_eq!(CLOSING_OWNERS.len(), 12);
    for &(item, expected) in CLOSING_OWNERS {
        assert_eq!(
            book.end.owner(item),
            Some(expected),
            "owner mismatch for {item}"
        );
    }
    assert!(book.record(1).is_some());
    assert_eq!(book.record(7).unwrap().chapter.number, 7);
    assert!(book.record(9).is_none());
    assert!(book.record(0).is_none());
    assert_eq!(book.record_bc(6, 27).unwrap().chapter.number, 7);
    assert!(book.record_bc(6, 28).is_none());
    assert_eq!(book.after(7), book.after_bc(6, 27));
    assert!(book.after(99).is_none());
    assert_eq!(book.after(3).unwrap().face(哈利), None);
    let polyjuice_frame = &book.record(3).unwrap().frames[1].state;
    assert_eq!(polyjuice_frame.face(哈利), Some("高尔"));
    assert_eq!(
        book.record(4).unwrap().frames[0].state.time_loop(),
        TimeLoop::回溯中 { hours: 3 }
    );
    assert_eq!(book.after(4).unwrap().time_loop(), TimeLoop::常态);
    let wand_transfers: Vec<_> = book.transfers(老魔杖).collect();
    assert_eq!(wand_transfers.len(), 5);
    assert_eq!(wand_transfers[0].from, None);
    assert_eq!(wand_transfers[0].to, Some("邓布利多"));
    assert_eq!(wand_transfers[2].to, Some("伏地魔"));
    assert_eq!(wand_transfers[4].from, Some("哈利"));
    assert_eq!(wand_transfers[4].to, Some("邓布利多坟墓"));
    assert_eq!(wand_transfers[4].at.book, 7);
    assert_eq!(book.threads().len(), 2);
    for thread in book.threads() {
        assert!(thread.resolution.is_some());
        assert!(thread.start.book >= 1);
    }
    assert_eq!(book.horcruxes().len(), 7);
    assert_eq!(book.wand_masters().len(), 3);
    assert_eq!(book.wand_masters()[0].1, None);
    assert_eq!(book.wand_masters()[0].2, "邓布利多");
    assert_eq!(book.wand_masters()[2].1, Some("德拉科"));
    assert_eq!(book.wand_masters()[2].2, "哈利");
    let first = book.events().next().unwrap().0;
    assert_eq!(
        first,
        SceneRef {
            number: 1,
            book: 1,
            book_chapter: 1,
            scene: 1,
            place: "女贞路"
        }
    );
    let tower = SceneRef {
        number: 7,
        book: 6,
        book_chapter: 27,
        scene: 4,
        place: "天文塔",
    };
    assert_eq!(tower.to_string(), "第6部第27章第4幕 · 天文塔");
    assert_eq!(first.to_string(), "第1部第1章第1幕 · 女贞路");
    assert!(book.identities(哈利).count() >= 6);
    assert_eq!(book.spell_history(荧光闪烁).count(), 2);
    let (scenes, events, chars) = book.counts();
    assert_eq!(scenes, 19);
    assert!(events > 70);
    assert!(chars > 200);
}

#[test]
fn rehearsal_all_four_verdicts_and_wrappers() {
    let book = Journey::replay(MINI_VOLUMES).unwrap();
    let (n1, s1, p1) = locate(&book, 施咒(哈利, 荧光闪烁));
    let rejected = book
        .rehearse(n1, s1, p1, Some(施咒(哈利, 魂魄出窍)))
        .unwrap();
    assert!(matches!(rejected.verdict, Verdict::Rejected(_)));
    assert_eq!(rejected.before, rejected.after);
    assert_eq!(rejected.followed, 0);

    let (n2, s2, p2) = locate(&book, 起因("伏地魔残魂未灭"));
    let conflict_thread = book.rehearse(n2, s2, p2, None).unwrap();
    match &conflict_thread.verdict {
        Verdict::Conflict(err) => assert_eq!(err.chapter, 8),
        other => panic!("deleting opening must conflict at resolution, got {other:?}"),
    }

    let (n3, s3, p3) = locate(&book, 闭合时间环("救下巴克比克与小天狼星"));
    let unfinished_loop = book.rehearse(n3, s3, p3, None).unwrap();
    match &unfinished_loop.verdict {
        Verdict::Unfinished(why) => assert!(why.contains("时间环"), "unexpected why: {why}"),
        other => panic!("deleting loop closure must be Unfinished, got {other:?}"),
    }

    let (n4, s4, p4) = locate(
        &book,
        了结("哈利伤疤之谜", "伤疤中的最后魂片已被伏地魔亲手毁去"),
    );
    let unfinished_thread = book.rehearse(n4, s4, p4, None).unwrap();
    assert!(matches!(unfinished_thread.verdict, Verdict::Unfinished(ref w) if w.contains("伏笔")));

    let (n5, s5, p5) = locate(&book, 动用(分院帽, "霍格沃茨"));
    let consistent = book
        .rehearse(n5, s5, p5, Some(施咒(哈利, 荧光闪烁)))
        .unwrap();
    assert!(matches!(consistent.verdict, Verdict::Consistent));
    assert!(consistent.followed > 0);

    let via_bc = book.rehearse_bc(1, 2, 3, 1, None).unwrap();
    let (bn, bs, bp) = locate(&book, 加分(格兰芬多, 10, "纳威挺身拦阻朋友的勇气"));
    let direct = book.rehearse(bn, bs, bp, None).unwrap();
    assert_eq!(via_bc.at, direct.at);
    assert_eq!(via_bc.verdict, direct.verdict);
    assert_eq!(
        via_bc.original,
        加分(格兰芬多, 10, "纳威挺身拦阻朋友的勇气")
    );
    assert_eq!(consistent.at.book, 1);
    assert!(book.rehearse(0, 1, 1, None).is_none());
    assert!(book.rehearse(1, 0, 1, None).is_none());
    assert!(book.rehearse(1, 99, 1, None).is_none());
    assert!(book.rehearse(1, 1, 99, None).is_none());
    assert!(book.rehearse_bc(9, 9, 1, 1, None).is_none());
}

#[test]
fn finish_guards_and_replay_validation() {
    let book = Journey::replay(MINI_VOLUMES).unwrap();
    assert!(book.after(4).unwrap().finish().is_err());

    let mut end = book.end.clone();
    end.act(开赛("格兰芬多", "拉文克劳")).unwrap();
    assert!(end.finish().unwrap_err().contains("魁地奇"));
    end.act(捕飞贼("拉文克劳", "卢娜")).unwrap();
    assert!(end.finish().is_ok());

    end.act(起因("未结余波")).unwrap();
    assert!(end.finish().unwrap_err().contains("伏笔"));
    end.act(了结("未结余波", "已经收尾")).unwrap();
    assert!(end.finish().is_ok());

    end.act(易手(隐形衣, "哈利", "罗恩")).unwrap();
    assert!(end.finish().unwrap_err().contains("隐形衣"));
    end.act(易手(隐形衣, "罗恩", "哈利")).unwrap();
    assert!(end.finish().is_ok());

    end.act(魔杖易主("哈利", "罗恩")).unwrap();
    assert!(end.finish().unwrap_err().contains("老魔杖"));
    end.act(魔杖易主("罗恩", "哈利")).unwrap();
    assert!(end.finish().is_ok());

    static BAD_NUM: &[Chapter] = &[Chapter {
        number: 2,
        book: 1,
        book_chapter: 1,
        title: "错号章",
        subtitle: "回次不从1起",
        scenes: &[Scene {
            place: "某地",
            paragraphs: &["正文"],
            events: &[(起因("x"), "起因(\"x\")")],
        }],
    }];
    static BAD_NUM_VOL: &[&[Chapter]] = &[BAD_NUM];
    assert!(Journey::replay(BAD_NUM_VOL).is_err());

    static EMPTY_CH: &[Chapter] = &[Chapter {
        number: 1,
        book: 1,
        book_chapter: 1,
        title: "空章",
        subtitle: "没有幕",
        scenes: &[],
    }];
    static EMPTY_VOL: &[&[Chapter]] = &[EMPTY_CH];
    assert!(Journey::replay(EMPTY_VOL).is_err());

    static DUP_SPELL: &[Chapter] = &[harry_potter::回!(
        1,
        1,
        1,
        "重复学习章",
        "运行期亦拒绝",
        harry_potter::幕!(
            "教室",
            [
                转身(罗恩, 未现, 学生),
                习得(罗恩, 羽加迪姆勒维奥萨),
                习得(罗恩, 羽加迪姆勒维奥萨)
            ],
            "同一句咒语连学两遍。"
        )
    )];
    static DUP_SPELL_VOL: &[&[Chapter]] = &[DUP_SPELL];
    let err = Journey::replay(DUP_SPELL_VOL).unwrap_err();
    assert!(err.reason.contains("重复学习"));
    assert_eq!(err.chapter, 1);
    assert_eq!(err.scene, 1);
    assert_eq!(err.step, 3);
}

#[test]
fn trace_error_step_pinpoints_second_duplicate_and_rehearsal_conflict() {
    use harry_potter::render::text;

    static DUP_ITEM: &[Chapter] = &[harry_potter::回!(
        1,
        1,
        1,
        "重复得物章",
        "同幕第二条重复指令失败",
        harry_potter::幕!(
            "禁林",
            [得物(老魔杖, "哈利"), 得物(老魔杖, "哈利")],
            "老魔杖不能重复入册。"
        )
    )];
    static DUP_ITEM_VOL: &[&[Chapter]] = &[DUP_ITEM];
    let err = Journey::replay(DUP_ITEM_VOL).unwrap_err();
    assert_eq!(err.chapter, 1);
    assert_eq!(err.scene, 1);
    assert_eq!(err.step, 2);

    static REHEARSE_CH: &[Chapter] = &[harry_potter::回!(
        1,
        1,
        1,
        "试演定位章",
        "替换第一条引发同幕冲突",
        harry_potter::幕!(
            "禁林",
            [
                得物(老魔杖, "哈利"),
                易手(老魔杖, "哈利", "罗恩"),
                易手(老魔杖, "罗恩", "哈利")
            ],
            "老魔杖接连易手。"
        )
    )];
    static REHEARSE_VOL: &[&[Chapter]] = &[REHEARSE_CH];
    let book = Journey::replay(REHEARSE_VOL).unwrap();
    let trial = book
        .rehearse(1, 1, 1, Some(得物(老魔杖, "赫敏")))
        .unwrap();
    match &trial.verdict {
        Verdict::Conflict(err) => {
            assert_eq!(err.chapter, 1);
            assert_eq!(err.scene, 1);
            assert_eq!(err.step, 2);
            let mut buf = Vec::new();
            text::rehearsal(&mut buf, &book, 1, &trial).unwrap();
            let out = String::from_utf8(buf).unwrap();
            assert!(out.contains("第2条指令"), "unexpected text output: {out}");
        }
        other => panic!("expected Conflict, got {other:?}"),
    }
}

fn locate_in_bc(
    journey: &Journey,
    b: u8,
    bc: u8,
    pred: impl Fn(Event) -> bool,
) -> (u16, usize, usize) {
    let record = journey.record_bc(b, bc).expect("chapter must exist");
    for (si, frame) in record.frames.iter().enumerate() {
        if let Some(ei) = frame.scene.events.iter().position(|&(ev, _)| pred(ev)) {
            return (record.chapter.number, si + 1, ei + 1);
        }
    }
    panic!("event pattern not found in {b}.{bc}");
}

#[test]
fn full_real_book_replay_199_and_six_omissions() {
    let book = run().unwrap();
    assert_eq!(book.records.len(), 199);
    book.end.finish().expect("全书合卷终审必须通过");
    let (scenes, events, chars) = book.counts();
    assert_eq!(scenes, 1036);
    assert_eq!(events, 2550);
    assert_eq!(chars, 183_761);
    assert_eq!(book.horcruxes().len(), 7);
    assert_eq!(
        book.threads()
            .iter()
            .filter(|t| t.resolution.is_none())
            .count(),
        0
    );

    // 1. 删 1.17 纳威 +10 分 → 1.17 颁学院杯冲突
    let (n, s, e) = locate_in_bc(&book, 1, 17, |ev| matches!(ev, 加分(格兰芬多, 10, _)));
    let t1 = book.rehearse(n, s, e, None).unwrap();
    assert_eq!(t1.followed, 0);
    assert!(
        matches!(&t1.verdict, Verdict::Conflict(err) if err.book == 1 && err.book_chapter == 17 && err.code.contains("颁学院杯")),
        "unexpected 1.17 verdict: {:?}",
        t1.verdict
    );

    // 2. 删 2.17 毁日记 → 跨卷停在 7.36 终局对决冲突
    let (n, s, e) = locate_in_bc(&book, 2, 17, |ev| matches!(ev, 毁魂(日记, ..)));
    let t2 = book.rehearse(n, s, e, None).unwrap();
    assert!(t2.followed > 1_000);
    assert!(
        matches!(&t2.verdict, Verdict::Conflict(err) if err.book == 7 && err.book_chapter == 36 && err.code == "终局对决"),
        "unexpected 2.17 verdict: {:?}",
        t2.verdict
    );

    // 3. 删 3.21 拨动时间 → 3.21 闭合时间环冲突
    let (n, s, e) = locate_in_bc(&book, 3, 21, |ev| matches!(ev, 拨动时间(..)));
    let t3 = book.rehearse(n, s, e, None).unwrap();
    assert!(
        matches!(&t3.verdict, Verdict::Conflict(err) if err.book == 3 && err.book_chapter == 21 && err.code.contains("闭合时间环")),
        "unexpected 3.21 verdict: {:?}",
        t3.verdict
    );

    // 4. 删 4.35 小巴蒂药效消退 → 后文全过但合卷 Unfinished（易容未解除）
    let (n, s, e) = locate_in_bc(&book, 4, 35, |ev| matches!(ev, 药效消退(小巴蒂)));
    let t4 = book.rehearse(n, s, e, None).unwrap();
    assert!(
        matches!(&t4.verdict, Verdict::Unfinished(why) if why.contains("易容") || why.contains("复方汤剂")),
        "unexpected 4.35 verdict: {:?}",
        t4.verdict
    );

    // 5. 删 6.27 魔杖易主德拉科 → 跨卷停在 7.23 庄园魔杖易主冲突
    let (n, s, e) = locate_in_bc(&book, 6, 27, |ev| matches!(ev, 魔杖易主(_, "德拉科")));
    let t5 = book.rehearse(n, s, e, None).unwrap();
    assert!(t5.followed > 0);
    assert!(
        matches!(&t5.verdict, Verdict::Conflict(err) if err.book == 7 && err.book_chapter == 23 && err.code.contains("魔杖易主")),
        "unexpected 6.27 verdict: {:?}",
        t5.verdict
    );

    // 6. 删 7.23 魔杖易主哈利 → 7.36 终局对决冲突
    let (n, s, e) = locate_in_bc(&book, 7, 23, |ev| matches!(ev, 魔杖易主("德拉科", "哈利")));
    let t6 = book.rehearse(n, s, e, None).unwrap();
    assert!(t6.followed > 0);
    assert!(
        matches!(&t6.verdict, Verdict::Conflict(err) if err.book == 7 && err.book_chapter == 36 && err.code == "终局对决"),
        "unexpected 7.23 verdict: {:?}",
        t6.verdict
    );
}

#[test]
fn removing_harry_return_from_death_conflicts_in_7_36() {
    let book = run().unwrap();
    let (n, s, e) = locate_in_bc(&book, 7, 35, |ev| matches!(ev, 转身(哈利, 假死, 流亡)));
    let trial = book.rehearse(n, s, e, None).unwrap();
    match &trial.verdict {
        Verdict::Conflict(err) => {
            assert_eq!(err.book, 7);
            assert_eq!(err.book_chapter, 36);
            assert!(err.step > 0, "conflict step must be 1-based: {err:?}");
            let frame = &book.record_bc(7, 36).unwrap().frames[err.scene - 1];
            assert_eq!(frame.scene.events[err.step - 1].1, err.code);
        }
        other => panic!("deleting 7.35 return must conflict in 7.36, got {other:?}"),
    }
}

#[test]
fn full_real_book_html_and_epub_exports() {
    use harry_potter::render::{epub, reader, text};

    let book = run().unwrap();
    let mut html_bytes = Vec::new();
    reader::write(&mut html_bytes, &book).unwrap();
    let html = String::from_utf8(html_bytes).unwrap();
    assert_eq!(html.matches("<article ").count(), 199);
    assert_eq!(html.matches("class=\"try\"").count(), 2550);
    assert_eq!(html.matches("class=\"preset\"").count(), 8);
    assert!(html.contains("data-result=\"conflict\""));
    assert!(html.contains(">试演</button>"));
    assert!(html.contains("<summary>幕末状态与未了伏笔</summary>"));
    assert!(html.contains("id=\"c1\""));
    assert!(html.contains("id=\"c199\""));
    assert!(html.contains("id=\"c159\""));
    assert!(html.contains("id=\"c159-s3\""));
    assert!(html.contains("data-where=\"c185-s5\""));
    assert!(html.contains(".js:not(.compare):not(.only-code) .trace"));
    for id in [
        "c17-s5-e4",
        "c34-s5-e4",
        "c56-s1-e3",
        "c65-s4-e1",
        "c92-s4-e1",
        "c159-s2-e3",
        "c185-s5-e5",
        "c198-s3-e2",
    ] {
        assert!(
            html.contains(&format!("id=\"{id}\"")),
            "missing lab anchor {id}"
        );
    }
    for caption in [
        "改加 5 分",
        "改加给斯莱特林",
        "改用别人持毒牙",
        "改为爱尔兰抓飞贼",
        "改易主斯内普",
    ] {
        assert!(html.contains(caption), "missing variant caption {caption}");
    }
    // 无 JS 也保留全部正文与故事簿；脚本不得含未闭合的 script 结束标签。
    assert_eq!(html.matches("</script>").count(), 1);

    let mut epub_a = Vec::new();
    epub::write(&mut epub_a, &book).unwrap();
    let mut epub_b = Vec::new();
    epub::write(&mut epub_b, &book).unwrap();
    assert_eq!(epub_a, epub_b, "EPUB 固定时间戳下重复导出应字节一致");
    assert_eq!(&epub_a[0..4], b"PK\x03\x04");

    let mut pos = 0usize;
    let mut names = Vec::new();
    while pos + 30 <= epub_a.len() && &epub_a[pos..pos + 4] == b"PK\x03\x04" {
        let method = u16::from_le_bytes(epub_a[pos + 8..pos + 10].try_into().unwrap());
        assert_eq!(method, 0, "EPUB 使用 ZIP Store 不压缩");
        let size = u32::from_le_bytes(epub_a[pos + 18..pos + 22].try_into().unwrap()) as usize;
        let name_len = u16::from_le_bytes(epub_a[pos + 26..pos + 28].try_into().unwrap()) as usize;
        let extra_len = u16::from_le_bytes(epub_a[pos + 28..pos + 30].try_into().unwrap()) as usize;
        assert_eq!(extra_len, 0);
        let name = std::str::from_utf8(&epub_a[pos + 30..pos + 30 + name_len])
            .unwrap()
            .to_owned();
        let body_start = pos + 30 + name_len;
        if pos == 0 {
            assert_eq!(name, "mimetype");
            assert_eq!(
                &epub_a[body_start..body_start + size],
                b"application/epub+zip"
            );
        }
        names.push(name);
        pos = body_start + size;
    }
    assert_eq!(&epub_a[pos..pos + 4], b"PK\x01\x02", "中央目录紧接文件数据");
    assert!(names.iter().any(|n| n == "META-INF/container.xml"));
    assert!(names.iter().any(|n| n == "OEBPS/content.opf"));
    assert!(names.iter().any(|n| n == "OEBPS/nav.xhtml"));
    assert!(names.iter().any(|n| n == "OEBPS/toc.ncx"));
    assert!(names.iter().any(|n| n == "OEBPS/cover.xhtml"));
    assert!(names.iter().any(|n| n == "OEBPS/cover.svg"));
    assert!(names.iter().any(|n| n == "OEBPS/index.xhtml"));
    let chapter_xhtml = names
        .iter()
        .filter(|n| {
            n.strip_prefix("OEBPS/c")
                .and_then(|s| s.strip_suffix(".xhtml"))
                .is_some_and(|s| s.parse::<u16>().is_ok())
        })
        .count();
    assert_eq!(chapter_xhtml, 199);

    // 纯文本渲染各子命令在全书上均可生成有效内容。
    let mut buf = Vec::new();
    text::toc(&mut buf, &book).unwrap();
    assert!(String::from_utf8_lossy(&buf).matches("总第").count() >= 199);

    buf.clear();
    text::state(&mut buf, &book.end).unwrap();
    let state_text = String::from_utf8(buf.clone()).unwrap();
    assert!(state_text.contains("〔魂器台账（已毁 7/7）〕"));
    assert!(state_text.contains("〔老魔杖〕"));

    assert!(text::find(&mut Vec::new(), &book, "格兰芬多").unwrap() > 0);
    text::person(&mut Vec::new(), &book, 哈利).unwrap();
    text::spell(&mut Vec::new(), &book, 呼神护卫).unwrap();
    text::artifact(&mut Vec::new(), &book, 老魔杖).unwrap();
    text::horcrux(&mut Vec::new(), &book).unwrap();
    text::houses(&mut Vec::new(), &book).unwrap();
    text::threads(&mut Vec::new(), &book, "魂器").unwrap();
    let (n, s, e) = locate_in_bc(&book, 1, 17, |ev| matches!(ev, 加分(格兰芬多, 10, _)));
    let trial = book.rehearse(n, s, e, None).unwrap();
    buf.clear();
    text::rehearsal(&mut buf, &book, e, &trial).unwrap();
    let rehearsed = String::from_utf8(buf).unwrap();
    assert!(rehearsed.contains("Conflict（后续冲突）"));
    assert!(rehearsed.contains("部.章.幕.指令 = 1.17."));
}

mod code_page {
    use harry_potter::render::code;

    #[derive(Debug, Clone, PartialEq)]
    enum Val {
        Null,
        Bool(bool),
        Num(i64),
        Str(String),
        Arr(Vec<Val>),
        Obj(Vec<(String, Val)>),
    }

    impl Val {
        fn field(&self, name: &str) -> &Val {
            match self {
                Val::Obj(fields) => fields
                    .iter()
                    .find(|(k, _)| k == name)
                    .map(|(_, v)| v)
                    .unwrap_or_else(|| panic!("JSON 缺少字段 {name}")),
                _ => panic!("非对象，读取字段 {name} 失败"),
            }
        }

        fn has_field(&self, name: &str) -> bool {
            match self {
                Val::Obj(fields) => fields.iter().any(|(k, _)| k == name),
                _ => false,
            }
        }

        fn obj_len(&self) -> usize {
            match self {
                Val::Obj(fields) => fields.len(),
                _ => panic!("期望对象"),
            }
        }

        fn arr(&self) -> &[Val] {
            match self {
                Val::Arr(items) => items,
                _ => panic!("期望数组"),
            }
        }

        fn text(&self) -> &str {
            match self {
                Val::Str(s) => s,
                _ => panic!("期望字符串"),
            }
        }

        fn int(&self) -> i64 {
            match self {
                Val::Num(n) => *n,
                _ => panic!("期望整数"),
            }
        }
    }

    struct Parser<'a> {
        src: &'a str,
        i: usize,
    }

    impl<'a> Parser<'a> {
        fn new(src: &'a str) -> Self {
            Self { src, i: 0 }
        }

        fn bytes(&self) -> &'a [u8] {
            self.src.as_bytes()
        }

        fn ws(&mut self) {
            let b = self.bytes();
            while self.i < b.len() && matches!(b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
                self.i += 1;
            }
        }

        fn parse(mut self) -> Val {
            let v = self.value();
            self.ws();
            assert_eq!(self.i, self.bytes().len(), "JSON 尾部有未消费内容");
            v
        }

        fn value(&mut self) -> Val {
            self.ws();
            match self.bytes().get(self.i).copied() {
                Some(b'{') => self.object(),
                Some(b'[') => self.array(),
                Some(b'"') => Val::Str(self.string()),
                Some(b't') => {
                    assert!(self.src[self.i..].starts_with("true"));
                    self.i += 4;
                    Val::Bool(true)
                }
                Some(b'f') => {
                    assert!(self.src[self.i..].starts_with("false"));
                    self.i += 5;
                    Val::Bool(false)
                }
                Some(b'n') => {
                    assert!(self.src[self.i..].starts_with("null"));
                    self.i += 4;
                    Val::Null
                }
                Some(b'-' | b'0'..=b'9') => self.number(),
                other => panic!("第 {} 字节意外符号 {:?}", self.i, other),
            }
        }

        fn object(&mut self) -> Val {
            self.i += 1;
            let mut fields = Vec::new();
            self.ws();
            if self.bytes().get(self.i) == Some(&b'}') {
                self.i += 1;
                return Val::Obj(fields);
            }
            loop {
                self.ws();
                assert_eq!(self.bytes().get(self.i), Some(&b'"'), "对象键必须是字符串");
                let key = self.string();
                self.ws();
                assert_eq!(self.bytes().get(self.i), Some(&b':'));
                self.i += 1;
                let val = self.value();
                fields.push((key, val));
                self.ws();
                match self.bytes().get(self.i) {
                    Some(b',') => self.i += 1,
                    Some(b'}') => {
                        self.i += 1;
                        break;
                    }
                    other => panic!("对象在第 {} 字节遇到 {:?}", self.i, other),
                }
            }
            Val::Obj(fields)
        }

        fn array(&mut self) -> Val {
            self.i += 1;
            let mut items = Vec::new();
            self.ws();
            if self.bytes().get(self.i) == Some(&b']') {
                self.i += 1;
                return Val::Arr(items);
            }
            loop {
                items.push(self.value());
                self.ws();
                match self.bytes().get(self.i) {
                    Some(b',') => self.i += 1,
                    Some(b']') => {
                        self.i += 1;
                        break;
                    }
                    other => panic!("数组在第 {} 字节遇到 {:?}", self.i, other),
                }
            }
            Val::Arr(items)
        }

        fn hex4(&mut self) -> u32 {
            let end = self.i + 4;
            let n = u32::from_str_radix(&self.src[self.i..end], 16).expect("四位十六进制");
            self.i = end;
            n
        }

        fn string(&mut self) -> String {
            assert_eq!(self.bytes().get(self.i), Some(&b'"'));
            self.i += 1;
            let mut out = String::new();
            loop {
                let start = self.i;
                let b = self.bytes();
                while self.i < b.len() && !matches!(b[self.i], b'"' | b'\\') {
                    self.i += 1;
                }
                assert!(self.i < b.len(), "字符串未闭合");
                out.push_str(&self.src[start..self.i]);
                if b[self.i] == b'"' {
                    self.i += 1;
                    return out;
                }
                self.i += 1;
                match b[self.i] {
                    b'"' => { out.push('"'); self.i += 1; }
                    b'\\' => { out.push('\\'); self.i += 1; }
                    b'/' => { out.push('/'); self.i += 1; }
                    b'b' => { out.push('\u{8}'); self.i += 1; }
                    b'f' => { out.push('\u{c}'); self.i += 1; }
                    b'n' => { out.push('\n'); self.i += 1; }
                    b'r' => { out.push('\r'); self.i += 1; }
                    b't' => { out.push('\t'); self.i += 1; }
                    b'u' => {
                        self.i += 1;
                        let hi = self.hex4();
                        let code = if (0xD800..0xDC00).contains(&hi)
                            && self.bytes().get(self.i..self.i + 2) == Some(b"\\u")
                        {
                            self.i += 2;
                            let lo = self.hex4();
                            0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                        } else {
                            hi
                        };
                        out.push(char::from_u32(code).expect("合法 Unicode 标量"));
                    }
                    other => panic!("未知转义 {other}"),
                }
            }
        }

        fn number(&mut self) -> Val {
            let start = self.i;
            if self.bytes()[self.i] == b'-' {
                self.i += 1;
            }
            while matches!(self.bytes().get(self.i), Some(b'0'..=b'9')) {
                self.i += 1;
            }
            Val::Num(self.src[start..self.i].parse().expect("整数解析"))
        }
    }

    #[test]
    fn code_page_exports_real_sources_and_valid_full_json() {
        let book = harry_potter::run().unwrap();
        let mut buf = Vec::new();
        code::write(&mut buf, &book).unwrap();
        let html = String::from_utf8(buf).unwrap();

        let mut expected_paths: Vec<String> = [
            "src/rules.rs",
            "src/abilities.rs",
            "src/journey.rs",
            "src/rehearsal.rs",
            "src/index.rs",
            "src/book/mod.rs",
            "src/book/ending.rs",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        for (b, count) in [3usize, 3, 3, 5, 5, 4, 5].into_iter().enumerate() {
            for part in 1..=count {
                expected_paths.push(format!("src/book/b{}_{}.rs", b + 1, part));
            }
        }
        assert_eq!(expected_paths.len(), 35);
        for p in &expected_paths {
            assert!(html.contains(p.as_str()), "HTML 未包含 {p}");
        }
        assert!(html.contains("pub struct State"));
        assert!(html.contains("pub const fn assert_spells"));
        assert_eq!(
            html.matches("</script>").count(),
            2,
            "内嵌 JSON 或 JS 中出现未转义的 </script>"
        );

        let open_tag = "<script id=\"hp-code-data\" type=\"application/json\">";
        let json_start = html.find(open_tag).expect("含内嵌 JSON 脚本块") + open_tag.len();
        let json_end = html[json_start..]
            .find("</script>")
            .map(|off| json_start + off)
            .expect("内嵌 JSON 有闭合标签");
        let json_text = &html[json_start..json_end];
        assert!(!json_text.contains('<'), "JSON 内不得出现未转义的 <");

        let root = Parser::new(json_text).parse();
        let files = root.field("files").arr();
        assert_eq!(files.len(), 35);
        for p in &expected_paths {
            let f = files
                .iter()
                .find(|f| f.field("path").text() == p)
                .unwrap_or_else(|| panic!("JSON files 缺 {p}"));
            assert!(!f.field("text").text().is_empty());
        }

        let snips = root.field("snips");
        for key in [
            "State", "Event", "permits", "assert_spells", "HouseCup", "Quidditch", "TimeLoop",
            "Horcrux", "act", "finish", "rehearse", "幕", "回", "CLOSING_OWNERS",
        ] {
            assert!(snips.has_field(key), "snips 缺 {key}");
            let s = snips.field(key);
            assert!(s.field("line").int() >= 1);
            assert!(!s.field("code").text().is_empty());
        }
        assert!(snips.field("State").field("code").text().contains("pub struct State"));
        assert!(
            snips
                .field("assert_spells")
                .field("code")
                .text()
                .contains("pub const fn assert_spells")
        );

        let chapters = root.field("chapters").arr();
        assert_eq!(chapters.len(), 199);
        let mut total_events = 0usize;
        let mut total_trials = 0usize;
        let mut consistent_or_conflict = [0usize; 4];
        for (idx, ch) in chapters.iter().enumerate() {
            assert_eq!(ch.field("number").int(), (idx + 1) as i64);
            assert_eq!(ch.field("people").obj_len(), 32);
            let file_path = ch.field("file").text();
            let f = files
                .iter()
                .find(|f| f.field("path").text() == file_path)
                .expect("章节文件在 35 文件中");
            let file_lines: Vec<&str> = f.field("text").text().lines().collect();
            assert!(ch.field("line").int() >= 1);
            assert!((ch.field("line").int() as usize) <= file_lines.len());

            let events = ch.field("events").arr();
            total_events += events.len();
            for ev in events {
                let op = ev.field("op").text();
                let line = ev.field("line").int() as usize;
                assert!(line >= 1 && line <= file_lines.len());
                assert!(
                    file_lines[line - 1].contains(op),
                    "{file_path}:{line} 不含操作符 {op}：{}",
                    file_lines[line - 1]
                );
                assert!(!ev.field("code").text().is_empty());
                let trial = ev.field("trial");
                for k in ["result", "followed", "stop", "where_file", "where_line", "code", "why"] {
                    assert!(trial.has_field(k), "试演缺字段 {k}");
                }
                let result = trial.field("result").text();
                let slot = match result {
                    "conflict" => 0,
                    "unfinished" => 1,
                    "consistent" => 2,
                    "rejected" => 3,
                    other => panic!("未知试演结果 {other}"),
                };
                consistent_or_conflict[slot] += 1;
                assert!(trial.field("where_line").int() >= 1);
                total_trials += 1;
            }
        }
        assert_eq!(total_events, 2550);
        assert_eq!(total_trials, 2550);
        assert_eq!(consistent_or_conflict.iter().sum::<usize>(), 2550);

        let ops = root.field("ops").arr();
        assert_eq!(ops.len(), 23);
        let call_sum: i64 = ops.iter().map(|o| o.field("count").int()).sum();
        assert_eq!(call_sum, 2550);
        let journey_lines: Vec<&str> = files
            .iter()
            .find(|f| f.field("path").text() == "src/journey.rs")
            .unwrap()
            .field("text")
            .text()
            .lines()
            .collect();
        for op in ops {
            let act_line = op.field("act_line").int() as usize;
            assert!(journey_lines[act_line - 1].contains("=>"));
            let sample = op.field("calls").arr();
            assert!(!sample.is_empty() && sample.len() <= op.field("count").int() as usize);
            for c in sample {
                assert!(c.field("ch").int() >= 1);
                assert!(c.field("line").int() >= 1);
                assert!(c.has_field("bc") && c.has_field("file") && c.has_field("code"));
            }
        }
        assert_eq!(root.field("mechanisms").arr().len(), 8);
        assert!(matches!(root.field("initial").field("year"), Val::Num(0)));
        assert!(matches!(root.field("initial").field("elder_master"), Val::Null));
    }
}

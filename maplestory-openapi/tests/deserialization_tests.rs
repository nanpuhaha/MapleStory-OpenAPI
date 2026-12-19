//! Integration and serialization tests for MapleStory OpenAPI models.

use maplestory_openapi::models::{
    battle_practice::{
        BattlePracticeCashItemObject, BattlePracticeHexaMatrixStatObject, BattlePracticePetObject,
        BattlePracticeResult, BattlePracticeSkillObject, ReplayId, SkillTimeline,
    },
    character::{
        CashItemEquipmentDetail, CharacterBasic, CharacterCashItemEquipment,
        CharacterHexaMatrixStat, CharacterItemEquipment, CharacterOcid, CharacterPetEquipment,
        CharacterStat, CharacterSymbolEquipment,
    },
    common::SkillGrade,
    history::{CubeHistory, PotentialHistory, SoulPotentialHistory, StarforceHistory},
    notice::{CashshopNoticeList, EventNoticeList, NoticeDetail, NoticeList},
    ranking::{
        AchievementRanking, DojangRanking, GuildRanking, OverallRanking, TheSeedRanking,
        UnionRanking,
    },
    scheduler::CharacterStateResponse,
    union::{UserUnionArtifact, UserUnionChampion},
    user::{Achievement, CharacterList, User},
};

#[test]
fn test_character_ocid_deserialization() {
    let json_data = r#"{"ocid":"test-ocid-12345"}"#;
    let ocid: CharacterOcid = serde_json::from_str(json_data).expect("failed to deserialize ocid");
    assert_eq!(ocid.ocid.as_deref(), Some("test-ocid-12345"));
}

#[test]
fn test_character_basic_deserialization() {
    let json_data = r#"{
        "date": "2024-01-15T00:00+09:00",
        "character_name": "아델",
        "world_name": "스카니아",
        "character_gender": "여",
        "character_class": "아델",
        "character_class_level": "6",
        "character_level": 260,
        "character_exp": 123456789,
        "character_exp_rate": "15.234",
        "character_guild_name": "영웅",
        "character_image": "https://example.com/avatar.png",
        "character_date_create": "2020-01-16T10:00+09:00",
        "access_flag": "true",
        "liberation_quest_clear_flag": "true"
    }"#;

    let basic: CharacterBasic =
        serde_json::from_str(json_data).expect("failed to deserialize basic");
    assert_eq!(basic.character_name.as_deref(), Some("아델"));
    assert_eq!(basic.character_level, Some(260));
    assert_eq!(basic.world_name.as_deref(), Some("스카니아"));
    assert_eq!(basic.character_guild_name.as_deref(), Some("영웅"));
}

#[test]
fn test_character_stat_deserialization() {
    let json_data = r#"{
        "date": "2024-01-15T00:00+09:00",
        "character_class": "히어로",
        "final_stat": [
            {"stat_name": "최소 스탯공격력", "stat_value": "50000000"},
            {"stat_name": "최대 스탯공격력", "stat_value": "60000000"},
            {"stat_name": "보스 몬스터 데미지", "stat_value": "350"}
        ],
        "remain_ap": 0
    }"#;

    let stat: CharacterStat = serde_json::from_str(json_data).expect("failed to deserialize stat");
    assert_eq!(stat.character_class.as_deref(), Some("히어로"));
    let stats = stat.final_stat.expect("stats missing");
    assert_eq!(stats.len(), 3);
    assert_eq!(stats[0].stat_name.as_deref(), Some("최소 스탯공격력"));
    assert_eq!(stats[0].stat_value.as_deref(), Some("50000000"));
}

#[test]
fn test_character_item_equipment_deserialization() {
    let json_data = r#"{
        "date": "2024-01-15T00:00+09:00",
        "character_gender": "남",
        "character_class": "나이트로드",
        "preset_no": 1,
        "item_equipment": [
            {
                "item_equipment_part": "모자",
                "item_equipment_slot": "모자",
                "item_name": "하이네스 던위치햇",
                "item_icon": "https://example.com/hat.png",
                "starforce": "22",
                "potential_option_grade": "레전드리",
                "item_total_option": {
                    "str": "150",
                    "luk": "200"
                }
            }
        ]
    }"#;

    let equip: CharacterItemEquipment =
        serde_json::from_str(json_data).expect("failed to deserialize equip");
    assert_eq!(equip.preset_no, Some(1));
    let items = equip.item_equipment.expect("missing items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].item_name.as_deref(), Some("하이네스 던위치햇"));
    assert_eq!(items[0].starforce.as_deref(), Some("22"));
    let total_opt = items[0].item_total_option.as_ref().unwrap();
    assert_eq!(total_opt.luk.as_deref(), Some("200"));
}

#[test]
fn test_character_list_deserialization() {
    let json_data = r#"{
        "account_list": [
            {
                "account_id": "acc-1",
                "character_list": [
                    {
                        "ocid": "ocid-char-1",
                        "character_name": "캐릭터1",
                        "world_name": "루나",
                        "character_class": "비숍",
                        "character_level": 280
                    }
                ]
            }
        ]
    }"#;

    let list: CharacterList =
        serde_json::from_str(json_data).expect("failed to deserialize character list");
    let accounts = list.account_list.unwrap();
    assert_eq!(accounts.len(), 1);
    let chars = accounts[0].character_list.as_ref().unwrap();
    assert_eq!(chars[0].ocid.as_deref(), Some("ocid-char-1"));
    assert_eq!(chars[0].character_name.as_deref(), Some("캐릭터1"));
    assert_eq!(chars[0].character_level, Some(280));
}

#[test]
fn test_user_achievement_deserialization() {
    let json_data = r#"{
        "account_list": [
            {
                "account_id": "acc-1",
                "achievement_achieve": [
                    {
                        "achievement_name": "[메이플] 첫 걸음",
                        "achievement_description": "레벨 10 달성"
                    },
                    {
                        "achievement_name": "[보스] 자쿰 격파",
                        "achievement_description": "자쿰 처치"
                    }
                ]
            }
        ]
    }"#;

    let ach: Achievement =
        serde_json::from_str(json_data).expect("failed to deserialize user achievement");
    let accounts = ach.account_list.as_ref().expect("missing account_list");
    assert_eq!(accounts.len(), 1);
    let items = accounts[0]
        .achievement_achieve
        .as_ref()
        .expect("missing achievement_achieve");
    assert_eq!(
        items[0].achievement_name.as_deref(),
        Some("[메이플] 첫 걸음")
    );
    assert_eq!(ach.total_achieved_count(), 2);
}

#[test]
fn test_skill_grade_display() {
    assert_eq!(SkillGrade::Zero.to_string(), "0");
    assert_eq!(SkillGrade::First.to_string(), "1");
    assert_eq!(SkillGrade::FirstHalf.to_string(), "1.5");
    assert_eq!(SkillGrade::Second.to_string(), "2");
    assert_eq!(SkillGrade::SecondHalf.to_string(), "2.5");
    assert_eq!(SkillGrade::Third.to_string(), "3");
    assert_eq!(SkillGrade::Fourth.to_string(), "4");
    assert_eq!(SkillGrade::HyperPassive.to_string(), "hyperpassive");
    assert_eq!(SkillGrade::HyperActive.to_string(), "hyperactive");
    assert_eq!(SkillGrade::Fifth.to_string(), "5");
    assert_eq!(SkillGrade::Sixth.to_string(), "6");
}

#[test]
fn test_union_champion_deserialization() {
    let json_data = r#"{
        "date": "2024-01-15T00:00+09:00",
        "union_champion": [
            {
                "champion_name": "챔피언1",
                "champion_slot": 1,
                "champion_grade": "SSS",
                "champion_class": "히어로",
                "champion_badge_info": [
                    {"stat": "공격력 10 증가"}
                ]
            }
        ],
        "champion_badge_total_info": [
            {"stat": "공격력 10 증가"}
        ]
    }"#;

    let champion: UserUnionChampion =
        serde_json::from_str(json_data).expect("failed to deserialize union champion");
    assert_eq!(champion.date.as_deref(), Some("2024-01-15T00:00+09:00"));
    let champs = champion.union_champion.unwrap();
    assert_eq!(champs.len(), 1);
    assert_eq!(champs[0].champion_name.as_deref(), Some("챔피언1"));
    assert_eq!(champs[0].champion_slot, Some(1));
}

#[test]
fn test_user_ouid_deserialization() {
    let json_data = r#"{"ouid": "ouid-test-abcde-12345"}"#;
    let user: User = serde_json::from_str(json_data).expect("failed to deserialize ouid");
    assert_eq!(user.ouid.as_deref(), Some("ouid-test-abcde-12345"));
}

#[test]
fn test_starforce_history_deserialization() {
    let json_data = r#"{
        "count": 1,
        "next_cursor": "cursor123",
        "starforce_history": [
            {
                "id": "sf-1",
                "item_upgrade_result": "성공",
                "before_starforce_count": 21,
                "after_starforce_count": 22,
                "starcatch_result": "성공",
                "target_item": "아케인셰이드 투구",
                "date_create": "2024-01-15T12:00:00.000+09:00"
            }
        ]
    }"#;

    let history: StarforceHistory =
        serde_json::from_str(json_data).expect("failed to deserialize starforce history");
    assert_eq!(history.count, Some(1));
    assert_eq!(history.next_cursor.as_deref(), Some("cursor123"));
    let entries = history.starforce_history.unwrap();
    assert_eq!(entries[0].item_upgrade_result.as_deref(), Some("성공"));
    assert_eq!(entries[0].after_starforce_count, Some(22));
}

#[test]
fn test_potential_history_deserialization() {
    let json_data = r#"{
        "count": 1,
        "next_cursor": null,
        "potential_history": [
            {
                "id": "pot-1",
                "character_name": "테스트",
                "potential_type": "잠재능력",
                "item_upgrade_result": "유지",
                "target_item": "아케인셰이드 무기",
                "potential_option_grade": "레전드리",
                "after_potential_option": [
                    {"value": "보스 몬스터 공격 시 데미지 : +40%", "grade": "레전드리"}
                ]
            }
        ]
    }"#;

    let history: PotentialHistory =
        serde_json::from_str(json_data).expect("failed to deserialize potential history");
    assert_eq!(history.count, Some(1));
    let entries = history.potential_history.unwrap();
    assert_eq!(
        entries[0].potential_option_grade.as_deref(),
        Some("레전드리")
    );
}

#[test]
fn test_cube_and_soul_potential_history_deserialization() {
    let cube_json = r#"{
        "count": 1,
        "cube_history": [
            {
                "id": "cube-1",
                "character_name": "테스터",
                "cube_type": "블랙 큐브",
                "target_item": "장비1"
            }
        ]
    }"#;
    let cube: CubeHistory = serde_json::from_str(cube_json).unwrap();
    assert_eq!(cube.count, Some(1));

    let soul_json = r#"{
        "count": 1,
        "soul_potential_history": [
            {
                "id": "soul-1",
                "character_name": "테스터",
                "soul_potential_grade": "위대한",
                "target_item": "무기1"
            }
        ]
    }"#;
    let soul: SoulPotentialHistory = serde_json::from_str(soul_json).unwrap();
    assert_eq!(soul.count, Some(1));
}

#[test]
fn test_ranking_deserialization() {
    let overall_json = r#"{
        "ranking": [
            {
                "date": "2024-01-15",
                "ranking": 1,
                "character_name": "랭커1",
                "world_name": "스카니아",
                "class_name": "아델",
                "character_level": 300
            }
        ]
    }"#;
    let overall: OverallRanking = serde_json::from_str(overall_json).unwrap();
    let ranks = overall.ranking.unwrap();
    assert_eq!(ranks[0].character_name.as_deref(), Some("랭커1"));

    let union_json = r#"{"ranking": [{"ranking": 1, "union_level": 9500}]}"#;
    let union: UnionRanking = serde_json::from_str(union_json).unwrap();
    assert_eq!(union.ranking.unwrap()[0].union_level, Some(9500));

    let guild_json = r#"{"ranking": [{"ranking": 1, "guild_name": "최강"}]}"#;
    let guild: GuildRanking = serde_json::from_str(guild_json).unwrap();
    assert_eq!(
        guild.ranking.unwrap()[0].guild_name.as_deref(),
        Some("최강")
    );

    let dojang_json = r#"{"ranking": [{"ranking": 1, "dojang_floor": 100}]}"#;
    let dojang: DojangRanking = serde_json::from_str(dojang_json).unwrap();
    assert_eq!(dojang.ranking.unwrap()[0].dojang_floor, Some(100));

    let theseed_json = r#"{"ranking": [{"ranking": 1, "theseed_floor": 50}]}"#;
    let theseed: TheSeedRanking = serde_json::from_str(theseed_json).unwrap();
    assert_eq!(theseed.ranking.unwrap()[0].theseed_floor, Some(50));

    let ach_json = r#"{"ranking": [{"ranking": 1, "trophy_score": 50000}]}"#;
    let ach: AchievementRanking = serde_json::from_str(ach_json).unwrap();
    assert_eq!(ach.ranking.unwrap()[0].trophy_score, Some(50000));
}

#[test]
fn test_notice_deserialization() {
    let list_json = r#"{
        "notice": [
            {
                "title": "정기점검 안내",
                "url": "https://maplestory.nexon.com/notice/1",
                "notice_id": 1001,
                "date": "2024-01-15T00:00+09:00"
            }
        ]
    }"#;
    let list: NoticeList = serde_json::from_str(list_json).unwrap();
    assert_eq!(list.notice.unwrap()[0].notice_id, Some(1001));

    let detail_json = r#"{
        "title": "공지 상세",
        "url": "https://maplestory.nexon.com/notice/1",
        "contents": "<p>본문 내용</p>",
        "date": "2024-01-15T00:00+09:00"
    }"#;
    let detail: NoticeDetail = serde_json::from_str(detail_json).unwrap();
    assert_eq!(detail.contents.as_deref(), Some("<p>본문 내용</p>"));

    let event_json = r#"{
        "event_notice": [
            {
                "title": "겨울 이벤트",
                "date_event_start": "2024-01-01T00:00+09:00",
                "date_event_end": "2024-02-01T00:00+09:00"
            }
        ]
    }"#;
    let event: EventNoticeList = serde_json::from_str(event_json).unwrap();
    assert_eq!(
        event.event_notice.unwrap()[0].title.as_deref(),
        Some("겨울 이벤트")
    );

    let cash_json = r#"{
        "cashshop_notice": [
            {
                "title": "로얄 스타일 쿠폰",
                "ongoing_flag": "false"
            }
        ]
    }"#;
    let cash: CashshopNoticeList = serde_json::from_str(cash_json).unwrap();
    assert_eq!(
        cash.cashshop_notice.unwrap()[0].ongoing_flag.as_deref(),
        Some("false")
    );
}

#[test]
fn test_scheduler_deserialization() {
    let json_data = r#"{
        "character_name": "스케줄러캐릭터",
        "world_name": "루나",
        "character_level": 275,
        "character_class": "섀도어",
        "daily_contents": [
            {
                "content_name": "소멸의 여로",
                "type": "quest",
                "registration_flag": "true",
                "now_count": 1,
                "max_count": 1,
                "quest_state": "2"
            }
        ],
        "boss_contents": [
            {
                "content_name": "자쿰",
                "difficulty": "카오스",
                "cycle": "주간",
                "complete_flag": "true"
            }
        ],
        "weekly_boss_clear_count": 12,
        "weekly_boss_clear_limit_count": 12
    }"#;

    let scheduler: CharacterStateResponse = serde_json::from_str(json_data).unwrap();
    assert_eq!(scheduler.character_name.as_deref(), Some("스케줄러캐릭터"));
    assert_eq!(scheduler.weekly_boss_clear_count, Some(12));
    assert_eq!(
        scheduler.daily_contents.unwrap()[0].content_name.as_deref(),
        Some("소멸의 여로")
    );
}

#[test]
fn test_battle_practice_deserialization() {
    let replay_json = r#"{
        "replay_list": [
            {
                "period_no": 1,
                "register_date": "2024-01-15T15:00:00+09:00",
                "replay_id": "rep-abc-123"
            }
        ]
    }"#;
    let replay: ReplayId = serde_json::from_str(replay_json).unwrap();
    assert_eq!(
        replay.replay_list.unwrap()[0].replay_id.as_deref(),
        Some("rep-abc-123")
    );

    let result_json = r#"{
        "total_play_time": 180000,
        "total_damage": 5000000000000,
        "total_dps": 27777777777,
        "end_type": "1",
        "like_count": 5,
        "skill_statistic": [
            {
                "skill_name": "블래스트",
                "damage": 2000000000000,
                "damage_percent": "40.0"
            }
        ]
    }"#;
    let result: BattlePracticeResult = serde_json::from_str(result_json).unwrap();
    assert_eq!(result.total_play_time, Some(180000));
    assert_eq!(result.like_count, Some(5));

    let timeline_json = r#"{
        "page_no": 1,
        "total_page_no": 10,
        "skill_timeline": [
            {
                "elapse_time": 1500,
                "skill_name": "스킬1",
                "hexa_skill_specificity_flag": "0"
            }
        ]
    }"#;
    let timeline: SkillTimeline = serde_json::from_str(timeline_json).unwrap();
    assert_eq!(timeline.page_no, Some(1));
    assert_eq!(timeline.skill_timeline.unwrap()[0].elapse_time, Some(1500));
}

#[test]
fn test_cash_item_equipment_2026_10_spec_fields() {
    let json_data = r#"{
        "character_look_mode": "0",
        "world_share_master_label_activate_flag": "1",
        "preset_no": 1,
        "cash_item_equipment_base": [
            {
                "cash_item_equipment_part": "무기",
                "cash_item_equipment_slot": "무기",
                "cash_item_name": "테스트 무기",
                "coloring_prism_flag": "1",
                "effect_prism_flag": "1"
            }
        ],
        "world_share_master_label_base": [
            {
                "cash_item_equipment_part": "모자",
                "cash_item_equipment_slot": "모자",
                "cash_item_name": "마스터 라벨 모자",
                "cash_item_label": "마스터라벨",
                "coloring_prism_flag": "0",
                "effect_prism_flag": "0"
            }
        ]
    }"#;

    let equip: CharacterCashItemEquipment =
        serde_json::from_str(json_data).expect("failed to deserialize cash item equipment");
    assert_eq!(
        equip.world_share_master_label_activate_flag.as_deref(),
        Some("1")
    );
    let base = equip.cash_item_equipment_base.expect("missing base");
    assert_eq!(base[0].coloring_prism_flag.as_deref(), Some("1"));
    assert_eq!(base[0].effect_prism_flag.as_deref(), Some("1"));
    let master_label = equip
        .world_share_master_label_base
        .expect("missing world_share_master_label_base");
    assert_eq!(master_label.len(), 1);
    assert_eq!(
        master_label[0].cash_item_name.as_deref(),
        Some("마스터 라벨 모자")
    );

    // Legacy field names should still deserialize via serde alias
    let legacy_json = r#"{
        "cash_item_name": "레거시 아이템",
        "cash_item_coloring_prism_flag": "1",
        "cash_item_effect_prism_flag": "0"
    }"#;
    let legacy: CashItemEquipmentDetail =
        serde_json::from_str(legacy_json).expect("failed to deserialize legacy cash item");
    assert_eq!(legacy.coloring_prism_flag.as_deref(), Some("1"));
    assert_eq!(legacy.effect_prism_flag.as_deref(), Some("0"));
}

#[test]
fn test_soul_potential_history_miracle_time_flag() {
    let json_data = r#"{
        "count": 1,
        "soul_potential_history": [
            {
                "id": "soul-1",
                "character_name": "아델",
                "date_create": "2026-10-22T12:00:00+09:00",
                "item_upgrade_result": "성공",
                "miracle_time_flag": "미라클 타임",
                "soul_potential_amplified_grade": 1,
                "target_item": "제네시스 튜너",
                "soul_potential_grade": "레전드리"
            }
        ]
    }"#;

    let history: SoulPotentialHistory =
        serde_json::from_str(json_data).expect("failed to deserialize soul potential history");
    let entries = history.soul_potential_history.expect("missing entries");
    assert_eq!(entries[0].miracle_time_flag.as_deref(), Some("미라클 타임"));
}

#[test]
fn test_battle_practice_cash_item_object_world_share_master_label() {
    let json_data = r#"{
        "cash_item_equipment_base": [],
        "additional_cash_item_equipment_base": [],
        "world_share_master_label_activate_flag": "1",
        "world_share_master_label_base": [
            {
                "cash_item_equipment_part": "상의",
                "cash_item_equipment_slot": "상의",
                "cash_item_name": "마스터 라벨 한벌옷",
                "cash_item_label": "마스터라벨"
            }
        ]
    }"#;

    let cash_obj: BattlePracticeCashItemObject =
        serde_json::from_str(json_data).expect("failed to deserialize battle practice cash obj");
    assert_eq!(
        cash_obj.world_share_master_label_activate_flag.as_deref(),
        Some("1")
    );
    let master_label = cash_obj
        .world_share_master_label_base
        .expect("missing world_share_master_label_base");
    assert_eq!(master_label.len(), 1);
    assert_eq!(
        master_label[0].cash_item_name.as_deref(),
        Some("마스터 라벨 한벌옷")
    );
}

#[test]
fn test_character_symbol_equipment_authentic_spectrum_2026_12() {
    let json_data = r#"{
        "date": "2026-12-17T00:00+09:00",
        "character_class": "아델",
        "symbol": [
            {
                "symbol_name": "어센틱심볼 : 탈라하트",
                "symbol_force": "110",
                "symbol_level": 11,
                "symbol_authentic_spectrum": [
                    {
                        "stat_name": "보스 몬스터 공격 시 데미지",
                        "stat_level": 5,
                        "stat_value": "10%"
                    }
                ]
            }
        ]
    }"#;

    let equip: CharacterSymbolEquipment =
        serde_json::from_str(json_data).expect("failed to deserialize symbol equipment");
    let symbols = equip.symbol.expect("missing symbol");
    let spectrum = symbols[0]
        .symbol_authentic_spectrum
        .as_ref()
        .expect("missing symbol_authentic_spectrum");
    assert_eq!(spectrum.len(), 1);
    assert_eq!(
        spectrum[0].stat_name.as_deref(),
        Some("보스 몬스터 공격 시 데미지")
    );
    assert_eq!(spectrum[0].stat_level, Some(5));
    assert_eq!(spectrum[0].stat_value.as_deref(), Some("10%"));
}

#[test]
fn test_character_pet_equipment_2026_12_spec_fields() {
    let json_data = r#"{
        "date": "2026-12-17T00:00+09:00",
        "pet_activate_flag": "2",
        "world_link_pet_1_name": "자석펫 1",
        "world_link_pet_1_nickname": "링크1",
        "world_link_pet_1_pet_type": "루나 쁘띠",
        "world_link_pet_1_equipment_preset_no": 1,
        "world_link_pet_1_equipment": {
            "item_name": "루나 쁘띠 장비",
            "scroll_upgrade": 9,
            "scroll_upgradable": 0
        },
        "world_link_pet_1_auto_skill": {
            "skill_1": "버프1"
        },
        "world_link_pet_1_skill": ["아이템 줍기", "자석"],
        "world_link_pet_1_date_expire": "2027-01-01T00:00+09:00",
        "world_link_pet_1_appearance": "미니 핑크빈",
        "world_link_pet_2_name": "자석펫 2",
        "world_link_pet_3_name": "자석펫 3",
        "world_link_pet_equipment_preset": {
            "preset_no": 1,
            "slot_no": 1,
            "item_name": "프리셋 펫장비",
            "scroll_upgrade": 8
        },
        "world_link_petite_luna_pet_skill": [
            {
                "skill_name": "루나 쁘띠 세트 효과",
                "skill_description": "공격력/마력 증가"
            }
        ],
        "pet_look_slot_activate_flag": "1",
        "pet_look_apply_flag": "1",
        "pet_1_look": {
            "pet_name": "외형 펫1",
            "pet_nickname": "코디펫1",
            "pet_appearance": "슬라임",
            "item_name": "외형 펫장비",
            "item_shape": "리본"
        },
        "pet_2_look": null,
        "pet_3_look": null
    }"#;

    let pet: CharacterPetEquipment =
        serde_json::from_str(json_data).expect("failed to deserialize pet equipment");
    assert_eq!(pet.pet_activate_flag.as_deref(), Some("2"));
    assert_eq!(pet.world_link_pet_1_name.as_deref(), Some("자석펫 1"));
    assert_eq!(pet.world_link_pet_1_equipment_preset_no, Some(1));
    assert_eq!(pet.world_link_pet_2_name.as_deref(), Some("자석펫 2"));
    assert_eq!(pet.world_link_pet_3_name.as_deref(), Some("자석펫 3"));
    let presets = pet
        .world_link_pet_equipment_preset
        .as_ref()
        .expect("missing world_link_pet_equipment_preset");
    assert_eq!(presets.len(), 1);
    assert_eq!(presets[0].preset_no, Some(1));
    assert_eq!(presets[0].item_name.as_deref(), Some("프리셋 펫장비"));
    let luna = pet
        .world_link_petite_luna_pet_skill
        .as_ref()
        .expect("missing world_link_petite_luna_pet_skill");
    assert_eq!(luna[0].skill_name.as_deref(), Some("루나 쁘띠 세트 효과"));
    assert_eq!(pet.pet_look_slot_activate_flag.as_deref(), Some("1"));
    assert_eq!(pet.pet_look_apply_flag.as_deref(), Some("1"));
    let look1 = pet.pet_1_look.as_ref().expect("missing pet_1_look");
    assert_eq!(look1.pet_name.as_deref(), Some("외형 펫1"));
    assert_eq!(look1.item_shape.as_deref(), Some("리본"));

    // Live API returns arrays for world_share_pet_equipment_preset and world_link_pet_equipment_preset
    let array_json = r#"{
        "world_share_pet_equipment_preset": [
            {"preset_no": 1, "slot_no": 1, "item_name": "자체 발광 포니", "scroll_upgrade": 8},
            {"preset_no": 1, "slot_no": 2, "item_name": "포니 리본", "scroll_upgrade": 7}
        ],
        "world_link_pet_equipment_preset": []
    }"#;
    let pet_arr: CharacterPetEquipment =
        serde_json::from_str(array_json).expect("failed to deserialize array pet presets");
    let share_presets = pet_arr
        .world_share_pet_equipment_preset
        .as_ref()
        .expect("missing world_share_pet_equipment_preset");
    assert_eq!(share_presets.len(), 2);
    assert_eq!(share_presets[0].item_name.as_deref(), Some("자체 발광 포니"));
    assert_eq!(
        pet_arr
            .world_link_pet_equipment_preset
            .as_ref()
            .expect("missing empty vec")
            .len(),
        0
    );
}

#[test]
fn test_character_hexa_matrix_stat_2026_12_spec_fields() {
    let json_data = r#"{
        "date": "2026-12-17T00:00+09:00",
        "character_class": "아델",
        "character_hexa_stat_core": [],
        "character_hexa_stat_core_2": [],
        "character_hexa_stat_core_3": [],
        "character_hexa_stat_core_4": [
            {
                "slot_id": "3",
                "main_stat_name": "크리티컬 데미지 증가",
                "sub_stat_name_1": "공격력 증가",
                "sub_stat_name_2": "보스 데미지 증가",
                "main_stat_level": 7,
                "sub_stat_level_1": 5,
                "sub_stat_level_2": 4,
                "stat_grade": 16
            }
        ],
        "preset_hexa_stat_core": [],
        "preset_hexa_stat_core_2": [],
        "preset_hexa_stat_core_3": [],
        "preset_hexa_stat_core_4": [
            {
                "slot_id": "3",
                "main_stat_name": "보스 데미지 증가",
                "main_stat_level": 10,
                "sub_stat_level_1": 5,
                "sub_stat_level_2": 5,
                "stat_grade": 20
            }
        ]
    }"#;

    let hexa_stat: CharacterHexaMatrixStat =
        serde_json::from_str(json_data).expect("failed to deserialize hexa stat");
    assert_eq!(hexa_stat.active_stat_cores().len(), 1);
    assert_eq!(hexa_stat.main_stat_level(4), Some(7));
    assert_eq!(hexa_stat.additional_stat_levels(4), Some((5, 4)));
    let prog = hexa_stat.remaining_materials(20);
    assert_eq!(prog.stat_cores_remaining.len(), 1);
    assert_eq!(prog.stat_cores_remaining[0].slot_index, 4);
    assert_eq!(prog.stat_cores_remaining[0].remaining_attempts, 4);
    let preset4 = hexa_stat
        .preset_hexa_stat_core_4
        .as_ref()
        .expect("missing preset_hexa_stat_core_4");
    assert_eq!(preset4[0].stat_grade, Some(20));
}

#[test]
fn test_union_artifact_2026_12_spec_fields() {
    let json_data = r#"{
        "date": "2026-12-17T00:00+09:00",
        "union_artifact_effect": [
            {"name": "보스 몬스터 공격 시 데미지 15.00% 증가", "level": 10}
        ],
        "union_artifact_crystal": [
            {
                "name": "크리스탈 : 주황",
                "validity_flag": null,
                "date_expire": null,
                "level": 5,
                "crystal_option_name_1": "올스탯 증가",
                "crystal_option_name_2": "공격력/마력 증가",
                "crystal_option_name_3": "보스 몬스터 공격 시 데미지 증가"
            }
        ],
        "union_artifact_remain_ap": 0,
        "use_preset_no": 2,
        "union_artifact_preset_1": {
            "union_artifact_effect": [
                {"name": "아이템 드롭률 12% 증가", "level": 6}
            ],
            "union_artifact_crystal": [],
            "union_artifact_remain_ap": 2
        },
        "union_artifact_preset_2": {
            "union_artifact_effect": [
                {"name": "보스 몬스터 공격 시 데미지 15.00% 증가", "level": 10}
            ],
            "union_artifact_crystal": [
                {
                    "name": "크리스탈 : 주황",
                    "level": 5,
                    "crystal_option_name_1": "보스 몬스터 공격 시 데미지 증가"
                }
            ],
            "union_artifact_remain_ap": 0
        },
        "union_artifact_preset_3": {
            "union_artifact_effect": [],
            "union_artifact_crystal": [],
            "union_artifact_remain_ap": 10
        }
    }"#;

    let artifact: UserUnionArtifact =
        serde_json::from_str(json_data).expect("failed to deserialize union artifact");
    assert!(artifact.is_active());
    assert_eq!(artifact.use_preset_no, Some(2));
    let active_preset = artifact.active_preset(None).expect("missing active preset");
    assert_eq!(active_preset.union_artifact_remain_ap, Some(0));
    let preset1 = artifact.active_preset(Some(1)).expect("missing preset 1");
    assert_eq!(preset1.union_artifact_remain_ap, Some(2));
    let preset1_stats = preset1.total_artifact_stats();
    assert_eq!(preset1_stats.get("아이템 드롭률").copied(), Some(12.0));
}

#[test]
fn test_battle_practice_2026_12_spec_fields() {
    let pet_json = r#"{
        "pet_activate_flag": "2",
        "world_link_pet_1_name": "연무장 링크 펫1",
        "world_link_pet_2_name": "연무장 링크 펫2",
        "world_link_pet_3_name": "연무장 링크 펫3",
        "world_link_petite_luna_pet_skill": [
            {"skill_name": "루나 쁘띠 스킬"}
        ]
    }"#;
    let pet_obj: BattlePracticePetObject =
        serde_json::from_str(pet_json).expect("failed to deserialize battle practice pet obj");
    assert_eq!(pet_obj.pet_activate_flag.as_deref(), Some("2"));
    assert_eq!(
        pet_obj.world_link_pet_1_name.as_deref(),
        Some("연무장 링크 펫1")
    );
    assert_eq!(
        pet_obj.world_link_pet_3_name.as_deref(),
        Some("연무장 링크 펫3")
    );
    assert_eq!(
        pet_obj
            .world_link_petite_luna_pet_skill
            .as_ref()
            .unwrap()[0]
            .skill_name
            .as_deref(),
        Some("루나 쁘띠 스킬")
    );

    let hexa_json = r#"{
        "character_hexa_stat_core": [
            {"slot_id": "0", "main_stat_name": "크리티컬 데미지 증가", "stat_grade": 20}
        ],
        "character_hexa_stat_core_4": [
            {"slot_id": "3", "main_stat_name": "보스 데미지 증가", "stat_grade": 20}
        ]
    }"#;
    let hexa_obj: BattlePracticeHexaMatrixStatObject =
        serde_json::from_str(hexa_json).expect("failed to deserialize battle practice hexa stat");
    assert_eq!(
        hexa_obj.character_hexa_stat_core_1.as_ref().unwrap()[0]
            .main_stat_name
            .as_deref(),
        Some("크리티컬 데미지 증가")
    );
    assert_eq!(
        hexa_obj.character_hexa_stat_core_4.as_ref().unwrap()[0]
            .main_stat_name
            .as_deref(),
        Some("보스 데미지 증가")
    );

    let skill_json = r#"{
        "character_skill": [
            {
                "skill_name": "블레이드 퓨리-리인포스",
                "skill_description": "데미지를 증가시킨다.",
                "skill_level": 1,
                "skill_effect": "데미지 20% 증가",
                "skill_icon": "https://example.com/skill.png"
            }
        ]
    }"#;
    let skill_obj: BattlePracticeSkillObject =
        serde_json::from_str(skill_json).expect("failed to deserialize battle practice skill obj");
    let skills = skill_obj
        .character_skill
        .as_ref()
        .expect("missing character_skill");
    assert_eq!(skills.len(), 1);
    assert_eq!(
        skills[0].skill_name.as_deref(),
        Some("블레이드 퓨리-리인포스")
    );
    assert_eq!(skills[0].skill_level, Some(1));
}

//! Live API and Offline Cassette Replay E2E tests for MapleStory OpenAPI.
//!
//! If `NEXON_API_KEY` is present in the environment (or in a `.env` file),
//! this test suite executes real API calls for "온앤온" and "니니류".
//! When `NEXON_API_KEY` is absent (e.g., in offline CI environments), it automatically
//! falls back to a local golden-fixture replay server so all E2E assertions still run.
//! Own-account tests redact sensitive identifiers from errors and suppress account logs
//! when running in `CI` or `GITHUB_ACTIONS`.

use maplestory_openapi::MapleStoryClient;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn spawn_offline_fixture_server() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).await.unwrap_or(0);
                if n == 0 {
                    return;
                }
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("");
                let path = first_line.split_whitespace().nth(1).unwrap_or("");

                // AvatarCode::new only accepts 'A'..='P'; use a valid 1024-char code.
                let avatar_hex = "AB".repeat(512);
                let look_url = format!(
                    "https://open.api.nexon.com/static/maplestory/character/look/{}",
                    avatar_hex
                );

                let body = if path.starts_with("/maplestory/v1/id") {
                    if path.contains("%EB%8B%88%EB%8B%88%EB%A5%98") || path.contains("니니류") {
                        r#"{"ocid": "offline-ocid-niniryu"}"#.to_string()
                    } else {
                        r#"{"ocid": "offline-ocid-onandon"}"#.to_string()
                    }
                } else if path.starts_with("/maplestory/v1/character/list") {
                    r#"{"account_list": [{"account_id": "offline-acc-1", "character_list": [{"ocid": "offline-ocid-onandon", "character_name": "온앤온", "world_name": "스카니아", "character_class": "아델", "character_level": 290}]}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/basic") {
                    if path.contains("offline-ocid-niniryu") {
                        format!(
                            r#"{{"character_name": "니니류", "world_name": "스카니아", "character_gender": "여", "character_class": "비숍", "character_level": 285, "character_guild_name": "온앤온", "character_image": "{}"}}"#,
                            look_url
                        )
                    } else {
                        format!(
                            r#"{{"character_name": "온앤온", "world_name": "스카니아", "character_gender": "여", "character_class": "아델", "character_level": 290, "character_guild_name": "온앤온", "character_image": "{}"}}"#,
                            look_url
                        )
                    }
                } else if path.starts_with("/maplestory/v1/character/stat") {
                    r#"{"character_class": "아델", "final_stat": [{"stat_name": "전투력", "stat_value": "450000000"}, {"stat_name": "아케인포스", "stat_value": "1350"}, {"stat_name": "어센틱포스", "stat_value": "660"}, {"stat_name": "보스 몬스터 데미지", "stat_value": "400"}, {"stat_name": "방어율 무시", "stat_value": "96"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/hyper-stat") {
                    r#"{"date": "2026-12-17", "character_class": "아델", "use_preset_no": "1", "use_available_hyper_stat": 1200, "hyper_stat_preset_1": [{"stat_type": "DF/TF/PP", "stat_point": 0, "stat_level": 0, "stat_increase": null}], "hyper_stat_preset_1_remain_point": 0}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/propensity") {
                    r#"{"date": "2026-12-17", "charisma_level": 100, "sensibility_level": 100, "insight_level": 100, "willingness_level": 100, "handicraft_level": 100, "charm_level": 100}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/ability") {
                    r#"{"date": "2026-12-17", "ability_grade": "레전드리", "ability_info": [{"ability_no": "1", "ability_grade": "레전드리", "ability_value": "보스 몬스터 공격 시 데미지 20% 증가"}], "remain_fame": 100000, "preset_no": 1}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/item-equipment") {
                    r#"{"item_equipment": [{"item_equipment_part": "모자", "item_equipment_slot": "모자", "item_name": "에테르넬 나이트헬름", "item_icon": "https://example.com/hat.png", "starforce": "22", "potential_option_1": "STR +12%", "potential_option_2": "STR +9%", "potential_option_3": "올스탯 +9%", "additional_potential_option_1": "공격력 +12%"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/cashitem-equipment") {
                    r#"{"cash_item_equipment_base": [{"cash_item_equipment_part": "모자", "cash_item_equipment_slot": "모자", "cash_item_name": "트윙클 글리터", "cash_item_icon": "https://example.com/cash_hat.png"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/beauty-equipment") {
                    r#"{"character_hair": {"hair_name": "블링 신비 헤어", "base_color": "검은색"}, "character_face": {"face_name": "조용한 눈 얼굴", "base_color": "검은색"}, "character_skin": {"skin_name": "뽀송 꽃잎 피부"}}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/android-equipment") {
                    r#"{"date": "2026-12-17", "android_name": "테스트 안드로이드", "android_grade": "9"}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/pet-equipment") {
                    r#"{"date": "2026-12-17", "pet_activate_flag": "1", "world_share_pet_equipment_preset": [{"preset_no": 1, "slot_no": 1, "item_name": "자체 발광 포니", "scroll_upgrade": 8}], "world_link_pet_equipment_preset": [], "world_link_petite_luna_pet_skill": [], "pet_look_slot_activate_flag": "1", "pet_look_apply_flag": "0", "pet_1_look": null}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/link-skill") {
                    r#"{"date": "2026-12-17", "character_class": "아델", "character_link_skill": [{"skill_name": "임피리얼 가드", "skill_level": 2}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/skill") {
                    r#"{"date": "2026-12-17", "character_class": "아델", "character_skill_grade": "6", "character_skill": [{"skill_name": "마에스트로", "skill_level": 30}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/vmatrix") {
                    r#"{"date": "2026-12-17", "character_class": "아델", "character_v_core_equipment": [{"slot_id": "0", "v_core_name": "디바이드", "v_core_type": "강화코어", "v_core_level": 25}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/hexamatrix-stat") {
                    r#"{"date": "2026-12-17", "character_class": "아델", "character_hexa_stat_core": [{"slot_id": "0", "main_stat_name": "크리티컬 데미지 증가", "main_stat_level": 8, "sub_stat_level_1": 7, "sub_stat_level_2": 5, "stat_grade": 20}], "character_hexa_stat_core_2": [], "character_hexa_stat_core_3": [], "character_hexa_stat_core_4": [], "preset_hexa_stat_core_4": []}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/hexamatrix") {
                    r#"{"date": "2026-12-17", "character_hexa_core_equipment": [{"hexa_core_name": "마에스트로", "hexa_core_level": 20, "hexa_core_type": "스킬 코어"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/other-stat") {
                    r#"{"date": "2026-12-17", "other_stat": []}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/ring-exchange-skill-equipment")
                {
                    r#"{"date": "2026-03-17", "character_class": "아델", "special_ring_exchange_name": "리스트레인트 링", "special_ring_exchange_level": 4}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/ring-reserve-skill-equipment")
                {
                    r#"{"date": "2026-12-17", "character_class": "아델", "special_ring_reserve_name": "웨폰퍼프-S 링", "special_ring_reserve_level": 4}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/popularity") {
                    r#"{"popularity": 1234}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/dojang") {
                    r#"{"dojang_best_floor": 85, "dojang_best_time": 720}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/symbol-equipment") {
                    r#"{"symbol": [{"symbol_name": "아케인심볼 : 소멸의 여로", "symbol_force": "220", "symbol_level": 20, "symbol_authentic_spectrum": []}, {"symbol_name": "어센틱심볼 : 세르니움", "symbol_force": "110", "symbol_level": 11, "symbol_authentic_spectrum": [{"stat_name": "보스 몬스터 공격 시 데미지", "stat_level": 3, "stat_value": "6%"}]}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/character/set-effect") {
                    r#"{"set_effect": [{"set_name": "에테르넬 세트 (전사)", "total_set_count": 4, "set_effect_info": [{"set_count": 2, "set_option": "보스 몬스터 공격 시 데미지 +10%"}, {"set_count": 4, "set_option": "크리티컬 데미지 +8%"}]}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/user/union-raider") {
                    r#"{"date": "2026-12-17", "union_raider_stat": ["STR 80 증가"], "union_occupied_stat": ["보스 몬스터 공격 시 데미지 40% 증가"], "union_block": [{"block_type": "전사", "block_class": "히어로", "block_level": "250"}], "union_inner_stat": [], "use_preset_no": 1, "union_raider_preset_1": {"union_raider_stat": ["STR 80 증가"], "union_occupied_stat": [], "union_inner_stat": [], "union_block": []}}"#.to_string()
                } else if path.starts_with("/maplestory/v1/user/union-artifact") {
                    r#"{"union_artifact_effect": [{"name": "보스 몬스터 공격 시 데미지 +15%", "level": 10}, {"name": "크리티컬 데미지 +7.50%", "level": 10}], "union_artifact_crystal": [{"name": "크리스탈 : 주황버섯", "level": 5, "validity_flag": null, "date_expire": null, "crystal_option_name_1": "보스 몬스터 공격 시 데미지 증가", "crystal_option_name_2": "크리티컬 데미지 증가", "crystal_option_name_3": "올스탯 증가"}], "union_artifact_remain_ap": 12, "use_preset_no": 1, "union_artifact_preset_1": {"union_artifact_effect": [{"name": "보스 몬스터 공격 시 데미지 15.00% 증가", "level": 10}], "union_artifact_crystal": [], "union_artifact_remain_ap": 0}, "union_artifact_preset_2": {"union_artifact_effect": [], "union_artifact_crystal": [], "union_artifact_remain_ap": 10}, "union_artifact_preset_3": {"union_artifact_effect": [], "union_artifact_crystal": [], "union_artifact_remain_ap": 10}}"#.to_string()
                } else if path.starts_with("/maplestory/v1/user/union-champion") {
                    r#"{"date": "2026-12-17", "union_champion": [], "champion_badge_total_info": []}"#.to_string()
                } else if path.starts_with("/maplestory/v1/user/union") {
                    r#"{"union_level": 9500, "union_grade": "그랜드 마스터 유니온 4", "union_artifact_level": 50}"#.to_string()
                } else if path.starts_with("/maplestory/v1/user/achievement") {
                    r#"{"account_list": [{"account_id": "offline-acc-1", "achievement_achieve": [{"achievement_name": "[메이플] 첫 걸음", "achievement_description": "시작"}]}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/ouid") {
                    r#"{"ouid": "offline-ouid-1"}"#.to_string()
                } else if path.starts_with("/maplestory/v1/scheduler/character-state") {
                    r#"{"date": "2026-12-19", "character_name": "온앤온", "world_name": "스카니아", "character_level": 290, "character_class": "아델", "daily_contents": [{"content_name": "소멸의 여로", "type": "quest", "registration_flag": "true", "now_count": 1, "max_count": 1, "quest_state": "2"}], "weekly_contents": [], "boss_contents": [{"content_name": "자쿰", "difficulty": "카오스", "cycle": "주간", "complete_flag": "true"}], "weekly_boss_clear_count": 1, "weekly_boss_clear_limit_count": 12}"#.to_string()
                } else if path.starts_with("/maplestory/v1/history/starforce") {
                    r#"{"count": 1, "next_cursor": null, "starforce_history": [{"id": "sf-1", "item_upgrade_result": "성공", "before_starforce_count": 16, "after_starforce_count": 17, "target_item": "테스트 장비"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/history/potential") {
                    r#"{"count": 1, "next_cursor": null, "potential_history": [{"id": "pot-1", "item_upgrade_result": "유지", "target_item": "테스트 장비"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/history/cube") {
                    r#"{"count": 1, "next_cursor": null, "cube_history": [{"id": "cube-1", "cube_type": "블랙 큐브", "target_item": "테스트 장비"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/history/soul-potential") {
                    r#"{"count": 1, "next_cursor": null, "soul_potential_history": [{"id": "soul-1", "item_upgrade_result": "성공", "miracle_time_flag": "미라클 타임", "target_item": "테스트 무기"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/battle-practice/replay-id") {
                    r#"{"replay_list": [{"period_no": 1, "register_date": "2026-12-17T12:00:00+09:00", "replay_id": "offline-replay-1"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/battle-practice/result") {
                    r#"{"register_date": "2026-12-17T12:00:00+09:00", "total_play_time": 120000, "total_damage": 1000000000000, "total_dps": 8333333333, "end_type": "1", "like_count": 3, "skill_statistic": [{"skill_name": "디바이드", "damage": 500000000000, "damage_percent": "50.0"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/battle-practice/skill-timeline") {
                    r#"{"page_no": 1, "total_page_no": 1, "skill_timeline": [{"elapse_time": 1000, "skill_name": "디바이드", "hexa_skill_specificity_flag": "0"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/battle-practice/character-info") {
                    r#"{"basic_object": {"character_name": "온앤온", "character_level": 290, "character_class": "아델"}, "stat_object": {"basic_stat_object": {"character_stat": [{"stat_name": "전투력", "stat_value": "450000000"}]}}, "pet_object": {"pet_activate_flag": "2", "world_link_pet_1_name": "링크펫1"}, "skill_object": {"character_skill": [{"skill_name": "디바이드", "skill_level": 30}]}, "hexa_matrix_object": {"hexa_matrix_stat_object": {"character_hexa_stat_core": [{"slot_id": "0", "main_stat_name": "크리티컬 데미지 증가", "stat_grade": 20}], "character_hexa_stat_core_4": []}}}"#.to_string()
                } else if path.starts_with("/maplestory/v1/guild/id") {
                    r#"{"oguild_id": "offline-oguild-onandon"}"#.to_string()
                } else if path.starts_with("/maplestory/v1/guild/basic") {
                    r#"{"guild_name": "온앤온", "world_name": "스카니아", "guild_level": 30, "guild_fame": 100000, "guild_point": 10000000, "guild_master_name": "온앤온", "guild_member_count": 2, "guild_member": ["온앤온", "니니류"], "guild_skill": [{"skill_name": "길드 정기 지원 I", "skill_level": 4}], "guild_noblesse_skill": [{"skill_name": "보스 슬레이어", "skill_level": 15}, {"skill_name": "크게 한방", "skill_level": 15}, {"skill_name": "방어력 무시", "skill_level": 15}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/ranking/overall") {
                    r#"{"ranking": [{"date": "2026-10-10", "ranking": 1, "character_name": "온앤온", "world_name": "스카니아", "class_name": "전사", "sub_class_name": "아델", "character_level": 295, "character_exp": 100000000, "character_popularity": 5000, "character_guildname": "온앤온"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/ranking/union") {
                    r#"{"ranking": [{"date": "2026-10-10", "ranking": 1, "character_name": "온앤온", "union_level": 9500}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/ranking/guild") {
                    r#"{"ranking": [{"date": "2026-10-10", "ranking": 1, "guild_name": "온앤온"}]}"#
                        .to_string()
                } else if path.starts_with("/maplestory/v1/ranking/dojang") {
                    r#"{"ranking": [{"date": "2026-10-10", "ranking": 1, "dojang_floor": 90}]}"#
                        .to_string()
                } else if path.starts_with("/maplestory/v1/ranking/theseed") {
                    r#"{"ranking": [{"date": "2026-10-10", "ranking": 1, "theseed_floor": 50}]}"#
                        .to_string()
                } else if path.starts_with("/maplestory/v1/ranking/achievement") {
                    r#"{"ranking": [{"date": "2026-10-10", "ranking": 1, "trophy_score": 50000}]}"#
                        .to_string()
                } else if path.starts_with("/maplestory/v1/notice-update/detail") {
                    r#"{"title": "[업데이트] 상세", "url": "https://example.com/u/1", "contents": "<p>업데이트</p>", "date": "2026-10-10T00:00+09:00"}"#.to_string()
                } else if path.starts_with("/maplestory/v1/notice-update") {
                    r#"{"update_notice": [{"title": "[업데이트] 안내", "url": "https://example.com/u/1", "notice_id": 2, "date": "2026-10-10T00:00+09:00"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/notice-event/detail") {
                    r#"{"title": "[이벤트] 상세", "url": "https://example.com/e/1", "contents": "<p>이벤트</p>", "date": "2026-10-10T00:00+09:00"}"#.to_string()
                } else if path.starts_with("/maplestory/v1/notice-event") {
                    r#"{"event_notice": [{"title": "[이벤트] 안내", "url": "https://example.com/e/1", "notice_id": 3, "date": "2026-10-10T00:00+09:00"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/notice-cashshop/detail") {
                    r#"{"title": "[캐시샵] 상세", "url": "https://example.com/c/1", "contents": "<p>캐시샵</p>", "date": "2026-10-10T00:00+09:00"}"#.to_string()
                } else if path.starts_with("/maplestory/v1/notice-cashshop") {
                    r#"{"cashshop_notice": [{"title": "[캐시샵] 안내", "url": "https://example.com/c/1", "notice_id": 4, "date": "2026-10-10T00:00+09:00"}]}"#.to_string()
                } else if path.starts_with("/maplestory/v1/notice/detail") {
                    r#"{"title": "[공지] 상세", "url": "https://example.com/n/1", "contents": "<p>공지</p>", "date": "2026-10-10T00:00+09:00"}"#.to_string()
                } else if path.starts_with("/maplestory/v1/notice") {
                    r#"{"notice": [{"title": "[공지] 클라이언트 패치 안내", "url": "https://maplestory.nexon.com/News/Notice/1", "notice_id": 1, "date": "2026-10-10T00:00+09:00"}]}"#.to_string()
                } else {
                    r#"{}"#.to_string()
                };

                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(response.as_bytes()).await;
            });
        }
    });

    format!("http://{}", addr)
}

async fn setup_client_with_mode() -> (MapleStoryClient, bool) {
    let _ = dotenvy::dotenv();
    let _ = dotenvy::from_filename("../.env");

    if let Ok(key) = std::env::var("NEXON_API_KEY") {
        let trimmed = key.trim();
        if !trimmed.is_empty() {
            let client = MapleStoryClient::builder()
                .api_key(trimmed)
                .max_concurrency(10)
                .max_retries(6)
                .build()
                .expect("failed to build live client");
            return (client, true);
        }
    }

    eprintln!("NEXON_API_KEY not found; using offline fixture replay server for E2E verification");
    let base_url = spawn_offline_fixture_server().await;
    let client = MapleStoryClient::builder()
        .api_key("offline_replay_key")
        .base_url(base_url)
        .build()
        .expect("failed to build offline replay client");
    (client, false)
}

async fn setup_client() -> MapleStoryClient {
    setup_client_with_mode().await.0
}

fn kst_days_ago(days: i64) -> String {
    (chrono::Utc::now() + chrono::Duration::hours(9) - chrono::Duration::days(days))
        .format("%Y-%m-%d")
        .to_string()
}

fn is_ci_env() -> bool {
    std::env::var_os("GITHUB_ACTIONS").is_some() || std::env::var_os("CI").is_some()
}

/// Redacts sensitive identifiers (character names, OCIDs, URLs, raw response snippets)
/// before formatting errors in own-account tests so CI/test logs never leak account data.
fn redact_account_error(err: &maplestory_openapi::MapleStoryError) -> String {
    use maplestory_openapi::MapleStoryError;
    match err {
        MapleStoryError::Request(e) => format!(
            "RequestError(status={:?}, timeout={}, connect={}, decode={})",
            e.status().map(|s| s.as_u16()),
            e.is_timeout(),
            e.is_connect(),
            e.is_decode(),
        ),
        MapleStoryError::ApiError { code, status, .. } => {
            format!("ApiError(status={status}, code={code})")
        }
        MapleStoryError::ParseError(_) => "ParseError(redacted)".to_string(),
        MapleStoryError::CharacterNotFound { .. } => "CharacterNotFound(redacted)".to_string(),
        MapleStoryError::InvalidDate { date } => format!("InvalidDate({date})"),
        MapleStoryError::InvalidParameter(_) => "InvalidParameter(redacted)".to_string(),
        MapleStoryError::RateLimited {
            retry_after, code, ..
        } => format!("RateLimited(code={code}, retry_after={retry_after}s)"),
        MapleStoryError::AuthenticationFailed { code, .. } => {
            format!("AuthenticationFailed(code={code})")
        }
        MapleStoryError::Forbidden { code, .. } => format!("Forbidden(code={code})"),
        MapleStoryError::InternalServerError { code, .. } => {
            format!("InternalServerError(code={code})")
        }
        MapleStoryError::ServiceUnavailable { code, .. } => {
            format!("ServiceUnavailable(code={code})")
        }
        MapleStoryError::DateOutOfRange { date, .. } => format!("DateOutOfRange({date})"),
        MapleStoryError::Url(_) => "UrlError(redacted)".to_string(),
        MapleStoryError::Other(_) => "OtherError(redacted)".to_string(),
    }
}

#[tokio::test]
async fn test_live_lookup_and_coordination_for_target_characters() {
    let client = setup_client().await;
    let test_targets = ["온앤온", "니니류"];

    for &name in &test_targets {
        println!("\n=== Live/Replay Test for Character: {} ===", name);

        // 1. One-call basic info
        let basic = client
            .get_character_by_name(name)
            .await
            .expect("failed to get basic info");
        assert_eq!(basic.character_name.as_deref(), Some(name));
        println!(
            "  Basic: Lv.{} {} ({})",
            basic.character_level.unwrap_or(0),
            basic.character_class.as_deref().unwrap_or("?"),
            basic.world_name.as_deref().unwrap_or("?")
        );

        // 2. One-call stat info and domain helpers
        let stat = client
            .get_character_stat_by_name(name)
            .await
            .expect("failed to get stat info");
        let cp = stat.combat_power();
        println!("  Combat Power: {:?}", cp);
        assert!(cp.is_some(), "combat power should be present");

        // 3. One-call coordination (코디 정보: 캐시 우선 + 일반 아이템 + 모루 외형)
        let coordination = client
            .get_character_coordination_by_name(name)
            .await
            .expect("failed to get coordination");

        assert!(
            !coordination.visible_items.is_empty(),
            "character should have visible equipment"
        );

        // 4. One-call comprehensive profile
        let profile = client
            .get_character_profile_by_name(name)
            .await
            .expect("failed to get character profile");
        assert_eq!(profile.basic.character_name.as_deref(), Some(name));
        assert!(!profile.coordination.visible_items.is_empty());

        // 5. One-call all-in-one CharacterDashboard
        let dash = client
            .get_character_dashboard_by_name(name)
            .await
            .expect("failed to get character dashboard");
        assert_eq!(dash.character_name(), name);
        assert!(dash.character_level() > 0);
        assert!(dash.combat_power() > 0);
        assert!(dash.union_level().is_some());

        if name == "온앤온" {
            assert_eq!(dash.guild_name(), Some("온앤온"));
            assert!(dash.noblesse_skill_points() > 0);
            assert!(dash.arcane_force() > 0);
            assert!(dash.authentic_force() > 0);
            assert!(dash.dojang_best_floor().is_some());
            assert!(dash.avatar_code().is_some());
            println!(
                "  Dashboard verified for 온앤온: CP={}, Guild={}, Noblesse={}p",
                dash.combat_power(),
                dash.guild_name().unwrap_or(""),
                dash.noblesse_skill_points()
            );
        }
    }
}

#[tokio::test]
async fn test_live_guild_and_profile() {
    let client = setup_client().await;

    println!("\n=== Live/Replay Test: Guild & GuildProfile ===");
    let guild_profile = client
        .guild()
        .get_guild_profile("온앤온", "스카니아")
        .await
        .expect("failed to get guild profile");

    assert_eq!(guild_profile.basic.guild_name.as_deref(), Some("온앤온"));
    assert_eq!(guild_profile.basic.world_name.as_deref(), Some("스카니아"));
    println!(
        "  Guild: {} (Lv.{}, Master: {:?}, Noblesse: {}p)",
        guild_profile.basic.guild_name.as_deref().unwrap_or(""),
        guild_profile.basic.guild_level.unwrap_or(0),
        guild_profile.basic.guild_master_name,
        guild_profile.total_noblesse_points
    );
    assert!(guild_profile.total_noblesse_points > 0);
    assert!(!guild_profile.noblesse_skills.is_empty());
}

#[tokio::test]
async fn test_live_union_and_artifact() {
    let client = setup_client().await;

    println!("\n=== Live/Replay Test: Union & Union Artifact ===");
    let union_info = client
        .union()
        .get_by_name("온앤온")
        .await
        .expect("failed to get union info");

    let union_level = union_info.union_level.unwrap_or(0);
    println!("  Union Level: {}", union_level);
    assert!(union_level > 0);

    let artifact = client
        .union()
        .get_artifact_by_name("온앤온")
        .await
        .expect("failed to get union artifact info");

    let active_effects_count = artifact.active_effects().count();
    let stats = artifact.total_artifact_stats();
    let typed_stats = artifact.total_artifact_stats_typed();
    println!(
        "  Union Artifact Active Effects: {}, Parsed Stat Categories: {}, Typed Stats: {}",
        active_effects_count,
        stats.len(),
        typed_stats.len()
    );
    assert!(active_effects_count > 0);
    assert!(!typed_stats.is_empty());
}

#[tokio::test]
async fn test_live_equipment_and_set_effects() {
    let client = setup_client().await;

    println!("\n=== Live/Replay Test: Item Equipment & Set Effects ===");
    let equip = client
        .get_character_item_equipment_by_name("온앤온")
        .await
        .expect("failed to get item equipment");

    let items = equip.item_equipment.unwrap_or_default();
    assert!(!items.is_empty());

    let mut parsed_potential_count = 0;
    for item in &items {
        let parsed_lines = item.all_potential_options_parsed();
        if !parsed_lines.is_empty() {
            parsed_potential_count += 1;
        }
    }
    assert!(parsed_potential_count > 0);

    let ocid = client.get_ocid("온앤온").await.expect("failed to get ocid");
    let set_effects = client
        .get_character_set_effect(&ocid, None)
        .await
        .expect("failed to get set effects");

    let sets = set_effects.set_effect.unwrap_or_default();
    assert!(!sets.is_empty());
}

#[tokio::test]
async fn test_live_rankings_and_notices() {
    let client = setup_client().await;

    println!("\n=== Live/Replay Test: Overall Ranking & Notices ===");
    use maplestory_openapi::models::ranking::OverallRankingQuery;
    let ranking_date = (chrono::Utc::now() + chrono::Duration::hours(9)
        - chrono::Duration::days(2))
    .format("%Y-%m-%d")
    .to_string();
    let ranking = client
        .ranking()
        .get_overall(OverallRankingQuery {
            date: Some(&ranking_date),
            page: Some(1),
            ..Default::default()
        })
        .await
        .expect("failed to fetch overall ranking");

    let rank_list = ranking.ranking.unwrap_or_default();
    assert!(!rank_list.is_empty());

    let notices = client
        .notice()
        .get_notice_list()
        .await
        .expect("failed to fetch notice list");

    let notice_items = notices.notice.unwrap_or_default();
    assert!(!notice_items.is_empty());
}

#[tokio::test]
async fn test_offline_fixture_replay_fallback_explicit() {
    let base_url = spawn_offline_fixture_server().await;
    let client = MapleStoryClient::builder()
        .api_key("offline_replay_key")
        .base_url(base_url)
        .build()
        .unwrap();

    let dash = client
        .get_character_dashboard_by_name("온앤온")
        .await
        .expect("offline fixture dashboard should succeed");
    assert_eq!(dash.character_name(), "온앤온");
    assert_eq!(dash.combat_power(), 450_000_000);
    assert_eq!(dash.union_level(), Some(9500));

    let guild_profile = client
        .guild()
        .get_profile_with_members("온앤온", "스카니아", None, true)
        .await
        .expect("offline fixture guild profile with members should succeed");
    assert_eq!(guild_profile.member_combat_powers.len(), 2);
    assert_eq!(guild_profile.total_member_combat_power(), 900_000_000);

    // Explicitly verify newly added offline fixture routes stay aligned
    let ocid = client.get_ocid("온앤온").await.unwrap();
    let pet = client
        .get_character_pet_equipment(&ocid, None)
        .await
        .unwrap();
    assert_eq!(
        pet.world_share_pet_equipment_preset.as_ref().unwrap().len(),
        1
    );
    let hexa_stat = client
        .get_character_hexamatrix_stat(&ocid, None)
        .await
        .unwrap();
    assert_eq!(hexa_stat.active_stat_cores().len(), 1);
    let artifact = client.union().get_artifact(&ocid, None).await.unwrap();
    assert_eq!(artifact.use_preset_no, Some(1));
    assert!(artifact.active_preset(None).is_some());
    let ach = client.user().get_achievement(None).await.unwrap();
    assert_eq!(ach.total_achieved_count(), 1);
    let sched = client
        .scheduler()
        .get_character_state(&ocid, None)
        .await
        .unwrap();
    assert_eq!(sched.character_name.as_deref(), Some("온앤온"));
    let sf = client
        .history()
        .get_starforce(10, None, None)
        .await
        .unwrap();
    assert_eq!(sf.count, Some(1));
    let bp_info = client
        .battle_practice()
        .get_character_info("offline-replay-1")
        .await
        .unwrap();
    assert_eq!(
        bp_info.skill_object.unwrap().character_skill.unwrap()[0]
            .skill_name
            .as_deref(),
        Some("디바이드")
    );
    let union_rank = client
        .ranking()
        .get_union(maplestory_openapi::models::ranking::UnionRankingQuery::default())
        .await
        .unwrap();
    assert!(!union_rank.ranking.unwrap().is_empty());
    let upd_detail = client.notice().get_update_notice_detail(2).await.unwrap();
    assert!(upd_detail.contents.is_some());
}

#[tokio::test]
async fn test_live_character_all_detail_endpoints_and_2026_12_fields() {
    use maplestory_openapi::models::common::SkillGrade;

    let client = setup_client().await;
    let ocid = client.get_ocid("온앤온").await.expect("failed to get ocid");

    let hyper = client
        .get_character_hyper_stat(&ocid, None)
        .await
        .expect("hyper-stat failed");
    assert!(hyper.use_preset_no.is_some() || hyper.character_class.is_some());

    let propensity = client
        .get_character_propensity(&ocid, None)
        .await
        .expect("propensity failed");
    assert!(propensity.charisma_level.is_some());

    let ability = client
        .get_character_ability(&ocid, None)
        .await
        .expect("ability failed");
    assert!(ability.ability_grade.is_some());

    let symbol = client
        .get_character_symbol_equipment(&ocid, None)
        .await
        .expect("symbol-equipment failed");
    let symbols = symbol.symbol.as_ref().expect("missing symbol list");
    assert!(!symbols.is_empty());
    let spectrum_present = symbols
        .iter()
        .filter(|s| s.symbol_authentic_spectrum.is_some())
        .count();
    println!(
        "  Symbol count: {}, with authentic_spectrum field: {}",
        symbols.len(),
        spectrum_present
    );

    let android = client
        .get_character_android_equipment(&ocid, None)
        .await
        .expect("android-equipment failed");
    let _ = android.android_name;

    let pet = client
        .get_character_pet_equipment(&ocid, None)
        .await
        .expect("pet-equipment failed");
    assert!(pet.pet_activate_flag.is_some());
    assert!(pet.pet_look_slot_activate_flag.is_some());
    println!(
        "  Pet activate_flag={:?}, share_presets={}, link_presets={}, look_slot_flag={:?}",
        pet.pet_activate_flag,
        pet.world_share_pet_equipment_preset
            .as_ref()
            .map_or(0, Vec::len),
        pet.world_link_pet_equipment_preset
            .as_ref()
            .map_or(0, Vec::len),
        pet.pet_look_slot_activate_flag
    );

    let skill = client
        .get_character_skill(&ocid, SkillGrade::Sixth, None)
        .await
        .expect("skill(6th) failed");
    assert!(!skill.character_skill.unwrap_or_default().is_empty());

    let link_skill = client
        .get_character_link_skill(&ocid, None)
        .await
        .expect("link-skill failed");
    assert!(!link_skill
        .character_link_skill
        .unwrap_or_default()
        .is_empty());

    let vmatrix = client
        .get_character_vmatrix(&ocid, None)
        .await
        .expect("vmatrix failed");
    assert!(!vmatrix
        .character_v_core_equipment
        .unwrap_or_default()
        .is_empty());

    let hexa = client
        .get_character_hexamatrix(&ocid, None)
        .await
        .expect("hexamatrix failed");
    assert!(!hexa
        .character_hexa_core_equipment
        .as_ref()
        .unwrap_or(&vec![])
        .is_empty());
    let _hexa_prog = hexa.remaining_materials(30);

    let hexa_stat = client
        .get_character_hexamatrix_stat(&ocid, None)
        .await
        .expect("hexamatrix-stat failed");
    assert!(!hexa_stat.active_stat_cores().is_empty());
    let _hexa_stat_prog = hexa_stat.remaining_materials(20);
    println!(
        "  HEXA stat active cores: {}, core_4 present: {}, preset_4 present: {}",
        hexa_stat.active_stat_cores().len(),
        hexa_stat.character_hexa_stat_core_4.is_some(),
        hexa_stat.preset_hexa_stat_core_4.is_some()
    );

    let other_stat = client
        .get_character_other_stat(&ocid, None)
        .await
        .expect("other-stat failed");
    let _ = other_stat.other_stat;

    let ring_exchange = client
        .get_character_ring_exchange_skill_equipment(&ocid, Some("2026-03-17"))
        .await
        .expect("ring-exchange-skill-equipment failed");
    let _ = ring_exchange.special_ring_exchange_name;

    let ring_reserve = client
        .get_character_ring_reserve_skill_equipment(&ocid, None)
        .await
        .expect("ring-reserve-skill-equipment failed");
    let _ = ring_reserve.special_ring_reserve_name;

    let dash = client
        .get_character_dashboard_by_name("온앤온")
        .await
        .expect("dashboard failed");
    assert!(
        dash.pet_equipment.is_some(),
        "pet_equipment should deserialize cleanly inside CharacterDashboard"
    );
}

#[tokio::test]
async fn test_live_union_full_endpoints_and_2026_12_artifact_presets() {
    let client = setup_client().await;

    let basic = client
        .union()
        .get_by_name("온앤온")
        .await
        .expect("union basic failed");
    assert!(basic.union_level.unwrap_or(0) > 0);

    let raider = client
        .union()
        .get_raider_by_name("온앤온")
        .await
        .expect("union raider failed");
    assert!(raider.use_preset_no.is_some());
    assert!(
        !raider
            .union_raider_stat
            .as_deref()
            .unwrap_or(&[])
            .is_empty(),
        "expected non-empty union_raider_stat"
    );
    println!(
        "  Union raider preset={:?}, raider_stats={}, blocks={}, state_stats={}, max_point={:?}",
        raider.use_preset_no,
        raider.union_raider_stat.as_deref().unwrap_or(&[]).len(),
        raider.union_block.as_deref().unwrap_or(&[]).len(),
        raider.union_state_stat.as_deref().unwrap_or(&[]).len(),
        raider.union_max_point
    );

    let artifact = client
        .union()
        .get_artifact_by_name("온앤온")
        .await
        .expect("union artifact failed");
    assert!(artifact.use_preset_no.is_some());
    assert!(artifact.union_artifact_preset_1.is_some());
    assert!(artifact.union_artifact_preset_2.is_some());
    assert!(artifact.union_artifact_preset_3.is_some());
    let active = artifact
        .active_preset(None)
        .expect("missing active artifact preset");
    let preset_stats = active.total_artifact_stats();
    println!(
        "  Union artifact use_preset_no={:?}, active preset stat categories={}",
        artifact.use_preset_no,
        preset_stats.len()
    );

    let champion = client
        .union()
        .get_champion_by_name("온앤온")
        .await
        .expect("union champion failed");
    let _ = champion.union_champion;
}

#[tokio::test]
async fn test_live_user_account_and_scheduler() {
    let client = setup_client().await;

    let user = client
        .user()
        .get_ouid()
        .await
        .unwrap_or_else(|e| panic!("ouid failed: {}", redact_account_error(&e)));
    assert!(user.ouid.is_some());

    let char_list = client
        .user()
        .get_character_list()
        .await
        .unwrap_or_else(|e| panic!("character/list failed: {}", redact_account_error(&e)));
    let highest_char = char_list
        .account_list
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .filter_map(|acc| acc.character_list.as_deref())
        .flatten()
        .max_by_key(|c| c.character_level.unwrap_or(0))
        .expect("expected at least one character in character/list");
    let own_ocid = highest_char
        .ocid
        .as_deref()
        .expect("highest-level character should include ocid");

    let ach = client
        .user()
        .get_achievement(None)
        .await
        .unwrap_or_else(|e| panic!("user/achievement failed: {}", redact_account_error(&e)));
    assert!(ach.account_list.is_some());
    if !is_ci_env() {
        println!("  User achieved count: {}", ach.total_achieved_count());
    }

    let summary = client
        .user()
        .get_account_summary(None)
        .await
        .unwrap_or_else(|e| panic!("account summary failed: {}", redact_account_error(&e)));
    assert!(summary.total_character_count() > 0);
    assert!(summary.highest_level_character().is_some());

    // Try today first, then up to 7 days ago in KST in case the character didn't log in today.
    let mut state = None;
    for days_ago in 0..=7 {
        let date_opt = if days_ago == 0 {
            None
        } else {
            Some(kst_days_ago(days_ago))
        };
        match client
            .scheduler()
            .get_character_state(own_ocid, date_opt.as_deref())
            .await
        {
            Ok(resp) => {
                state = Some(resp);
                break;
            }
            Err(e) if e.api_code() == Some("OPENAPI00004") => continue,
            Err(e) => panic!(
                "scheduler/character-state failed unexpectedly: {}",
                redact_account_error(&e)
            ),
        }
    }
    let state = state.expect("expected scheduler/character-state response within last 7 days");
    assert!(state.character_name.is_some());
    if !is_ci_env() {
        println!(
            "  Scheduler state verified: daily={}, weekly={}, boss={}",
            state.daily_contents.as_deref().unwrap_or(&[]).len(),
            state.weekly_contents.as_deref().unwrap_or(&[]).len(),
            state.boss_contents.as_deref().unwrap_or(&[]).len()
        );
    }
}

#[tokio::test]
async fn test_live_history_all_endpoints_and_streams() {
    use futures_util::StreamExt;

    let client = setup_client().await;
    let date = kst_days_ago(2);

    let sf = client
        .history()
        .get_starforce(10, date.as_str(), None)
        .await
        .unwrap_or_else(|e| panic!("history/starforce failed: {}", redact_account_error(&e)));
    assert!(sf.count.is_some());

    let pot = client
        .history()
        .get_potential(10, date.as_str(), None)
        .await
        .unwrap_or_else(|e| panic!("history/potential failed: {}", redact_account_error(&e)));
    assert!(pot.count.is_some());

    let cube = client
        .history()
        .get_cube(10, date.as_str(), None)
        .await
        .unwrap_or_else(|e| panic!("history/cube failed: {}", redact_account_error(&e)));
    assert!(cube.count.is_some());

    let soul = client
        .history()
        .get_soul_potential(10, date.as_str(), None)
        .await
        .unwrap_or_else(|e| {
            panic!(
                "history/soul-potential failed: {}",
                redact_account_error(&e)
            )
        });
    assert!(soul.count.is_some());

    let streamed: Vec<_> = client
        .history()
        .get_starforce_history_stream(10, date.as_str())
        .take(5)
        .collect()
        .await;
    assert!(
        streamed.iter().all(|r| r.is_ok()),
        "starforce history stream returned error"
    );
    if !is_ci_env() {
        println!(
            "  History counts (date={}): sf={:?}, pot={:?}, cube={:?}, soul={:?}, streamed={}",
            date,
            sf.count,
            pot.count,
            cube.count,
            soul.count,
            streamed.len()
        );
    }
}

/// Returns `None` when the character has no battle-practice record, which the API
/// reports as `OPENAPI00004`. Any other error fails the test.
async fn find_replay_id(client: &MapleStoryClient, ocid: &str) -> Option<String> {
    match client.battle_practice().get_replay_id(ocid).await {
        Ok(rep) => rep
            .replay_list
            .unwrap_or_default()
            .into_iter()
            .find_map(|item| item.replay_id),
        Err(e) if e.api_code() == Some("OPENAPI00004") => None,
        Err(e) => panic!("battle-practice/replay-id failed: {e}"),
    }
}

#[tokio::test]
async fn test_live_battle_practice_full_flow() {
    use maplestory_openapi::models::ranking::OverallRankingQuery;

    let client = setup_client().await;
    let target_ocid = client.get_ocid("온앤온").await.expect("failed to get ocid");

    let mut found_replay_id = find_replay_id(&client, &target_ocid).await;

    if found_replay_id.is_none() {
        let ranking_date = kst_days_ago(2);
        let overall = client
            .ranking()
            .get_overall(OverallRankingQuery {
                date: Some(&ranking_date),
                page: Some(1),
                ..Default::default()
            })
            .await
            .expect("overall ranking lookup failed");
        for entry in overall.ranking.unwrap_or_default() {
            let Some(name) = entry.character_name else {
                continue;
            };
            let Ok(ocid) = client.get_ocid(&name).await else {
                continue;
            };
            found_replay_id = find_replay_id(&client, &ocid).await;
            if found_replay_id.is_some() {
                break;
            }
        }
    }

    let replay_id = found_replay_id.expect("expected at least one battle-practice replay_id");

    let result = client
        .battle_practice()
        .get_result(&replay_id)
        .await
        .expect("battle-practice/result failed");
    assert!(result.total_play_time.is_some());
    assert!(result.total_damage.is_some());

    let timeline = client
        .battle_practice()
        .get_skill_timeline(&replay_id, Some(1))
        .await
        .expect("battle-practice/skill-timeline failed");
    assert_eq!(timeline.page_no, Some(1));

    let char_info = client
        .battle_practice()
        .get_character_info(&replay_id)
        .await
        .expect("battle-practice/character-info failed");
    assert!(char_info.basic_object.is_some());
    assert!(char_info.stat_object.is_some());
    assert!(char_info.pet_object.is_some());
    let skills = char_info
        .skill_object
        .and_then(|s| s.character_skill)
        .expect("missing skill_object.character_skill");
    assert!(!skills.is_empty());
    assert!(
        skills[0].skill_name.is_some(),
        "BattlePracticeSkillObject::character_skill must deserialize SkillDetail fields"
    );
    println!(
        "  BattlePractice verified: play_time={:?}ms, skills={}",
        result.total_play_time,
        skills.len()
    );
}

#[tokio::test]
async fn test_live_all_rankings_and_all_notices() {
    use maplestory_openapi::models::ranking::{
        AchievementRankingQuery, DojangRankingQuery, GuildRankingQuery, OverallRankingQuery,
        TheSeedRankingQuery, UnionRankingQuery,
    };

    let client = setup_client().await;
    let date = kst_days_ago(2);

    let overall = client
        .ranking()
        .get_overall(OverallRankingQuery {
            date: Some(&date),
            page: Some(1),
            ..Default::default()
        })
        .await
        .expect("ranking/overall failed");
    assert!(!overall.ranking.unwrap_or_default().is_empty());

    let union_r = client
        .ranking()
        .get_union(UnionRankingQuery {
            date: Some(&date),
            page: Some(1),
            ..Default::default()
        })
        .await
        .expect("ranking/union failed");
    assert!(!union_r.ranking.unwrap_or_default().is_empty());

    let guild_r = client
        .ranking()
        .get_guild(GuildRankingQuery {
            date: Some(&date),
            ranking_type: 0,
            world_name: None,
            guild_name: None,
            page: Some(1),
        })
        .await
        .expect("ranking/guild failed");
    assert!(!guild_r.ranking.unwrap_or_default().is_empty());

    let dojang_r = client
        .ranking()
        .get_dojang(DojangRankingQuery {
            date: Some(&date),
            difficulty: 1,
            world_name: None,
            class: None,
            ocid: None,
            page: Some(1),
        })
        .await
        .expect("ranking/dojang failed");
    assert!(!dojang_r.ranking.unwrap_or_default().is_empty());

    let theseed_r = client
        .ranking()
        .get_the_seed(TheSeedRankingQuery {
            date: Some(&date),
            page: Some(1),
            ..Default::default()
        })
        .await
        .expect("ranking/theseed failed");
    assert!(!theseed_r.ranking.unwrap_or_default().is_empty());

    let ach_r = client
        .ranking()
        .get_achievement(AchievementRankingQuery {
            date: Some(&date),
            page: Some(1),
            ..Default::default()
        })
        .await
        .expect("ranking/achievement failed");
    assert!(!ach_r.ranking.unwrap_or_default().is_empty());

    let notice_list = client
        .notice()
        .get_notice_list()
        .await
        .expect("notice failed");
    let nid = notice_list
        .notice
        .as_deref()
        .and_then(|l| l.first())
        .and_then(|i| i.notice_id)
        .expect("missing notice_id");
    let notice_detail = client
        .notice()
        .get_notice_detail(nid)
        .await
        .expect("notice/detail failed");
    assert!(notice_detail.title.is_some());
    assert!(notice_detail.contents.is_some());

    let upd_list = client
        .notice()
        .get_update_notice_list()
        .await
        .expect("notice-update failed");
    let upd_id = upd_list
        .update_notice
        .as_deref()
        .and_then(|l| l.first())
        .and_then(|i| i.notice_id)
        .expect("missing update notice_id");
    let upd_detail = client
        .notice()
        .get_update_notice_detail(upd_id)
        .await
        .expect("notice-update/detail failed");
    assert!(upd_detail.title.is_some());
    assert!(upd_detail.contents.is_some());

    let evt_list = client
        .notice()
        .get_event_notice_list()
        .await
        .expect("notice-event failed");
    let evt_id = evt_list
        .event_notice
        .as_deref()
        .and_then(|l| l.first())
        .and_then(|i| i.notice_id)
        .expect("missing event notice_id");
    let evt_detail = client
        .notice()
        .get_event_notice_detail(evt_id)
        .await
        .expect("notice-event/detail failed");
    assert!(evt_detail.title.is_some());
    assert!(evt_detail.contents.is_some());

    let cash_list = client
        .notice()
        .get_cashshop_notice_list()
        .await
        .expect("notice-cashshop failed");
    let cash_id = cash_list
        .cashshop_notice
        .as_deref()
        .and_then(|l| l.first())
        .and_then(|i| i.notice_id)
        .expect("missing cashshop notice_id");
    let cash_detail = client
        .notice()
        .get_cashshop_notice_detail(cash_id)
        .await
        .expect("notice-cashshop/detail failed");
    assert!(cash_detail.title.is_some());
    assert!(cash_detail.contents.is_some());
}

#[cfg(feature = "animation")]
#[tokio::test]
async fn test_live_avatar_png_gif_webp_and_spritesheet() {
    use maplestory_openapi::avatar::{
        encode_animated_gif, encode_animated_webp, encode_spritesheet, AnimationFrame,
        AnimationPreset, AvatarAction, AvatarCode, AvatarEmotion, AvatarLookQuery, WeaponMotion,
    };

    let (client, is_live) = setup_client_with_mode().await;

    let (png_bytes, gif_bytes, webp_bytes, sheet) = if is_live {
        let basic = client
            .get_character_by_name("온앤온")
            .await
            .expect("basic lookup failed");
        let img_url = basic
            .character_image
            .as_deref()
            .expect("missing character_image");
        let code = AvatarCode::from_url_or_code(img_url).expect("invalid avatar code");
        let query = AvatarLookQuery::new()
            .action(AvatarAction::Stand1)
            .emotion(AvatarEmotion::Default)
            .weapon_motion(WeaponMotion::Default)
            .size(96, 96);
        let png = client
            .avatar()
            .fetch_frame_bytes(&code, &query)
            .await
            .expect("fetch_frame_bytes failed");
        let gif = client
            .avatar()
            .render_gif_by_name("온앤온", &AnimationPreset::Blink, Some(96), Some(96))
            .await
            .expect("render_gif_by_name failed");
        let webp = client
            .avatar()
            .render_webp_by_name("온앤온", &AnimationPreset::Blink, Some(96), Some(96))
            .await
            .expect("render_webp_by_name failed");
        let sheet = client
            .avatar()
            .render_spritesheet_by_name(
                "온앤온",
                &AnimationPreset::Blink,
                Some(2),
                Some(96),
                Some(96),
            )
            .await
            .expect("render_spritesheet_by_name failed");
        (png, gif, webp, sheet)
    } else {
        let mut cursor1 = std::io::Cursor::new(Vec::new());
        let img1 = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, 255]));
        image::DynamicImage::ImageRgba8(img1)
            .write_to(&mut cursor1, image::ImageFormat::Png)
            .unwrap();
        let png1 = cursor1.into_inner();

        let mut cursor2 = std::io::Cursor::new(Vec::new());
        let img2 = image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 0, 255, 255]));
        image::DynamicImage::ImageRgba8(img2)
            .write_to(&mut cursor2, image::ImageFormat::Png)
            .unwrap();
        let png2 = cursor2.into_inner();

        let frames = vec![
            AnimationFrame::new(
                AvatarAction::Stand1,
                AvatarEmotion::Default,
                WeaponMotion::Default,
                150,
            )
            .with_image(png1.clone()),
            AnimationFrame::new(
                AvatarAction::Stand1,
                AvatarEmotion::Blink,
                WeaponMotion::Default,
                150,
            )
            .with_image(png2),
        ];
        let gif = encode_animated_gif(&[(png1.clone(), 150)]).expect("offline gif failed");
        let webp = encode_animated_webp(&frames).expect("offline webp failed");
        let sheet = encode_spritesheet(&frames, Some(2)).expect("offline spritesheet failed");
        (png1, gif, webp, sheet)
    };

    assert!(png_bytes.starts_with(&[0x89, b'P', b'N', b'G']));
    assert!(gif_bytes.starts_with(b"GIF89a") || gif_bytes.starts_with(b"GIF87a"));
    assert!(
        webp_bytes.len() >= 12 && &webp_bytes[0..4] == b"RIFF" && &webp_bytes[8..12] == b"WEBP"
    );
    assert!(sheet.image_bytes.starts_with(&[0x89, b'P', b'N', b'G']));
    assert!(sheet.atlas.frames.len() >= 2);
}

#[tokio::test]
async fn test_live_batch_fetch_and_analytics() {
    let client = setup_client().await;

    let batch = client.character().fetch_batch(["온앤온", "니니류"]).await;
    assert_eq!(batch.successful.len(), 2);
    assert!(batch.failed.is_empty());
    for profile in &batch.successful {
        assert!(profile.stat.combat_power().is_some());
    }

    let dash = client
        .get_character_dashboard_by_name("온앤온")
        .await
        .expect("dashboard failed");
    let analytics = dash.combat_analytics();
    assert!(analytics.combat_power > 0);
    assert!(analytics.effective_damage_multiplier_300() > 0.0);
}

const MEAEGI_ALL_49_JOBS: &[(&str, &str)] = &[
    ("초보자-전체 전직", "응애물개"),
    ("전사-히어로", "사랑파이브"),
    ("전사-팔라딘", "또또또"),
    ("전사-다크나이트", "하악이"),
    ("마법사-아크메이지(불,독)", "알콩달콩"),
    ("마법사-아크메이지(썬,콜)", "얘야"),
    ("마법사-비숍", "바늘쿵"),
    ("궁수-보우마스터", "투엘리"),
    ("궁수-신궁", "만금"),
    ("궁수-패스파인더", "잉엥"),
    ("도적-나이트로드", "스이"),
    ("도적-섀도어", "이슈"),
    ("도적-듀얼블레이더", "철웅"),
    ("해적-바이퍼", "개실망"),
    ("해적-캡틴", "슈리언즈"),
    ("해적-캐논마스터", "낙금"),
    ("기사단-소울마스터", "검륜"),
    ("기사단-플레임위자드", "플위"),
    ("기사단-윈드브레이커", "율별빛"),
    ("기사단-나이트워커", "양세찬"),
    ("기사단-스트라이커", "내무반"),
    ("기사단-미하일", "노비"),
    ("아란-전체 전직", "하공"),
    ("에반-전체 전직", "모니"),
    ("메르세데스-전체 전직", "메르의왕"),
    ("팬텀-전체 전직", "Makylia"),
    ("루미너스-전체 전직", "냉째"),
    ("은월-전체 전직", "Lacheln"),
    ("레지스탕스-배틀메이지", "케인WWE챔프"),
    ("레지스탕스-와일드헌터", "읽씹"),
    ("레지스탕스-메카닉", "Ensillia"),
    ("레지스탕스-데몬슬레이어", "언현"),
    ("레지스탕스-데몬어벤져", "밍울s"),
    ("레지스탕스-제논", "탱이갓제논"),
    ("레지스탕스-블래스터", "퐁당서리"),
    ("카이저-전체 전직", "테룽이"),
    ("엔젤릭버스터-전체 전직", "Cheeze"),
    ("카데나-전체 전직", "기요오"),
    ("카인-전체 전직", "인크카"),
    ("일리움-전체 전직", "띵일리띵"),
    ("아크-전체 전직", "점혈"),
    ("아델-전체 전직", "정연"),
    ("칼리-전체 전직", "쭈링"),
    ("호영-전체 전직", "라그눅"),
    ("라라-전체 전직", "와타코코"),
    ("렌-전체 전직", "물결"),
    ("초월자-제로", "경광등"),
    ("프렌즈 월드-키네시스", "Chaos"),
    ("레테-전체 전직", "무직레테"),
];

#[tokio::test]
async fn test_live_all_49_jobs_from_meaegi() {
    use futures_util::stream::{self, StreamExt};
    use maplestory_openapi::models::ranking::OverallRankingQuery;
    use maplestory_openapi::MapleStoryError;

    let (client, is_live) = setup_client_with_mode().await;
    let date = kst_days_ago(2);

    struct JobCheckStats {
        class_query: &'static str,
        prime_symbol: bool,
        hexa_stat_4: bool,
        pet_look: bool,
        dragon_eq: bool,
        mech_eq: bool,
        add_cash: bool,
    }

    let results: Vec<JobCheckStats> = stream::iter(MEAEGI_ALL_49_JOBS.iter().copied())
        .map(|(class_query, nickname)| {
            let client = &client;
            let date = &date;
            async move {
                let dash = match client.get_character_dashboard_by_name(nickname).await {
                    Ok(d) => d,
                    Err(e)
                        if matches!(e, MapleStoryError::CharacterNotFound { .. })
                            || e.api_code() == Some("OPENAPI00004") =>
                    {
                        let rk = client
                            .ranking()
                            .get_overall(OverallRankingQuery {
                                date: Some(date),
                                class: Some(class_query),
                                page: Some(1),
                                ..Default::default()
                            })
                            .await
                            .unwrap_or_else(|re| {
                                panic!("ranking fallback failed for {class_query}: {re}")
                            });
                        let fallback_name = rk
                            .ranking
                            .unwrap_or_default()
                            .into_iter()
                            .find_map(|entry| entry.character_name)
                            .unwrap_or_else(|| panic!("no ranking entry for {class_query}"));
                        client
                            .get_character_dashboard_by_name(&fallback_name)
                            .await
                            .unwrap_or_else(|de| {
                                panic!(
                                    "dashboard failed for fallback {fallback_name} ({class_query}): {de}"
                                )
                            })
                    }
                    Err(e) => {
                        panic!("dashboard failed for {nickname} ({class_query}): {e}");
                    }
                };

                for (sec, err) in &dash.errors {
                    assert!(
                        !err.message.starts_with("Failed to parse response:"),
                        "ParseError in section {sec:?} for {class_query} ({nickname}): {}",
                        err.message
                    );
                }

                assert!(
                    dash.pet_equipment.is_some(),
                    "pet_equipment missing for {class_query} ({nickname})"
                );
                assert!(
                    dash.symbols.is_some(),
                    "symbols missing for {class_query} ({nickname})"
                );
                assert!(
                    !dash.coordination.visible_items.is_empty(),
                    "visible_items empty for {class_query} ({nickname})"
                );

                if is_live && class_query != "초보자-전체 전직" {
                    assert!(
                        dash.combat_power() > 0,
                        "combat_power should be > 0 for {class_query} ({nickname})"
                    );
                    assert!(
                        dash.hexa_matrix_stat.is_some(),
                        "hexa_matrix_stat missing for {class_query} ({nickname})"
                    );
                    assert!(
                        dash.combat_analytics().combat_power > 0,
                        "analytics combat_power should be > 0 for {class_query} ({nickname})"
                    );
                }

                JobCheckStats {
                    class_query,
                    prime_symbol: dash
                        .symbols
                        .as_ref()
                        .and_then(|s| s.symbol.as_deref())
                        .unwrap_or(&[])
                        .iter()
                        .any(|s| {
                            s.symbol_authentic_spectrum
                                .as_deref()
                                .is_some_and(|sp| !sp.is_empty())
                        }),
                    hexa_stat_4: dash
                        .hexa_matrix_stat
                        .as_ref()
                        .and_then(|h| h.character_hexa_stat_core_4.as_deref())
                        .is_some_and(|c| !c.is_empty()),
                    pet_look: dash.pet_equipment.as_ref().is_some_and(|p| {
                        p.pet_1_look.is_some()
                            || p.pet_2_look.is_some()
                            || p.pet_3_look.is_some()
                    }),
                    dragon_eq: !dash
                        .item_equipment
                        .dragon_equipment
                        .as_deref()
                        .unwrap_or(&[])
                        .is_empty(),
                    mech_eq: !dash
                        .item_equipment
                        .mechanic_equipment
                        .as_deref()
                        .unwrap_or(&[])
                        .is_empty(),
                    add_cash: !dash
                        .cash_item_equipment
                        .additional_cash_item_equipment_base
                        .as_deref()
                        .unwrap_or(&[])
                        .is_empty(),
                }
            }
        })
        .buffer_unordered(6)
        .collect()
        .await;

    assert_eq!(results.len(), MEAEGI_ALL_49_JOBS.len());
    let prime_symbol = results.iter().filter(|r| r.prime_symbol).count();
    let hexa_stat_4 = results.iter().filter(|r| r.hexa_stat_4).count();
    let pet_look = results.iter().filter(|r| r.pet_look).count();
    let dragon_eq = results.iter().filter(|r| r.dragon_eq).count();
    let mech_eq = results.iter().filter(|r| r.mech_eq).count();
    let add_cash = results.iter().filter(|r| r.add_cash).count();
    let checked_names: Vec<_> = results.iter().map(|r| r.class_query).collect();
    println!(
        "  All 49 jobs verified ({}/{}): prime_symbol={prime_symbol}, hexa_stat_4={hexa_stat_4}, pet_look={pet_look}, dragon_eq={dragon_eq}, mech_eq={mech_eq}, add_cash={add_cash}",
        checked_names.len(),
        MEAEGI_ALL_49_JOBS.len()
    );
}

#[tokio::test]
async fn test_live_own_account_diverse_characters() {
    use std::collections::HashSet;

    let (client, is_live) = setup_client_with_mode().await;
    let char_list = client
        .user()
        .get_character_list()
        .await
        .unwrap_or_else(|e| panic!("character/list failed: {}", redact_account_error(&e)));

    let mut all_chars: Vec<_> = char_list
        .account_list
        .unwrap_or_default()
        .into_iter()
        .filter_map(|acc| acc.character_list)
        .flatten()
        .filter(|c| c.ocid.is_some())
        .collect();
    all_chars.sort_by_key(|c| std::cmp::Reverse(c.character_level.unwrap_or(0)));
    assert!(
        !all_chars.is_empty(),
        "expected at least one own-account character"
    );

    let mut selected = Vec::new();
    let mut seen_ocids: HashSet<String> = HashSet::new();

    // 1. Highest-level main character
    if let Some(main_char) = all_chars.first() {
        let ocid = main_char.ocid.clone().unwrap();
        seen_ocids.insert(ocid);
        selected.push(main_char.clone());
    }

    // 2. Highest-level character in Challengers / Special worlds
    for world_kw in ["챌린저스", "스페셜"] {
        if let Some(c) = all_chars.iter().find(|c| {
            c.world_name.as_deref().unwrap_or("").contains(world_kw)
                && !seen_ocids.contains(c.ocid.as_deref().unwrap_or(""))
        }) {
            seen_ocids.insert(c.ocid.clone().unwrap());
            selected.push(c.clone());
        }
    }

    // 3. Distinct special-mechanic jobs and additional distinct jobs up to 12 total
    let priority_jobs = [
        "제로",
        "엔젤릭버스터",
        "데몬어벤져",
        "제논",
        "메카닉",
        "에반",
        "렌",
        "레테",
    ];
    for wanted in priority_jobs {
        if selected.len() >= 12 {
            break;
        }
        if let Some(c) = all_chars.iter().find(|c| {
            c.character_class.as_deref() == Some(wanted)
                && !seen_ocids.contains(c.ocid.as_deref().unwrap_or(""))
        }) {
            seen_ocids.insert(c.ocid.clone().unwrap());
            selected.push(c.clone());
        }
    }
    let mut seen_classes: HashSet<String> = selected
        .iter()
        .filter_map(|c| c.character_class.clone())
        .collect();
    for c in &all_chars {
        if selected.len() >= 12 {
            break;
        }
        let ocid = c.ocid.as_deref().unwrap_or("");
        let cls = c.character_class.as_deref().unwrap_or("unknown");
        if !seen_ocids.contains(ocid) && seen_classes.insert(cls.to_string()) {
            seen_ocids.insert(ocid.to_string());
            selected.push(c.clone());
        }
    }

    let mut verified_jobs: HashSet<String> = HashSet::new();
    for (idx, c) in selected.into_iter().enumerate() {
        let slot = idx + 1;
        let ocid = c.ocid.as_deref().unwrap();
        let job = c.character_class.as_deref().unwrap_or("unknown");

        match client.get_character_basic(ocid, None).await {
            Ok(_) => {}
            Err(e) if e.api_code() == Some("OPENAPI00004") => {
                continue;
            }
            Err(e) => panic!(
                "basic failed for own-account character #{slot}: {}",
                redact_account_error(&e)
            ),
        }

        let _stat = client
            .get_character_stat(ocid, None)
            .await
            .unwrap_or_else(|e| {
                panic!(
                    "stat failed for own-account character #{slot}: {}",
                    redact_account_error(&e)
                )
            });
        let _item = client
            .get_character_item_equipment(ocid, None)
            .await
            .unwrap_or_else(|e| {
                panic!(
                    "item-equipment failed for own-account character #{slot}: {}",
                    redact_account_error(&e)
                )
            });
        let _cash = client
            .get_character_cashitem_equipment(ocid, None)
            .await
            .unwrap_or_else(|e| {
                panic!(
                    "cashitem-equipment failed for own-account character #{slot}: {}",
                    redact_account_error(&e)
                )
            });
        let _pet = client
            .get_character_pet_equipment(ocid, None)
            .await
            .unwrap_or_else(|e| {
                panic!(
                    "pet-equipment failed for own-account character #{slot}: {}",
                    redact_account_error(&e)
                )
            });
        let _sym = client
            .get_character_symbol_equipment(ocid, None)
            .await
            .unwrap_or_else(|e| {
                panic!(
                    "symbol-equipment failed for own-account character #{slot}: {}",
                    redact_account_error(&e)
                )
            });
        let _hexa_stat = client
            .get_character_hexamatrix_stat(ocid, None)
            .await
            .unwrap_or_else(|e| {
                panic!(
                    "hexamatrix-stat failed for own-account character #{slot}: {}",
                    redact_account_error(&e)
                )
            });
        let _coord = client
            .get_character_coordination(ocid, None)
            .await
            .unwrap_or_else(|e| {
                panic!(
                    "coordination failed for own-account character #{slot}: {}",
                    redact_account_error(&e)
                )
            });

        verified_jobs.insert(job.to_string());
    }

    assert!(!verified_jobs.is_empty());
    if !is_ci_env() {
        println!(
            "  Own-account diverse check verified {} distinct job categories",
            verified_jobs.len()
        );
    }
    let distinct_account_jobs: HashSet<_> = all_chars
        .iter()
        .filter_map(|c| c.character_class.as_deref())
        .collect();
    if is_live && distinct_account_jobs.len() >= 5 {
        assert!(
            verified_jobs.len() >= 5,
            "expected at least 5 distinct own-account jobs verified, got {}",
            verified_jobs.len()
        );
    }
}

#[test]
fn test_redact_account_error_strips_sensitive_identifiers() {
    use maplestory_openapi::MapleStoryError;

    let not_found = MapleStoryError::CharacterNotFound {
        name: "SECRET_CHAR_NAME".to_string(),
    };
    let rendered = redact_account_error(&not_found);
    assert_eq!(rendered, "CharacterNotFound(redacted)");
    assert!(!rendered.contains("SECRET_CHAR_NAME"));

    let parse_err = MapleStoryError::ParseError(
        "failed to parse character_name=SECRET_CHAR_NAME ocid=secret-ocid-123".to_string(),
    );
    let rendered = redact_account_error(&parse_err);
    assert_eq!(rendered, "ParseError(redacted)");
    assert!(!rendered.contains("SECRET_CHAR_NAME"));
    assert!(!rendered.contains("secret-ocid-123"));

    let api_err = MapleStoryError::ApiError {
        code: "OPENAPI00004".to_string(),
        message: "invalid ocid=secret-ocid-123 for SECRET_CHAR_NAME".to_string(),
        status: 400,
    };
    let rendered = redact_account_error(&api_err);
    assert_eq!(rendered, "ApiError(status=400, code=OPENAPI00004)");
    assert!(!rendered.contains("SECRET_CHAR_NAME"));
    assert!(!rendered.contains("secret-ocid-123"));

    let url_err = MapleStoryError::Url(
        url::Url::parse("https://example.com/?ocid=secret-ocid-123#bad")
            .err()
            .or_else(|| url::Url::parse("http://[::1").err())
            .unwrap(),
    );
    let rendered = redact_account_error(&url_err);
    assert_eq!(rendered, "UrlError(redacted)");
    assert!(!rendered.contains("secret-ocid-123"));
}

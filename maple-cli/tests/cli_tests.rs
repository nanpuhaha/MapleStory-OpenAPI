use clap::Parser;
use maple_cli::cli::{AvatarFormat, CalcCommands, Cli, Commands, StarforceArgs};
use maple_cli::client_factory::create_client;
use maple_cli::commands::calc;

#[test]
fn test_cli_parsing_char_command() {
    let args = vec!["maple", "char", "아델", "--json"];
    let cli = Cli::try_parse_from(args).expect("Failed to parse char command");

    match cli.command {
        Commands::Char(c) => {
            assert_eq!(c.name, "아델");
            assert!(c.json);
        }
        _ => panic!("Expected Commands::Char"),
    }
}

#[test]
fn test_cli_parsing_avatar_command() {
    let args = vec![
        "maple",
        "avatar",
        "히어로",
        "--action",
        "walk1",
        "--emotion",
        "wink",
        "--format",
        "webp",
        "--out",
        "hero.webp",
    ];
    let cli = Cli::try_parse_from(args).expect("Failed to parse avatar command");

    match cli.command {
        Commands::Avatar(a) => {
            assert_eq!(a.name, "히어로");
            assert_eq!(a.action, "walk1");
            assert_eq!(a.emotion, "wink");
            assert_eq!(a.format, AvatarFormat::Webp);
            assert_eq!(a.out.unwrap().to_str().unwrap(), "hero.webp");
        }
        _ => panic!("Expected Commands::Avatar"),
    }
}

#[test]
fn test_cli_parsing_compare_command() {
    let args = vec!["maple", "compare", "아델", "카인", "--json"];
    let cli = Cli::try_parse_from(args).expect("Failed to parse compare command");

    match cli.command {
        Commands::Compare(c) => {
            assert_eq!(c.name1, "아델");
            assert_eq!(c.name2, "카인");
            assert!(c.json);
        }
        _ => panic!("Expected Commands::Compare"),
    }
}

#[test]
fn test_cli_parsing_starforce_command() {
    let args = vec![
        "maple",
        "calc",
        "starforce",
        "--level",
        "200",
        "--from",
        "17",
        "--to",
        "22",
        "--starcatch",
        "--discount30",
        "--safeguard",
    ];
    let cli = Cli::try_parse_from(args).expect("Failed to parse calc starforce command");

    match cli.command {
        Commands::Calc(CalcCommands::Starforce(s)) => {
            assert_eq!(s.level, 200);
            assert_eq!(s.from, 17);
            assert_eq!(s.to, 22);
            assert!(s.starcatch);
            assert!(s.discount30);
            assert!(s.safeguard);
            assert!(!s.event1plus1);
        }
        _ => panic!("Expected Commands::Calc(CalcCommands::Starforce)"),
    }
}

#[test]
fn test_calc_starforce_execution() {
    let args = StarforceArgs {
        level: 160,
        from: 12,
        to: 17,
        starcatch: true,
        discount30: true,
        safeguard: false,
        event1plus1: false,
        json: true,
    };

    let result = calc::run_starforce(&args);
    assert!(
        result.is_ok(),
        "Starforce calculation failed: {:?}",
        result.err()
    );
}

#[test]
fn test_client_factory_missing_api_key() {
    // When no API key is provided and NEXON_API_KEY is not set or cleared
    let res = create_client(Some("   "), None, false);
    // If env is set, it might pick it up, but empty string should error if env is also empty
    if std::env::var("NEXON_API_KEY").is_err() {
        assert!(res.is_err());
        let err_msg = res.err().unwrap().to_string();
        assert!(err_msg.contains("Missing Nexon API Key"));
    }
}

#[test]
fn test_client_factory_valid_api_key_with_cache() {
    let temp_cache = std::env::temp_dir().join("maple_cli_test_cache");
    let res = create_client(Some("test_dummy_key_12345"), Some(&temp_cache), false);
    assert!(res.is_ok());
    let client = res.unwrap();
    assert_eq!(client.max_retries(), 3);
}

async fn spawn_cli_mock_server() -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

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

                let body = if path.starts_with("/maplestory/v1/id") {
                    if path.contains("%EC%95%84%EB%8D%B8") || path.contains("아델") {
                        r#"{"ocid": "ocid-adel"}"#
                    } else {
                        r#"{"ocid": "ocid-bishop"}"#
                    }
                } else if path.starts_with("/maplestory/v1/character/basic") {
                    if path.contains("ocid-adel") {
                        r#"{"character_name": "아델", "world_name": "스카니아", "character_class": "아델", "character_level": 285, "character_guild_name": "길드A"}"#
                    } else {
                        r#"{"character_name": "비숍", "world_name": "스카니아", "character_class": "비숍", "character_level": 280, "character_guild_name": "길드B"}"#
                    }
                } else if path.starts_with("/maplestory/v1/character/stat") {
                    if path.contains("ocid-adel") {
                        r#"{"character_class": "아델", "final_stat": [{"stat_name": "전투력", "stat_value": "200000000"}, {"stat_name": "보스 몬스터 데미지", "stat_value": "400"}, {"stat_name": "방어율 무시", "stat_value": "96"}]}"#
                    } else {
                        r#"{"character_class": "비숍", "final_stat": [{"stat_name": "전투력", "stat_value": "150000000"}, {"stat_name": "보스 몬스터 데미지", "stat_value": "350"}, {"stat_name": "방어율 무시", "stat_value": "94"}]}"#
                    }
                } else if path.starts_with("/maplestory/v1/character/item-equipment") {
                    r#"{"item_equipment": [{"item_equipment_part": "무기", "item_equipment_slot": "무기", "item_name": "제네시스 튜너", "starforce": "22"}]}"#
                } else if path.starts_with("/maplestory/v1/character/symbol-equipment") {
                    r#"{"symbol": [{"symbol_name": "아케인심볼 : 소멸의 여로", "symbol_force": "1320"}, {"symbol_name": "어센틱심볼 : 세르니움", "symbol_force": "660"}]}"#
                } else if path.starts_with("/maplestory/v1/character/hexamatrix-stat") {
                    r#"{"character_hexa_stat_core": []}"#
                } else if path.starts_with("/maplestory/v1/character/hexamatrix") {
                    r#"{"character_hexa_core_equipment": [{"hexa_core_name": "마에스트로", "hexa_core_level": 30, "hexa_core_type": "스킬 코어"}]}"#
                } else if path.starts_with("/maplestory/v1/user/union") {
                    r#"{"union_level": 9000, "union_grade": "그랜드 마스터 유니온 3"}"#
                } else {
                    r#"{}"#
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

#[tokio::test]
async fn test_cli_char_and_compare_execution_against_mock() {
    use maple_cli::cli::{CharArgs, CompareArgs};
    use maple_cli::commands::{char as char_cmd, compare};
    use maplestory_openapi::MapleStoryClient;

    let base_url = spawn_cli_mock_server().await;
    let client = MapleStoryClient::builder()
        .api_key("mock_key")
        .base_url(base_url)
        .build()
        .unwrap();

    char_cmd::run(
        &client,
        &CharArgs {
            name: "아델".to_string(),
            json: true,
        },
    )
    .await
    .expect("char --json failed");

    char_cmd::run(
        &client,
        &CharArgs {
            name: "아델".to_string(),
            json: false,
        },
    )
    .await
    .expect("char text output failed");

    compare::run(
        &client,
        &CompareArgs {
            name1: "아델".to_string(),
            name2: "비숍".to_string(),
            json: true,
        },
    )
    .await
    .expect("compare --json failed");
}

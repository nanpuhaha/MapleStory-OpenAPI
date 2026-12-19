# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-19

> **Nexon MapleStory OpenAPI Spec Reference:** `2026-12-17`

### Added
- **2026-12-17 OpenAPI 스펙 모델 및 헬퍼 지원**:
  - **심볼 장비 (`SymbolEquipmentDetail`)**: 프라임 어센틱 심볼용 `symbol_authentic_spectrum` (`SymbolAuthenticSpectrum`) 필드 추가.
  - **펫 장비 (`CharacterPetEquipment`)**: 월드 링크 펫(`world_link_pet_1~3_*`, `world_link_pet_equipment_preset` / `WorldLinkPetEquipmentPreset`, `world_link_petite_luna_pet_skill`), 펫 외형 슬롯(`pet_look_slot_activate_flag`, `pet_look_apply_flag`, `pet_1~3_look` / `PetLookInfo`), `pet_activate_flag` 유형 `"2"`(월드 링크 펫) 지원 추가.
  - **HEXA 매트릭스 스탯 (`CharacterHexaMatrixStat`)**: `character_hexa_stat_core_4`, `preset_hexa_stat_core_4` 필드 추가 및 `active_stat_cores()`, `main_stat_level()`, `additional_stat_levels()`, `remaining_materials()` 헬퍼를 4번 슬롯(`1..=4`)까지 확장.
  - **유니온 아티팩트 (`UserUnionArtifact`)**: `use_preset_no` 및 `union_artifact_preset_1~3` (`UnionArtifactPreset`, `UnionArtifactPresetCrystal`), `UserUnionArtifact::active_preset()`, `UnionArtifactPreset::total_artifact_stats(_typed)()` 추가.
  - **연무장 (`BattlePracticePetObject`, `BattlePracticeHexaMatrixStatObject`)**: 월드 링크 펫(`world_link_pet_1~3_*`, `world_link_petite_luna_pet_skill`) 및 `character_hexa_stat_core_4` 추가.
- **2026-10-22 OpenAPI 스펙 모델 지원**:
  - **캐시 장비 (`CharacterCashItemEquipment`, `BattlePracticeCashItemObject`)**: 월드 공유 마스터라벨(`world_share_master_label_activate_flag`, `world_share_master_label_base`) 추가.
  - **소울 잠재능력 히스토리 (`SoulPotentialHistoryEntry`)**: `miracle_time_flag` 추가.
- **자동화 및 릴리즈 인프라**:
  - OpenAPI 스펙 주간 자동 점검/동기화 스크립트(`scripts/update_openapi_specs.py`) 및 워크플로우(`.github/workflows/update-openapi.yml`) 추가.
  - `v*` 태그 및 `workflow_dispatch` 기반 멀티플랫폼 빌드 및 OIDC Trusted Publishing 릴리즈 워크플로우(`.github/workflows/build.yml`) 정비 (crates.io, PyPI manylinux/macOS/Windows, npm provenance, NuGet native runtimes, GitHub Release 자동 생성).

### Changed
- **NuGet 패키지 ID 변경**: 기존 `MapleStory.OpenAPI` 패키지와의 ID 충돌을 피하기 위해 `MapleStory.OpenAPI.Rust`로 변경.
- **Breaking (0.x Minor)**: `CashItemEquipmentDetail`의 `cash_item_coloring_prism_flag` → `coloring_prism_flag`, `cash_item_effect_prism_flag` → `effect_prism_flag`로 필드명 정리 (기존 필드명은 `#[serde(alias)]`로 역직렬화 호환 유지).
- **Breaking (0.x Minor)**: 여러 공개 응답 구조체(`SymbolEquipmentDetail`, `CharacterPetEquipment`, `CharacterHexaMatrixStat`, `UserUnionArtifact`, `BattlePracticePetObject`, `BattlePracticeHexaMatrixStatObject`, `CharacterCashItemEquipment`, `BattlePracticeCashItemObject`, `SoulPotentialHistoryEntry`)에 신규 스펙 필드 추가.
- `maple-cli` CLI 버전 표시가 `maple-cli/Cargo.toml` 패키지 버전을 자동으로 따르도록 개선.

### Deprecated
- 2026-12-17 점검 이후 넥슨 OpenAPI에서 `null`로 반환되는 아티팩트 항목(`UserUnion::union_artifact_point`, `UnionArtifactCrystal::validity_flag`, `UnionArtifactCrystal::date_expire`)에 `#[deprecated]` 표시 추가.

### Fixed
- `BattlePracticeHexaMatrixStatObject::character_hexa_stat_core_1`에 `#[serde(alias = "character_hexa_stat_core")]`를 추가해 실제 API 응답 키와 호환되도록 수정.
- `maplestory-openapi/Cargo.toml`의 crates.io 카테고리 슬러그를 `asynchronous`로 수정.

## [0.1.0] - 2026-10-30

### Added
- NEXON MapleStory OpenAPI 25개 엔드포인트를 포괄하는 Rust 비동기 SDK(`maplestory-openapi`) 최초 릴리즈 (crates.io, PyPI 배포).
- 캐릭터/길드/유니온/랭킹/히스토리/공지/스케줄러/연무장 도메인 모델, 코디 레이어 합성기(`EquipLayerResolver`), 스타포스/큐브/HEXA 계산기, 아바타 GIF/WebP/스프라이트시트 렌더러 제공.
- `maple-cli` 터미널 유틸리티 및 C / Python / Node.js / WASM / .NET / Go / Mobile 바인딩 제공.

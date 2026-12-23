# 기존 차트 종류 변환 구현과 한컴 호환성 검증

Issue: #10687

2026-12-23 · [하위 이슈 #10687](https://github.com/edwardkim/rhwp/issues/10687) · [상위 이슈 #3683](https://github.com/edwardkim/rhwp/issues/3683) · [수행 계획](../plans/task_m100_10687.md) · [구현 계획](../plans/task_m100_10687_impl.md)

## 사용 방법과 지원 범위

Studio에서 기존 차트를 두 번 클릭하고 **차트 데이터 편집 → 차트 종류**에서 묶은 세로 막대형, 묶은 가로 막대형, 꺾은선형을 선택한다. 값과 종류를 함께 바꿀 수 있고 한 번의 실행 취소로 둘 다 돌아온다. 지원할 수 없는 차트는 종류 선택란을 표시하지 않는다. 기존 데이터 편집의 허용 범위는 유지한다.

[한국어 화면](../working/assets/issue10687/studio-merged-ko.png) · [영어 화면](../working/assets/issue10687/studio-merged-en.png) · [한컴 데이터 편집창](../working/assets/issue10687/hancom-data-editor.png)

- [한컴에서 직접 변환](../working/task_m100_10687_stage1.md)한 결과를 기준으로 6방향을 구현했다. [기존 API](../working/task_m100_10687_stage2.md)에 선택 필드 두 개를 추가했다. 조회 시 `convertibleType`이 있으면 저장 시 `targetType`을 보낼 수 있다. 내부 값은 `column`, `bar`, `line`이다.
- 같은 데이터를 담은 OLE와 차트 파트를 개별 검사하고, 변경한 XML을 다시 읽어 일치하는 경우에만 반영한다. 복사한 차트는 원본에서 분리한다. [표식 처리](../working/task_m100_10687_stage3.md)는 계열이 명시한 표식 없음을 꺾은선과 범례에 똑같이 반영한다.
- [편집창](../working/task_m100_10687_stage4.md)은 취소·무변경을 이력에 남기지 않으며 대화 중 대상이 바뀌면 덮어쓰지 않는다. [제한 사항](../working/task_m100_10687_stage6.md)에는 누적·3차원·복합 차트와 변환 시 잃을 수 있는 사용자 지정 서식이 포함된다. 차트 신규 생성은 제외했다. OLE 미리보기만 읽는 타사 프로그램은 확인하지 않았다.

## 실제 저장 결과

| 검증 | 결과 |
| --- | --- |
| [한컴 2020 직접 변환 및 동일 종류 저장](../working/assets/issue10687/hancom-print.tsv) | 변환 12개와 대조 6개의 종류 및 한 쪽 인쇄 확인 |
| [rhwp 저장본의 한컴 재인쇄](../working/assets/issue10687/hancom-roundtrip.tsv) | 같은 형식으로 두 차례 저장과 양방향 교차 저장 36건 모두 한컴 직접 변환과 144 dpi RGB 차이 0픽셀 |
| [한컴의 재편집](../working/assets/issue10687/hancom-reedit.tsv) | 12건에서 변경한 첫 값 7.25, 계열 3개, 값 12개 유지 |
| [저장 표현과 브라우저 대조](../working/task_m100_10687_stage5.md) | XML 48개에서 수식과 축 참조 보존. 양 형식과 두 번의 저장을 조합한 브라우저 48건 통과 |
| [공개 차트 전체 조사](../working/task_m100_10687_stage6.md) | 56개 중 8개에 종류 선택 제공. 종류만 바꾼 뒤 재열기 64건과 미지원 요청 거부 288건 확인 |

## 빌드와 회귀 검사

브랜치는 `task/10687-chart-type-conversion`이다. 최초 기준 `44ca27a941`에 제품 변경 `157fb6334c`, `79618fb69d`, `518532e2ca`를 적용했다. 이후 [표시 언어 변경](../working/task_m100_10687_stage8.md)을 반영해 최종 비교 기준은 `upstream/devel`의 `0f0eeca90fdb6a8a8c227652cffaa60c79a7e958`, 병합 검증 소스는 `8b480e06c4`다. 해당 기준 갱신에서 Rust 제품 코드와 검사·글꼴·정본은 변하지 않았다.

| 검사 | 결과 |
| --- | --- |
| Rust 전체 회귀 | `cargo nextest run --locked --cargo-profile release-test --tests`로 15,925건 통과, 실패 0건, 건너뜀 43건. 새 검사 5건은 `regression_suite_023`에서 통과 |
| Native Skia | [라이브러리와 CI 모듈별 실행 건수](assets/issue10687/skia.tsv) 참조. 라이브러리 4,038건과 21개 모듈 221건으로 총 4,259건 통과, 무시 11건 |
| 코드 검사 | Rust fmt, Clippy 기본·WASM 라이브러리·workspace 전체 대상 경고 오류 처리, workspace 빌드와 Rust 검사 목록 확인 통과 |
| Studio | 타입 검사, 3,054건 통과, 배포 빌드, 한·영 화면의 차트 조작과 반복 저장, 기존 차트 편집 및 언어 전환 E2E 통과 |
| 문서 검사 | 변경 문서 내부 상대 링크와 Git 공백 검사 통과. 전체 메타데이터 검사에서 기존 누락 48건이 동일하게 보고됨 |

Rust 1.93.1, wasm-pack 0.15.2, Node 24.15.0, Chrome for Testing 159.0.8154.59를 사용했다. nextest는 0.9.137로 권장 버전 0.9.140 안내가 있었고, 실행 시간 관측 프로필의 `report-skipped` 설정에 경고가 있었다. 실제 실행은 기본 프로필이다. Rust 회귀와 Native Skia는 저장소의 공개 글꼴 5개만 노출한 환경에서 실행했다.

| 측정 산출물 | SHA-256 |
| --- | --- |
| Native Skia | `712dc96f60e30ec9ad8cd0b421927f7e89fe3736d81fd2e3676dca7b178a6099` |
| 브라우저용 최적화 WASM | `3b69857b65c00133f6dd976492eda4a5f647d644ee4bd835e7095ddbe644fa0a` |
| 브라우저용 JS | `c933b48a4d48d422388873e349fea34c64889f9d3671495afe5ebf0792526184` |

## 제출 판정

**로컬 구현을 마쳤고 PR 제출은 보류한다.** 한컴에서 다시 인쇄했을 때의 보존 여부와 rhwp 자체 렌더링의 정확도를 구분했다.

1. [원본과 변환본의 전쪽 비교](../working/task_m100_10687_stage5.md)에서 변환본 12개가 각 목표 종류의 원본과 같은 점수와 PNG를 보였다. 한컴 인쇄 대비 일반 꺾은선은 Native 97.85%, WASM 97.99%다. 표식이 있는 원본 대조군의 최저는 96.70%, 96.89%다. [제출 기준](../manual/verification/visual_verification_governance.md) 98%에 미달한다. 가로축 레이블 배치와 그래프 폭을 공통 축 계산 경로에서, 표식 크기를 계열 설정과 그래프·범례에서 대조해야 한다. 표식 없음 보정은 유지한다.
2. [보호 문서 측정](../working/task_m100_10687_stage7.md) 5,264행에서 23종 4,046행 중 235행이 하한보다 낮다. 별도 대체 글꼴을 사용한 농업직업교육 보고서 진단 1,218행 중 406행도 하한 미달이다. [해당 차트 유무](../working/assets/issue10687/chart-census.tsv)는 확인했으나 같은 환경에서 최신 기준 소스를 다시 빌드한 대조는 남아 있다. 이번 변경의 회귀로 확정하거나 과거 차이로 일괄 수용하지 않는다.
3. 정본과 허용 글꼴 목록을 변경하지 않았다. 상위 이슈와 [B2 후속 #5447](https://github.com/edwardkim/rhwp/issues/5447)의 별도 범위를 유지한다. 로컬 구현 승인에 따라 이번 단계에서 push, PR 생성, 이슈 댓글·종료를 수행하지 않았다.

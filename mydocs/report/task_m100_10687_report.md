# 기존 차트 종류 변환 구현과 한컴 호환성 검증

Issue: #10687

2026-12-23 · [하위 이슈 #10687](https://github.com/edwardkim/rhwp/issues/10687) · [상위 이슈 #3683](https://github.com/edwardkim/rhwp/issues/3683) · [수행 계획](../plans/task_m100_10687.md) · [구현 계획](../plans/task_m100_10687_impl.md)

## 사용 방법과 지원 범위

Studio에서 기존 차트를 두 번 클릭하고 **차트 데이터 편집 → 차트 종류**에서 묶은 세로 막대형, 묶은 가로 막대형, 꺾은선형을 선택한다. 값과 종류를 함께 바꿀 수 있고 한 번의 실행 취소로 둘 다 돌아온다. 지원할 수 없는 차트는 종류 선택란을 표시하지 않는다. 기존 데이터 편집의 허용 범위는 유지한다.

[한국어 화면](../working/assets/issue10687/studio-merged-ko.png) · [영어 화면](../working/assets/issue10687/submission/images/studio-10711-en.png) · [한컴 데이터 편집창](../working/assets/issue10687/hancom-data-editor.png)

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

브랜치는 `task/10687-chart-type-conversion`이다. 최초 기준 `44ca27a941`에 제품 변경 `157fb6334c`, `79618fb69d`, `518532e2ca`를 적용했다. [표시 언어 변경](../working/task_m100_10687_stage8.md) 이후 #10690·#10706·#10711과 CI 빌드 재사용 변경 #10714를 반영했다. 최종 비교 기준은 `upstream/devel`의 `0d63fd44d16d7977f59ab03b18a85774f50af4d9`이며, [통합 검증 소스](../working/task_m100_10687_stage9.md)는 `61afe4dcf2`다. 기준 갱신에서 Rust 제품 코드·회귀 검사·글꼴·정본은 바뀌지 않았다. #10714 반영 뒤 Python 142건과 Node 221건을 통과했다.

| 검사 | 결과 |
| --- | --- |
| Rust 전체 회귀 | `cargo nextest run --locked --cargo-profile release-test --tests`로 15,925건 통과, 실패 0건, 건너뜀 43건. 새 검사 5건은 `regression_suite_023`에서 통과 |
| Native Skia | [라이브러리와 CI 모듈별 실행 건수](assets/issue10687/skia.tsv) 참조. 라이브러리 4,038건과 21개 모듈 221건으로 총 4,259건 통과, 무시 11건 |
| 코드 검사 | Rust fmt, Clippy 기본·WASM 라이브러리·workspace 전체 대상 경고 오류 처리, workspace 빌드와 Rust 검사 목록 확인 통과 |
| Studio | 타입 검사, 3,057건 통과, 배포 빌드, 한·영 화면의 차트 조작과 반복 저장, 같은 문서에서 언어 변경 후 실행 취소 등 Chrome 14개 시나리오 통과 |
| 문서 검사 | 변경 문서 내부 상대 링크와 Git 공백 검사 통과. 전체 메타데이터 검사에서 기존 누락 48건이 동일하게 보고됨 |

Rust 1.93.1, wasm-pack 0.15.2, Node 24.15.0, Chrome for Testing 159.0.8154.59를 사용했다. nextest는 0.9.137로 권장 버전 0.9.140 안내가 있었고, 실행 시간 관측 프로필의 `report-skipped` 설정에 경고가 있었다. 실제 실행은 기본 프로필이다. Rust 회귀와 Native Skia는 저장소의 공개 글꼴 5개만 노출한 환경에서 실행했다.

| 측정 산출물 | SHA-256 |
| --- | --- |
| Native Skia | `712dc96f60e30ec9ad8cd0b421927f7e89fe3736d81fd2e3676dca7b178a6099` |
| 브라우저용 최적화 WASM | `3b69857b65c00133f6dd976492eda4a5f647d644ee4bd835e7095ddbe644fa0a` |
| 브라우저용 JS | `c933b48a4d48d422388873e349fea34c64889f9d3671495afe5ebf0792526184` |

## 제출 판정

[제출 전 기준판 대조](../working/task_m100_10687_stage9.md)를 완료했다. 작업지시자는 이번 제출에서 다음 두 가지 기존 차이에 한해 수용했다. 정본과 글꼴 허용 목록은 유지한다.

1. [차트 비교](../working/assets/issue10687/submission/chart-check.tsv)에서 모든 변환본이 같은 형식의 목표 종류 원본과 점수와 PNG가 같다. 한컴 인쇄 대비 일반 꺾은선은 Native 97.85%·WASM 97.99%, 표식 대조군의 최저는 96.70%·96.89%다. 가로축 레이블 위치, 그래프 폭과 표식 크기에 기존 차이가 남는다. 같은 꺾은선 변환본을 기준판으로 열었을 때보다 점수는 각각 0.05%p·0.08%p 낮아졌으며, [달라진 픽셀](../working/assets/issue10687/submission/marker-delta.tsv)은 잘못 표시됐던 그래프 표식 12개와 범례 기호 3개 영역에 한정됐다.
2. [정본 보호 24종 대조](../working/assets/issue10687/submission/page-check.tsv)에서 기준과 후보의 Native·WASM 각 2,632쪽이 같은 점수와 PNG를 보였다. 기존 하한 미달은 Native 431쪽·WASM 210쪽이다. 여기에는 대체 글꼴을 쓴 농업직업교육 보고서의 기존 미달 406쪽도 포함된다. 새 하락 또는 누락은 0건이다.

범위는 기존 차트의 종류 변환(B3)이다. 상위 이슈 #3683과 [B2 후속 #5447](https://github.com/edwardkim/rhwp/issues/5447)은 별도로 추적한다.

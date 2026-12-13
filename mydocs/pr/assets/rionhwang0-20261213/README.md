# RionHwang0 님의 문단 번호·수식 PR 검증

2026-12-13 KST. [#10241](../../archives/pr_10241_review.md) · [#10244](../../archives/pr_10244_review.md) · [#10245](../../archives/pr_10245_review.md)

[메인테이너 보완 후 통합 검증](maintainer-review.md)에 최종 비교와 수용 범위을 기록했다. 아래는 원 기여의 접수 당시 기록이다.

## 검토 대상

세 PR이 각각 바꾸는 제품 파일과 검사 파일이 다르다. 원 커밋을 보존한 순차 병합으로 충돌 없이 비교했다. 세 건의 기능 판정은 독립적이다. #10244의 두 줄 기호는 #10245의 괄호 표본에 없고 #10241의 번호 정의는 두 수식 표본에서 사용하지 않는다.

| 순서 | 원 커밋 | 로컬 병합 후 |
| --- | --- | --- |
| 1 | `cc0a99630bf0db26dc1cc8fca4bb0340e499609e` | `8c21784621f5d3fe2ffc773f3fbad4bff89e9fe4` |
| 2 | `d1d80e919f7ff4813c27ee573d778a00b93f5d22` | `3b53dc7db47520ec6edbe29aaf086d9196122bda` |
| 3 | `291464082f1a1e2f9b64534ff3c5f34dc92f8af6` | `acd74a23d599bd0661fbc7da945477e121050f48` |

기여 시점의 공통 기준은 `73ccd52b82`였다. 이후 #10250과 검토 기록이 반영된 `46e99245f7e81b4b7aa80eef4c7185dd0947d545`에서 비교했다. 이 검토는 원 커밋을 다시 쓰지 않았다. 검증 트리는 `353962ae0bf7d85e073ecbff2d7c8b4d327cbc9c`이며 기준판 대비 제품 세 파일과 회귀 세 파일만 달랐다. 별도 리베이스와 표 분할·이어받기 변경은 없다. #10250의 전체 검사를 다시 수행한 것으로 집계하지 않았다.

## 입력과 독립 기준

- [입력과 PDF](inputs.tsv)에 한 쪽짜리 문서 20종의 SHA-256, 한컴 인쇄 작업과 제품 버전을 기록했다. 로컬 작업 경로는 기본 저장소의 `output/pr-review/rionhwang0-20261213/`이다. `numbering-probe/`에는 번호 표본, `samples/`에는 수식 HWPX 및 변환본, `print/`에는 한컴에서 저장한 HWP와 Hancom PDF 인쇄본 및 영수증이 있다. 검토용 합성 문서와 인쇄본은 제품·정식 회귀 입력으로 등록하지 않았다. [한컴 2020·2024 및 저장본 대조](hancom.tsv)는 같은 문서의 96dpi RGB 픽셀을 비교했다. 원본이 다른 문서끼리는 비교하지 않았다.
- 번호 표본은 공개 `samples/issue8596/policy_committee_agenda.hwp`의 5.0.2.4 구조를 사용했다. 7수준 배열이 없는 번호의 시작값만 0·1·26으로 두고 1수준에서 세 문장과 빈 문단을 배치했다. 5.0.2.2 대조본은 `samples/issue8639/sign_board_register_card.hwp`의 시작값을 26으로 설정했다. 5.0.3.2의 명시적 배열을 사용한 저장 전용 표본에는 `samples/143E433F503322BD33.hwp`의 번호 정의를 썼다. [HWPX 변환 후 재인쇄](converted.tsv)의 원본은 5.0.2.4의 시작값 26 문서다.
- [#10147](https://github.com/edwardkim/rhwp/issues/10147)과 [#10149](https://github.com/edwardkim/rhwp/issues/10149)의 공개 XML에서 수식 HWPX를 구성했다. `repro_`는 이슈 식이며 `-none`은 테두리를 명시적으로 껐다. 원 표본의 빈 테두리 정의에서 [한컴만 사각형을 그린다](repro_sup_paren_gap-comparison.png). `-hwp-none`은 같은 대조본을 한컴 2020에서 HWP로 저장한 후 다시 인쇄했다. 한컴의 원본·재인쇄 쌍은 모두 같았다. 여러 줄의 HWP에서는 rhwp 두 빌드의 문단 간격이 좁아진다. 한 줄 대조본으로 세로 오차와 수식 내부의 좌우 간격을 분리했다.
- [상대 원점](origins.tsv)은 각 수식의 첫 글자 원점을 0으로 했다. 한컴은 PDF의 글자 원점, rhwp는 `export-svg --compat 2022 --profile print`의 수식 내부 좌표를 pt로 환산했다. 글리프의 잉크 끝 간격과 구별한다. M04는 `x ^ {2} (`를 다섯 번 두고 `x - 4` 뒤에 괄호를 다섯 번 닫았다. M08은 아래첨자 i, M10은 첨자 없는 대조군이다.

## 실행과 판정

- Linux x86_64, Rust 1.93.1. [두 빌드의 SHA-256과 Chrome 버전](builds.tsv). `scripts/review_base_tools.py --profile release-test --features native-skia`로 빌드했다. Native 사전 검사용 바이너리와 최종 바이너리가 바이트 단위로 일치했다. WASM은 release 표준 웹 패키지로 최적화했다.
- 최소 글꼴 환경에는 NotoSansKR ExtraLight·Regular, NotoSansSymbols2 Regular, RHWPOldHangul Regular, RHWPPublicBatang Regular만 노출했다. 원 PR별 두 검사와 제출자가 표본 누락을 보고한 기존 수식 3개를 직접 실행해 9개가 통과했다. 같은 소스를 대상으로 `node scripts/rust-test-suite-manifest.mjs --prepare`와 `--check`를 실행한 뒤 자동 배정된 5개 suite에서 `cargo nextest run --locked --cargo-profile release-test --features native-skia`로 집중 검사 [11개](nextest.tsv)를 통과했다. 앞선 9개가 포함되므로 합산하지 않았다.
- `scripts/visual_sweep.py --silhouette-only --dpi 96 --compat 2022`에 입력·독립 PDF·해당 빌드와 [명시적 글꼴](fonts.tsv)을 전달했다. 수식은 HYHWPEQ.TTF 1.13을 사용했다. 같은 조건으로 Native Skia PNG와 Chrome WASM Canvas2D 출력을 구해 [40행 대조표](comparison.tsv)의 점수와 PNG 해시를 확인했다. 각 문서에서 양쪽 쪽수가 한 쪽인지, 두 빌드의 입력·PDF·공급 순서와 렌더러가 맞는지도 확인했다. 90% 미만은 재검토 대상이다. 2%p 초과 하락 건수는 별도 집계다. 확대 판독과 실제 편집 오류도 판정에 포함했다.

| 표본 | Native 리뷰 · 오버레이 | WASM 리뷰 · 오버레이 |
| --- | --- | --- |
| 시작 번호 | [비교](numbering-5024-start-26-native/review_001.png) · [중첩](numbering-5024-start-26-native/overlay_001.png) | [비교](numbering-5024-start-26-wasm/review_001.png) · [중첩](numbering-5024-start-26-wasm/overlay_001.png) |
| 이중 세로선 | [비교](vert-pair-none-native/review_001.png) · [중첩](vert-pair-none-native/overlay_001.png) | [비교](vert-pair-none-wasm/review_001.png) · [중첩](vert-pair-none-wasm/overlay_001.png) |
| 위첨자 뒤 괄호 | [비교](paren-five-none-native/review_001.png) · [중첩](paren-five-none-native/overlay_001.png) | [비교](paren-five-none-wasm/review_001.png) · [중첩](paren-five-none-wasm/overlay_001.png) |

기준을 밑도는 기존 조판 차이와 재현한 오류를 구분했다. 첫 기여 검토 단계에서 재현한 결함 때문에 세 건을 보류했다. 원 제출본에서 전체 Rust 회귀·Clippy·Native Skia 전체 검사·편람 383쪽과 정본 보호 전쪽 통과를 확인한 것은 아니다. 수정한 소스에서 해당 검증을 진행한다. 통합 담당자의 정본 보호 검증은 기여자에게 요구하지 않는다. 농업직업교육 보고서의 지정 MG.TTF 해시는 현재 검증 환경에 없으며 다른 PR의 예외를 적용하지 않았다.

[Chrome 기준판](base-chrome.tsv)과 [Chrome 검증본](candidate-chrome.tsv)은 세 개 입력의 두 번째 문단에 1·9·26을 각각 지정한 뒤 변경 직후와 HWP·HWPX 재열기 직후의 번호를 검사한 결과다. 첫 번호가 26인 구버전 HWP의 후보는 다시 1부터 시작하면 26, 9부터 시작하면 34, 26부터 시작하면 51을 표시했다. 첫 번호가 1인 대조군은 지정한 값을 표시했다.

Nextest 0.9.137에서 필터 `test(/issue_10073_|issue_10147_|issue_10149_|verified_legacy_equation_character_plane|issue_1392_shape_comment_roundtrip/)`를 사용했다. 실행한 5개 바이너리에서 1,994개 검사는 필터 범위 밖이었다. 권장 버전 0.9.140에 대한 경고가 있었으며 추적용 프로필의 JUnit 옵션은 기본 프로필의 이번 판정에 사용하지 않았다.

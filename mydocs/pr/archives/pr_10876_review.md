# PR #10876 리뷰 — 다음 쪽 첫 줄에 놓일 제목 띠의 이월

## 최종 판정

**메인터너 보정 후 수용 가능 — #10874 해결 범위의 로컬 검증 완료.**

제목을 다음 본문과 함께 넘기는 원 변경을 반영했다. 두 인쇄본의 목차, 각주 앞 간격, 제목 기호와 서명선의 잔여 차이를 함께 보정했다. 한컴 2020과 2024 인쇄본은 쪽별 글자 배치가 달라 인쇄본별로 비교했다.

원 head `b1bfebdaf0efe66541bb994083764b156cd20cb9`, 통합 검증 코드 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`. 메인터너 jangster77의 주요 보정은 `2576bd4815`, `fbdb3bf716`, `4ca53233cc`, `a8be558594`, `d69464ad48`이다.

병합 직전에 원 PR의 변경 여부와 통합 PR 최신 head CI 및 병합 가능 여부를 재확인한다.

## 접수 정보

리뷰 요청, mergeable과 CI는 문서 작성 당시의 조회 결과다. 병합 전 원 head와 통합 PR의 최신 CI, 병합 가능 여부 및 승인 범위를 다시 확인한다.

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10876](https://github.com/edwardkim/rhwp/pull/10876) / planet6897 |
| 관련 이슈 | [#10874](https://github.com/edwardkim/rhwp/issues/10874) 해결 대상 |
| 원 PR base·최초 비교 기준 | devel `87049403ba32bc0957f747955f3feed39730cb74` |
| 원 head | `b1bfebdaf0efe66541bb994083764b156cd20cb9` |
| reviewer·접수 상태 | jangster77, OPEN, 일반 PR. 조회 시 `MERGEABLE` |
| 원 PR CI | [원 head 검사](https://github.com/edwardkim/rhwp/pull/10876/checks) 조회 시 SUCCESS 31, SKIPPED 8, NEUTRAL 1 |
| 최초 체리픽 | `7ac5d9ad7284984e2161711ee87c2ce1ada627b8` |
| 리베이스 후 체리픽 | `d08b32e75f69510d0033b7a42d9461b35312d4c3` |
| 해당 체리픽 변경량 | 14개 파일, 251줄 추가, 1줄 삭제 |
| 리베이스 기준 | `55b98d26fb3a56e394f838d21b570ae1662c2e66` |
| 통합 검증 후보 | `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148` |
| 리베이스 전후 후보 | `28faec09aa285e5d8cbb4d252617e9ee53d2d0ca` → `fbdb3bf7160614e0cb4cd3d185961544f78afe12` |
| 중간 검증 후보 r10 | `4d6140bcb92d503ec9f2475d72f32b324d65212c` |

`review/integration-20261226-selection-table`에서 #10838·#10870·#10871·#10873·#10875·#10876 순으로 반영했다.
원 PR은 단독 적용 가능했다. 리베이스한 17개 커밋은 충돌 없이 적용됐고 결과 트리는 병합 시뮬레이션과 같았다.
목차 마침표의 폭을 바꾸면 #10870의 제목 번호에도 영향을 줄 수 있어 두 문서를 함께 확인했다.

## 원 PR의 변경과 검토 범위

국민권익위원회 「문화재 보존·관리업무의 주요 문제점 개선방안」에서 문단 238은 글자처럼 취급하는 위아래 배치 도형 두 개로 만든 제목 띠다.
본문 높이는 876.9px인데 제목을 23쪽에 놓으면 아래끝이 899.9px가 된다.
기존에는 다음 문단의 저장 위치가 64,124 HU에서 5,270 HU로 줄어든 것만 보고 제목을 23쪽의 마지막 줄로 판단했다.
[#2137](https://github.com/edwardkim/rhwp/issues/2137)에서 허용한 하단 40px 안에 들어가면서 제목과 본문이 다른 쪽에 놓였다.

다음 문단의 시작 위치 5,270 HU는 제목 높이 3,370 HU와 줄 간격 900 HU, 다음 문단의 앞 간격 1,000 HU를 합한 값이다.
즉 24쪽 맨 위에는 제목 한 줄이 들어갈 자리가 이미 잡혀 있었다.
원 PR은 `src/renderer/typeset/paragraph/whole_fit.rs`에서 명시적 쪽·구역 나누기 전의 첫 유효 저장 줄을 찾는다.
그 위치가 되감기면서 제목 높이와 음수가 아닌 줄 간격의 합 이상일 때만 해당 개체 줄의 추가 허용 폭을 없앤다.
구역 마지막에 다음 저장 줄이 없는 #2137의 경우 기존 허용 폭을 유지한다.

최초 기준과 체리픽 직전 `9a3d1e5ba3`의 Native 결과는 아래 두 쪽에서 같았다.
같은 글꼴 경로 1,047개로 체리픽 직후 `7ac5d9ad72`와 대조했다. 단위는 raw 실루엣 일치율(%)이다.

| 한컴 인쇄본 | 23쪽 적용 전 → 후 | 24쪽 적용 전 → 후 |
| --- | ---: | ---: |
| 2020 | 73.54 → 98.00 | 14.61 → 99.91 |
| 2024 | 75.40 → 98.17 | 15.15 → 99.86 |

23쪽은 문단 237로 끝나고 24쪽은 제목 238과 본문 239로 시작했다. 쪽수는 24쪽으로 같았다.
원 PR의 2020 기준 [기여자 devel TSV](../assets/issue_10874/devel/cultural_heritage_recommendation_silhouette.tsv)는 별도 기준 `23039c5b26`에서 23쪽 77.21%, 24쪽 14.35%였다.

## 메인터너 보정이 필요했던 이유

제목 이월 후에도 원 head 재측정에서 한컴 2020 인쇄본의 4·13·19쪽과 2024 인쇄본의 2·17·19쪽에 98% 미만 결과가 남았다.
[통합 보정 분석](../assets/integration_10838_10875_20261226/analysis.md)에 두 인쇄본과 원본 저장 줄의 대조 근거를 기록했다.

| 대상 | 확인한 원인과 보정 |
| --- | --- |
| 13·19·23쪽 제목 기호 | 한양중고딕 `￭`(U+FFED)의 보통체·굵은체 모두 두 PDF에서 전각이다. 13쪽 기호에서 첫 한글까지 24.6px인데 16.75px로 좁았다. `2576bd4815`에서 원본 기호의 전각 폭을 복원했다. |
| 2024년 17쪽 | 각주 참조가 있는 본문 첫 문단 189의 앞 간격 1,000 HU가 빠져 두 줄이 13.3px 위로 올라갔다. `2576bd4815`에서 각주 참조 본문에도 저장된 첫 줄 간격을 확인하도록 했다. |
| 2024년 19쪽 | 각주 11이 있는 문단 213에서 휴먼명조의 굵기만 바뀌었는데 재조판이 ‘산’을 앞줄로 당겼다. `fbdb3bf716`에서 가로 상자가 일치하고 실제 각주 번호가 넘치지 않으면 저장 줄을 유지했다. 둘째 줄은 ‘산출하기’로 시작한다. |
| 2020년 4쪽 | 첫 목차 항목에는 실제 마침표가 77개 있다. H2hdrM의 마침표 폭이 2020 인쇄본은 248/1024em, 2024 인쇄본은 213/1024em이다. 2020에서 쪽 번호를 다음 줄로 넘기기만 하면 문단 간격이 사라져 Native 36.79%였다. `4ca53233cc`에서 저장 위치에 앞 문단들이 늘어난 높이만 누적해 99.88%가 됐다. 2024에서는 한 줄을 유지했다. |
| 2024년 2쪽 | 마지막 서명선의 공백은 15pt이고 뒤의 쪽 번호 제어 문자만 20pt다. 선이 y=1000px로 내려갔지만 인쇄 위치는 996.51px였다. `a8be558594`에서 공백의 실제 글자 기준선에 남는 줄 높이의 절반을 더했다. |
| #10870 대조군 | 마침표 폭을 일괄 변경하면 주요업무계획의 ‘1. ’ 뒤 연도가 0.7px 밀렸다. `d69464ad48`에서 연속 마침표와 일반 제목 번호를 구분해 19·21쪽이 다시 100.00%가 됐다. 권고문 2020년 4쪽 Native는 99.88%를 유지했다. |

## 검증 입력과 결과

원 PR에 포함된 HWP와 두 인쇄본을 원 head에서 확보한 사본과 바이트 단위로 대조했다. 세 파일 모두 일치했다.
원본은 저장 제품이 기록되지 않은 HWP 5.0.2.4다. 한컴 2020을 주 비교본으로, 2024를 보조 비교본으로 사용했다.

| 저장소 경로 | 출처 | SHA-256 |
| --- | --- | --- |
| `samples/issue10874/cultural_heritage_recommendation.hwp` | 국민권익위원회 공개 권고문 | `9bc0927dada4425eb793c3706e030defe38a980584ff0c330e4f429b559c0e7b` |
| `pdf/issue10874/cultural_heritage_recommendation-2020.pdf` | Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 | `ab4aa1da9f512cfce2fbd0c3648d33c17a1b962a433b4f578af23f3662329377` |
| `pdf/issue10874/cultural_heritage_recommendation-2024.pdf` | Hwp 2024 13.0.0.564 · Hancom PDF 1.3.0.404 | `6479ee0feac34abea34ce32dc7e85dc2e7598cdd73ca214de8363cf2bf5129e4` |

제목 번호의 대조군은 `samples/docs1264/weekly_work_plan.hwpx`(SHA-256 `81dcf741579d909eb2801a155b0164ff84ca89385cb181c7205a8b2ae440fd44`)와
`pdf/docs1264/weekly_work_plan-2020.pdf`(SHA-256 `7bb58fbbcf685f90f2e4bc913c71eef6426a20d958a7711037cb2eed90d3452d`)다. 전쪽 결과는 [#10870 검토](pr_10870_review.md)에서 다룬다.

기여자 제출 TSV는 [2020 Native](../assets/issue_10874/native/cultural_heritage_recommendation_silhouette.tsv) · [2020 fresh WASM](../assets/issue_10874/wasm/cultural_heritage_recommendation_silhouette.tsv) · [2024 Native](../assets/issue_10874/native-2024/cultural_heritage_recommendation_silhouette.tsv) · [2024 fresh WASM](../assets/issue_10874/wasm-2024/cultural_heritage_recommendation_silhouette.tsv)에서 확인했다.

원 PR은 `--compat 2022`를 기재했다. 통합 검증에서는 `scripts/visual_sweep.py --silhouette-only --dpi 96`에 2020 인쇄본은 `--compat 2022`, 2024 인쇄본은 `--compat 2024`를 적용했다.
최초 WASM은 글꼴 공급량이 64MiB 한도를 넘어, 소형판과 겹친 ENJGT·JPJGT·SPJGT·HMKSM의 전체판 4개를 제외했다.
원 head와 r10은 두 출력 경로에 같은 1,043개 글꼴 경로를 사용했다. 다음은 **원 제출 → 동일 조건 원 head 재측정 → r10** 순서다.

| 인쇄본·쪽 | Native (%) | fresh WASM (%) |
| --- | ---: | ---: |
| 2020 · 4 | 29.83 → 29.79 → 99.88 | 29.69 → 29.46 → 99.87 |
| 2020 · 13 | 97.85 → 97.94 → 99.79 | 98.21 → 97.96 → 99.79 |
| 2020 · 19 | 96.46 → 96.72 → 99.64 | 96.90 → 96.78 → 99.64 |
| 2020 · 23 | 98.16 → 98.00 → 99.93 | 98.19 → 98.00 → 99.93 |
| 2020 · 24 | 99.92 → 99.91 → 99.91 | 99.94 → 99.91 → 99.91 |
| 2024 · 2 | 97.99 → 97.99 → 100.00 | 97.99 → 98.12 → 100.00 |
| 2024 · 17 | 99.71 → 89.88 → 99.69 | 99.79 → 89.65 → 99.90 |
| 2024 · 19 | 96.44 → 94.16 → 99.51 | 96.90 → 94.19 → 99.59 |
| 2024 · 23 | 98.11 → 98.17 → 99.93 | 98.24 → 98.17 → 99.93 |
| 2024 · 24 | 99.90 → 99.86 → 99.93 | 99.85 → 99.92 → 100.00 |

두 인쇄본 24쪽씩 두 경로에서 r10의 96행 중 동일 조건 원 head보다 44행 상승, 52행 동일, 하락·누락 0행이었다.
최저는 2020 Native·fresh WASM 모두 99.64%, 2024 Native 99.51%, fresh WASM 99.59%였다.
기여자 제출값과 직접 대조하면 다음 23행이 낮았다. 2024년 17쪽 Native는 같은 조건의 원 head보다 9.81%p 올랐고 나머지 22행은 원 head 재측정과 같았다.

| 인쇄본·경로 | 제출값보다 낮은 쪽 | 최대 차이 |
| --- | --- | --- |
| 2020 Native | 1·9·24 | 1쪽 99.92 → 99.86% |
| 2020 fresh WASM | 1·2·5·6·8·9·11·12·17·18·20·24 | 18쪽 99.95 → 99.79% |
| 2024 Native | 3·5·9·11·17·18 | 18쪽 99.66 → 99.56% |
| 2024 fresh WASM | 3·18 | 18쪽 99.84 → 99.65% |

`tests/cases/issue_10874_tac_title_next_page_evidence.rs`는 원 PR의 제목 이월 검사와 추가 보정 검사 6개를 담는다.
`d69464ad48`의 집중 회귀 61건은 이 7건을 포함해 통과했다.

### 제출값보다 낮은 23행의 원인 확인

원 head와 중간 후보 `4d6140bcb9`를 같은 환경에서 대조했다. 20행은 PNG와 렌더 트리 해시가 각각 같았다. 5쪽의 두 행은 ‘추진근거’의 시작점이 133.6px에서 141.8px로 이동해 두 인쇄본의 141.76·141.68px에 가까워졌고, 점수는 같았다. 나머지 한 행은 2024 Native 17쪽으로, 앞 간격 복원 뒤 9.81%p 올랐다.

제출값과 가장 큰 차이가 난 2024 WASM 18쪽은 인쇄본 대비 2px 밖 차이 305픽셀이 모두 202·206문단의 `•` 네 자리(125픽셀), `○` 열여섯 자리(180픽셀)에 있었다. 한양중고딕 공급 파일 다섯 개의 cmap에 `•`가 없어 첫 점은 맑은 고딕으로 그려졌다. `○`는 공급 글리프와 PDF 윤곽의 폭이 달랐고 전체판 SPJGT로 바꿔도 18쪽 PNG가 같았다. 기여자의 18쪽 PNG와 당시 글꼴 선택 기록이 없어 제출 환경에서 어떤 파일이 쓰였는지는 확인할 수 없다.

## 조판 원칙 준수 검토

제목 띠의 쪽 소속과 같은 문서에서 발견한 기호 폭·각주 참조·목차·서명선 보정에 적용한다. [통합 보정 분석](../assets/integration_10838_10875_20261226/analysis.md)의 원인과 중간 후보 `4d6140bcb9`의 관찰을 [최종 검증](#최종-검증)와 구분한다.

| 검토 항목 | 검토 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 접수 표의 원 head와 통합 후보를 각각 검증했다. 최종 회귀와 원 PR CI는 별도로 기록했다. [근거](#최종-검증) | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | [#2142](pr_2142_review.md)의 #2137 원 head `ce6a7eced0`은 다음 저장 줄이 없는 구역 끝에서 하단 여백 사용을 허용했다. #10874는 다음 문단의 첫 저장 위치가 제목 한 줄을 수용한다는 점에서 다르다. 체리픽 전 한컴 2020 기준 Native 24쪽은 14.61%였다. | 충족 |
| 구현 근거와 일반성 | `saved_next_page_starts_below_line`은 합성 줄을 건너뛰고 명시적 쪽·구역 나누기 전에 첫 유효 줄을 찾는다. 그 위치가 되감기면서 현재 줄 높이와 음수가 아닌 줄 간격의 합 이상일 때만 개체 줄의 40px 허용을 해제한다. | 충족 |
| 측정·배치 일관성 | `whole_fit.rs`가 저장 줄의 상하단과 실제 남은 높이를 `saved_bounds_fit_at_flow_tail`에 넘긴다. 목차는 글자 측정과 줄 채움에서 인쇄 세대별 마침표 폭을 맞추고 늘어난 줄 높이만 뒤 문단 원점에 누적한다. | 충족 |
| 리베이스 반영 PR의 기능 보존 | 선행 #10881 기준과 후보에서 호환 PDF 6개 및 추출 텍스트가 바이트 단위로 같았다. 이 PR의 적용 결과는 아래 최종 검증에서 확인했다. [근거](#최종-검증) | 충족 |
| 최종 출력 소비 계약 | 한컴 2020과 2024 각각의 24쪽을 Native와 fresh WASM으로 비교했다. [근거](#최종-검증) | 충족 |
| 분할·이어받기 계약 | 23쪽 본문 높이 876.9px에 제목 아래끝은 899.9px다. 추가 허용을 빼면 제목 줄 전체가 이월된다. `dump-pages`에서 23쪽 끝 237, 24쪽 첫 문단 238·239, 제목 1회와 전체 24쪽을 확인했다. 표의 행·셀을 자르는 경로는 없다. | 충족 |
| 줄 소속과 점유 높이 | 5,270HU는 제목 높이 3,370 + 간격 900 + 본문 앞 간격 1,000과 같다. 17쪽은 각주 참조 문단 앞 간격, 19쪽은 ‘산출하기’의 둘째 줄 소속, 2쪽은 15pt 공백과 20pt 쪽 번호 제어의 기준선을 구분한다. | 충족 |
| 사례와 증거의 독립성 | 원본 HWP 저장값, 한컴 2020·2024의 독립 인쇄본을 대조했다. 2020년 4쪽의 번호 줄바꿈과 2024년 한 줄 목차를 구분하며, 일반 제목 ‘1. ’는 연속 마침표 77개의 폭 규칙을 적용하지 않는 대조군이다. | 충족 |
| 기준값 변경 | 기존 쪽수 허용치를 유지했다. 원본과 Print 출처 및 쪽수가 확인된 경우만 새로 등록했다. 보호문서 하한을 내리지 않았다. [근거](#최종-검증) | 충족 |
| 회귀 추가·변경의 선행 조건 | `issue_10874_tac_title_next_page_evidence.rs`의 원 제출 2020년 4쪽은 29.83%·29.69%였다. 회귀가 다루는 재현 문서의 독립 인쇄본과 최종 후보를 전쪽 대조했다. 해당 문서 최저 98.00% 이상을 확인했다. [근거](#최종-검증) | 충족 |
| 90% 통과 후 확대 판독 | 중간 후보에서 5쪽 ‘추진근거’ 시작점이 x=133.6px에서 141.8px로 옮겨져 두 PDF의 141.76·141.68px에 가까워졌다. 최종 검증에 연결한 원본·인쇄본 비교와 오버레이로 주요 차이의 위치 및 앞뒤 내용을 확인했다. [근거](#최종-검증) | 충족 |
| 주장과 검증 범위 | 제목을 다음 본문과 함께 넘기는 원 변경을 반영했다. 두 인쇄본의 목차, 각주 앞 간격, 제목 기호와 서명선의 잔여 차이를 함께 보정했다. 측정 범위와 남은 차이는 최종 검증에 구분했다. [근거](#최종-검증) | 충족 |

## 최종 검증

### PR별 검증 결과

23쪽 끝에서 제목 띠와 본문이 갈라지지 않고 24쪽 첫머리에 이어진다. 2020 인쇄본 4쪽의 목차와 2024 인쇄본 17쪽 각주 참조 문단, 19쪽 본문도 함께 확인했다. 5쪽 기호 뒤 첫 글자는 인쇄본의 시작점에 맞게 x=133.6px에서 141.8px로 옮겼다.

| 출력 | 비교한 쪽 | 최저 | 상승 | 하락 |
| --- | --- | --- | --- | --- |
| native | 48 | 99.51% (culture2024 19쪽) | 22 | 0 |
| wasm | 48 | 99.59% (culture2024 19쪽) | 22 | 0 |

[제출표보다 낮은 23행](../assets/integration_10838_10875_20261226/submission-differences.tsv)을 원 PR과 동일한 조건에서 다시 비교했다. 이 가운데 20행은 [양쪽 RHWP PNG의 해시](../assets/integration_10838_10875_20261226/identical-inputs.tsv)까지 같았다. 새 후보가 같은 조건의 원 head보다 하락한 쪽은 없었다.

원 head 재측정 → 통합 후보 순이다. 단위는 %다.

| 문서와 쪽 | Native | fresh WASM |
| --- | --- | --- |
| culture2020 4 | 29.79 → 99.88 [review](../assets/integration_10838_10875_20261226/claims/culture2020/native/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/native/overlay_004.png) | 29.46 → 99.87 [review](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/overlay_004.png) |
| culture2020 19 | 96.72 → 99.64 [review](../assets/integration_10838_10875_20261226/claims/culture2020/native/review_019.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/native/overlay_019.png) | 96.78 → 99.64 [review](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/review_019.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/overlay_019.png) |
| culture2020 23 | 98.00 → 99.93 [review](../assets/integration_10838_10875_20261226/claims/culture2020/native/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/native/overlay_023.png) | 98.00 → 99.93 [review](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/overlay_023.png) |
| culture2020 24 | 99.91 → 99.91 [review](../assets/integration_10838_10875_20261226/claims/culture2020/native/review_024.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/native/overlay_024.png) | 99.91 → 99.91 [review](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/review_024.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/overlay_024.png) |
| culture2024 4 | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/culture2024/native/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/native/overlay_004.png) | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/overlay_004.png) |
| culture2024 17 | 89.88 → 99.69 [review](../assets/integration_10838_10875_20261226/claims/culture2024/native/review_017.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/native/overlay_017.png) | 89.65 → 99.90 [review](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/review_017.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/overlay_017.png) |
| culture2024 18 | 99.56 → 99.56 [review](../assets/integration_10838_10875_20261226/claims/culture2024/native/review_018.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/native/overlay_018.png) | 99.65 → 99.65 [review](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/review_018.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/overlay_018.png) |
| culture2024 19 | 94.16 → 99.51 [review](../assets/integration_10838_10875_20261226/claims/culture2024/native/review_019.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/native/overlay_019.png) | 94.19 → 99.59 [review](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/review_019.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/overlay_019.png) |
| culture2024 23 | 98.17 → 99.93 [review](../assets/integration_10838_10875_20261226/claims/culture2024/native/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/native/overlay_023.png) | 98.17 → 99.93 [review](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/overlay_023.png) |
| culture2024 24 | 99.86 → 99.93 [review](../assets/integration_10838_10875_20261226/claims/culture2024/native/review_024.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/native/overlay_024.png) | 99.92 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/review_024.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/overlay_024.png) |

### 통합 회귀·측정 증거

검증 입력 커밋 확인 **충족**. 코드 측정 후 원본과 인쇄본을 보존한 커밋은 기준 입력과 새 입력을 함께 확인한 `a237449d70a333b4ff4d4980f99633392e2f6626`다. [원본·인쇄본 해시](../assets/integration_10838_10875_20261226/documents.tsv), [신규 Print](../assets/integration_10838_10875_20261226/print-references.tsv), [편집본](../assets/integration_10838_10875_20261226/form-evidence/sources.tsv), [선택 재현본](../assets/integration_10838_10875_20261226/selection-inputs.tsv)의 저장소 경로와 Git 파일을 대조했다. 작업 폴더에서 먼저 검증한 사본은 커밋의 파일과 바이트가 같다.

집중 회귀 120건, 전체 nextest 16,178건 통과. Native Skia의 CI 대상과 검사 목록 대조, Clippy, 문서 테스트, release 빌드·라이브러리 검사까지 마쳤다. [통합 검증과 실행 범위](../assets/integration_10838_10875_20261226/README.md) · [보호문서 24종 5,264행](../assets/integration_10838_10875_20261226/protected/summary.tsv) · [쪽별 대조](../assets/integration_10838_10875_20261226/pages.tsv) · [선행 PDF 내보내기](../assets/integration_10838_10875_20261226/pdf-preservation.tsv).

[검증 입력과 커밋 대조](../assets/integration_10838_10875_20261226/README.md#검증-입력)는 코드와 증적의 범위를 구분한다. 측정 코드는 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`이다. WASM은 Mac에서 새로 만든 로컬 빌드를 썼다. Studio는 Canvas2D와 CanvasKit으로 같은 문서를 열고 [실제 렌더러와 화면](../assets/integration_10838_10875_20261226/selection-evidence/README.md)을 확인했다.

## 통합 PR 반영

[통합 PR #10901](https://github.com/edwardkim/rhwp/pull/10901)의 코드 후보 `38e05151af86b30c5653cd55fa6ba5a431e57688`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51971103387/job/160695440186)와 [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/51974200218)가 통과했다. [통합 검토](pr_10901_review.md)에 전체 결과를 기록했다. 이 문서 커밋 이후의 검사와 병합은 별도로 확인한다.

## Merge 후 contributor PR comment 계획

병합 후 원 PR에 한국어 존댓말로 기여에 감사드리고 통합 PR·병합 SHA·CI·검증 기록을 안내한다. 권고문 23·24쪽의 제목 이월과 목차·각주·기호·서명선 보정이 필요했던 이유를 설명한다. 한컴 2020과 2024에서의 비교 결과를 구분한다.

[Visual Sweep 판정 방법](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)과 함께 문서별 실제 쪽수, 후보 수, 출력 경로별 raw 지표와 직접 판독 결과를 적는다.
대표 review·overlay는 `mydocs/pr/assets/integration_10838_10875_20261226/` 아래의 해당 쪽 자료를 쓴다. `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10838_10875_20261226/<PNG 상대 경로>` 형식으로 병합 커밋에 고정하고 응답·이미지·해시를 확인한다.

임시 검증 위치는 `output/pr-review/integration-10838-10873-20261226/`이다. 병합 후에는 아래의 저장소 증적을 사용한다.

| 입력과 쪽 | 출력 | raw % | pixel match % | 잉크 일치율 % | 검출 항목 수 | 최종 그림 |
| --- | --- | --- | --- | --- | --- | --- |
| culture2020 4 | native | 99.88 | 97.27378 | 42.51326 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2020/native/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/native/overlay_004.png) |
| culture2020 19 | native | 99.64 | 94.43644 | 45.45435 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2020/native/review_019.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/native/overlay_019.png) |
| culture2020 23 | native | 99.93 | 98.16157 | 76.91842 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2020/native/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/native/overlay_023.png) |
| culture2020 24 | native | 99.91 | 97.37896 | 76.44436 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2020/native/review_024.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/native/overlay_024.png) |
| culture2024 4 | native | 100.00 | 98.43265 | 64.17171 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2024/native/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/native/overlay_004.png) |
| culture2024 17 | native | 99.69 | 93.14522 | 30.97434 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2024/native/review_017.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/native/overlay_017.png) |
| culture2024 19 | native | 99.51 | 92.98908 | 32.13816 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2024/native/review_019.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/native/overlay_019.png) |
| culture2024 23 | native | 99.93 | 94.81764 | 41.18052 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2024/native/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/native/overlay_023.png) |
| culture2024 24 | native | 99.93 | 96.12782 | 66.04591 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2024/native/review_024.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/native/overlay_024.png) |
| culture2020 4 | wasm | 99.87 | 97.06152 | 40.42602 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/overlay_004.png) |
| culture2020 19 | wasm | 99.64 | 94.22384 | 45.02938 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/review_019.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/overlay_019.png) |
| culture2020 23 | wasm | 99.93 | 98.13564 | 76.59287 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/overlay_023.png) |
| culture2020 24 | wasm | 99.91 | 97.32688 | 75.97409 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/review_024.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2020/wasm/overlay_024.png) |
| culture2024 4 | wasm | 100.00 | 98.3946 | 64.46002 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/review_004.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/overlay_004.png) |
| culture2024 17 | wasm | 99.90 | 94.06422 | 39.83867 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/review_017.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/overlay_017.png) |
| culture2024 19 | wasm | 99.59 | 93.29272 | 35.57697 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/review_019.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/overlay_019.png) |
| culture2024 23 | wasm | 99.93 | 94.79856 | 40.96243 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/overlay_023.png) |
| culture2024 24 | wasm | 100.00 | 96.23188 | 66.93328 | 0 | [review](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/review_024.png) · [overlay](../assets/integration_10838_10875_20261226/claims/culture2024/wasm/overlay_024.png) |

전쪽 실행에서 얻은 점수와 그림이다. 잉크 일치율은 `visual_accuracy_proxy_percent`다. 검출 항목 수만 해당 쪽을 골라 수행한 상세 검사의 결과다. [전쪽과 상세 검사 구분](../assets/integration_10838_10875_20261226/panel-metrics.tsv)에 두 실행의 픽셀 및 raw 차이를 남겼다. [WASM 발췌 차이 분석](../assets/integration_10838_10875_20261226/wasm-selection-delta/README.md)에서는 작업자별 글꼴 공급에 따른 차이를 검산했다. raw는 2px 이웃 기준이므로 100%여도 색·획 차이는 있을 수 있다.

검증 자료의 devel 반영을 확인한 뒤 `--body-file`로 게시하고 API와 화면에서 본문과 증적 링크를 확인한다.

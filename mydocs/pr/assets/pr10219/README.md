# PR #10219 미주 단 재생 검증

기준 `devel`은 `ec24089d7a36910cf952d6729e1d3dbad2ca4766`이다. 원 기여 `9fb338710d4861cb6de439802dd4bac1851deafd`를 병합한 코드 검증본은 `ac0d36b3ced4ad4fe3acb44c90593269511d4b1b`이며 트리는 `81a97469eb41857ff4b12e6ecafc61d64314e0a9`다. 실제 소스에서 다시 빌드한 Native Skia와 Chrome의 최적화 WASM을 사용했다. [원 PR](https://github.com/edwardkim/rhwp/pull/10219)

## 새 회귀 검사의 독립 대조

2026-12-12 KST에 같은 문서·글꼴 공급과 조판 세대로 독립 한컴 Print를 대조했다. 96 DPI에서 PDFium으로 기준 PDF를 래스터화하고 색상 경계 보정 전 2px 실루엣 raw를 계산했다. 표는 두 경로의 문서 전쪽 최저값과 그 쪽이다.

| 원본 | 쪽수 | 최저 쪽 | Native raw | fresh WASM raw |
| --- | ---: | ---: | ---: | ---: |
| 10월 교육 HWPX | 18 | 11 | 98.11262% | 98.20550% |
| 11월 실전 HWP | 21 | 18 | 98.91229% | 98.95215% |

10월 교육 HWPX의 기준은 [한컴 2024 Print](../../../../pdf/issue7642-equation-print/equation-12-3-10월_교육_통합_2022-hwpx-print-2024.pdf)다. 11월 실전 HWP의 기준은 [한컴 2020 Print](../pr_7600_control_print_20261006/input-09-3-11월_실전_통합_2022-2020.pdf)다. 10월 17쪽의 두 단에서 미주 텍스트와 수식의 배치·간격을 직접 대조했다. [10월 17쪽](oct-note-page17-review.png)

배치 상태 복원 계약 검사는 `src/renderer/layout.rs`의 단 조판 반복문과 `src/renderer/layout/column_resume.rs`의 대응 상태를 읽는다. 실물 문서 검사와 별도로 복원할 상태의 누락과 `used_height`의 소비 여부를 확인한다. 실행 중 동등성 검사는 앞부분을 재사용한 결과와 전체 재생의 흐름·점유 하단을 비교한다. 공개 31개 문서에서 두 모드로 쪽수와 해당 재생 비교를 확인했다. [교차 검사](replay-cross-check.tsv)

## 실제 렌더링과 편집

미주 문서와 대조군 5종의 Native·Chrome 각 91쪽은 최신 `devel`과 raw 수치 및 PNG가 모두 같다. 9월 교육 HWPX의 7·9·13·16·19·20·21쪽은 한컴 Print 대비 기존 90% 미달이다. 20쪽의 실루엣 최저는 Native 51.50%, WASM 51.05%다. 양쪽 단의 미주·수식 세로 위치를 확대해 확인했다. 다른 98% 미달을 포함한 목표 문서의 기존 차이는 총 13쪽이다. [전쪽 비교](target-comparison.tsv) · [9월 20쪽](sep-note-page20-review.png)

최적화 WASM으로 두 문서의 미주를 편집하고 HWP·HWPX 각각 두 차례 저장·재열기했다. 네 조합의 편집 내용과 단계별 렌더 트리 해시가 기준과 후보에서 일치했다. [반복 저장](roundtrip-chrome.json)

## 문서 로드 실측

Chrome에서 1회 예열한 뒤 같은 바이트의 문서를 두 빌드로 번갈아 7회 열었다. 문서 생성과 첫 쪽수 계산의 시간 중앙값은 문서 4종에서 각각 7.24%, 5.86%, 7.27%, 7.64% 줄었다. Native CLI에서는 각 0.10%, 6.02%, 11.15%, 10.09% 줄었다. Native의 긴 미주 문서 4종에서 최대 RSS의 중앙값은 144~944 KiB 늘었다. [Chrome 실측](timing-chrome.json) · [Native 실측](timing-native.tsv)

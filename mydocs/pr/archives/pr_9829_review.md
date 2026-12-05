# PR #9829 리뷰 — 편집 우선 PDF의 낱말 상자

## 판정

**메인터너 보정 후 수용 가능.** 낱말 채움과 테두리의 소유를 구분해 흐름 본문과 선행 PDF 가져오기 결과를 보존했다.

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9829](https://github.com/edwardkim/rhwp/pull/9829), planet6897 |
| 원 코드 head | f39d36dc67d3339fe086698286789311c574152b |
| 원 브랜치 LF 보정 head | cb1eaf5b2382a436771fcd423128262345197fd8 |
| 검토자 | postmelee |
| 해결 이슈 | [#8362](https://github.com/edwardkim/rhwp/issues/8362) |
| 원 브랜치 검증 | [LF 정규화 head의 GitHub CI](https://github.com/edwardkim/rhwp/actions/runs/47305002265) |
| 누적 적용 | 두 번째. 원 변경과 LF 보정 4bf4c1ffcd2e부터 d13b5dfbf3ab까지 |
| 보정 | 채움 도형 ed0c81f2d1a0, 낱말 포함 관계 5ca497dbfe35, 회귀 검사 d12927773f6c |

## 확인한 회귀와 보정

- 원 변경은 낱말을 흐름 본문으로 옮겼다. 기존 앞쪽 그림 판정으로 래스터 테두리도 글 뒤로 이동해 [선행 #9875](https://github.com/edwardkim/rhwp/pull/9875)가 보호하는 단일 페이지 PDF 6건의 편집 저장본이 모두 바뀌었다.
- 시험지 PDF의 8쪽 페인트 순서는 채움 169번, 테두리 170번, 낱말 171번이며, 11쪽도 채움 → 테두리 → 글 순서다. PNG로 가져온 테두리는 글자 중앙에서 알파가 0이다. 페이지 좌표계에서 원래 낱말 span 전체를 감싸고 글보다 먼저 칠한 채움 도형만 글 뒤로 이동하도록 고쳤다. 너비 대조군의 옆 도형은 낱말 일부와 교차하며 층을 유지한다. [원본 span과 채움 판정](../../../src/parser/pdf/structured_lowering/body.rs) · [흐름 본문 적용](../../../src/parser/pdf/editable.rs)
- 앞쪽 그림 상자의 안쪽을 불투명으로 본 기존 검사가 보정 뒤 실패했다. 두 backend의 16쪽을 독립 Print와 대조한 뒤 실제 그림 알파, 채움의 글 뒤 소유, 흐름 본문의 낱말 포함을 확인하도록 고쳤다. 너비 대조군은 기존 HWP와 개체의 층 및 그리기 순서를 대조한다. 이전 집중 검사 19건 중 이 검사가 실패했고, 교체 후 이 파일 회귀 4건은 모두 통과했다. [회귀 검사](../../../tests/cases/issue_8362_pdf_editable_paint_order.rs)

## 출력 검증

제품 소스 5ca497dbfe35를 Native와 최적화한 fresh WASM에서 직접 실행했다. 시험지를 편집 우선 HWP로 저장한 양쪽 SHA-256이 4ff34ca40b543e748d847aa199c528d5f4a52a4bb98e549fc6ddf6555f1bc18a로 일치했다. 실제 WASM 가져오기 API에서도 낱말과 테두리의 소유 관계를 확인했다. [독립 한컴 2024 Print](../../../pdf/issue8362/editable-import-first-boxed-word-2024.pdf) · [전쪽 TSV와 확대 대조](../assets/issue_8362/integration/)

| 시험지 | Native | fresh WASM |
| --- | ---: | ---: |
| 8쪽 푸코 | 99.79 → 99.87% | 99.79 → 99.86% |
| 11쪽 배너지와뒤플로 | 99.50 → 99.85% | 99.52 → 99.84% |
| 최저 | 99.37% | 99.35% |

Print·compat 2024·96 DPI의 2px raw 실루엣을 비교했다. 쪽수가 16쪽으로 일치했다. 같은 Mac의 devel보다 내려간 쪽은 0쪽이며 8·11쪽 외에는 PNG가 같다. 원 PR 제출보다 낮은 쪽의 차이는 최대 Native 0.03%p, WASM 0.16%p다. 원 로직을 같은 최신 기준에 적용한 586a9ec11f7c와 비교했을 때 Native 16쪽 PNG와 fresh WASM 16쪽 점수가 같았다. WASM에서 달라진 1쪽 PNG는 같은 Mac의 devel 출력과 일치했다. [원 PR 제출 TSV](../assets/issue_8362/first_boxed_word/)

선행 PDF 가져오기 6종을 원본 PDF에서 다시 저장했다. Native와 실제 WASM 각각 앞선 편집 HWP의 SHA-256이 모두 유지됐다. 너비 대조 1쪽은 한컴 2024 Print에서 두 backend 100.00%, 2020 원본 PDF에서 99.96%와 99.95%다. [기존 PDF 입력과 저장본](../assets/issue_8406/inputs/) · [한컴 2024 Print](../../../pdf/issue8406/widths-editable-2024.pdf) · [대조 TSV](../assets/issue_8362/integration/)

기존 검토에서 직접 판독이 남았던 10쪽도 확인했다. 오른쪽 단의 ‘낙론계 유학자들’ 테두리와 주변 본문이 두 backend 및 한컴 Print에서 이어지고, 글자가 겹치거나 누락된 곳은 보이지 않았다. Native 99.87%, WASM 99.85%다. 1·15쪽 본문과 8·11쪽 낱말을 함께 대조했다. 1쪽 표제의 글꼴 굵기 차이는 기존 범위다. [10쪽 확대 대조](../assets/issue_8362/integration/page10.png) · [기존 #8380 검토](pr_8380_review.md)

원 이슈에서 시작할 때 사용한 #8355의 한컴 2024 Print도 확인했다. 이 PDF는 이전 가져오기 저장본을 다른 한컴 2024 빌드에서 인쇄한 것으로, 이후 #8438 계열 검증에서 같은 PDF 입력의 새 편집 저장본을 다시 인쇄했다. 구·신 Print 자체를 대조한 raw는 6쪽 54.29%, 10쪽 83.24%, 15쪽 76.14%였다. 구 Print에 대한 최저는 같은 Mac의 devel과 후보 모두 Native 56.22%, WASM 54.22%다. 현재 독립 Print 및 원본 PDF의 실제 낱말·테두리·본문 위치를 판정에 사용했다. [이전 인쇄본의 기록](pr_8365_review.md) · [현재 인쇄본의 생성 근거](../assets/issue_8362/first_boxed_word/README.md)

## 검증 입력 커밋

**충족.** 제품 검증 커밋 `5ca497dbfe356a0236087791c8c072ca7a3de36f`의 저장소 파일과 실행 입력의 SHA-256이 같았다.

| 역할과 저장소 경로 | SHA-256 |
| --- | --- |
| [시험지 PDF](../../../samples/21_언어_기출_편집가능본-2010.pdf) | `609d56421009ccab5a50cb2a8f4e78af4d0961de2e7ae85d811905e8434ac251` |
| [시험지 독립 한컴 Print](../../../pdf/issue8362/editable-import-first-boxed-word-2024.pdf) | `aaa99fb45f78187d5b5cda98116a3a3ad5e2301744423b5b6d0abb2382f7f468` |
| [너비 대조군 PDF](../../../samples/issue7688/reference/widths-2020.pdf) | `ad7726fdd4cd9b9f8e4e21c6aab5bef0005dc16c4013147addb4dc67d551fad9` |
| [너비 대조군 기존 HWP](../assets/issue_8406/inputs/widths-editable.hwp) | `7e5a0e4b36471487c4cd5a319c2436676c06ce75201a2b467f36d0275cec57a8` |
| [너비 대조군 한컴 Print](../../../pdf/issue8406/widths-editable-2024.pdf) | `64f1185989930cd7daefa21fcbf34cd0c8abe82dd6fef5cbd3eba0e4881cc8e7` |

## 로컬 전체 검증

집중 회귀 77건과 전체 Rust 회귀 14,576건이 통과했다. 전체에서 제외된 검사는 45건이다. 원 PR이 실패를 보고한 #7765의 두 회귀도 최소 글꼴 환경에서 통과했다. Native Skia 라이브러리 4,035건과 CI 통합 모듈 21개의 209건이 통과했다. 포맷, 테스트 등록, Native·WASM·전체 대상 Clippy 및 workspace 빌드가 통과했다.

정본 23개 문서의 Native·fresh WASM 각각 2,023쪽 PNG가 동일한 Mac의 최신 기준과 일치했다. 공식 표시값과 차이가 있는 Native 215쪽, WASM 5쪽은 같은 Mac의 기준에서 재현됐고 모든 쪽이 환경별 실측 하한을 유지했다. 기여자 공통 보호 문서의 두 출력 총 8건도 통과했다. 앞서 병합한 #9875·#9879의 보존 검사 172쪽씩이 두 backend 모두 일치했다. 실제 WASM 재저장 결과의 관계 및 HWP·HWPX 바이트도 선행 검증과 일치했다.

## 병합 시뮬레이션

첫 원 PR 반영 뒤 현재 원 head를 3-way merge한 트리 5aa170e5f2fb94aa1d03fc0ebe3d265e7909f2ca가 같은 순서의 체리픽 트리와 일치했다. 그 위에서 두 코드 보정과 검사를 검증했다. #9818의 실제 병합 `49026fe471a55fc14e077c1a26e8add68389569b` 위에서 같은 원 source와 세 보정 커밋을 적용한 fork head는 `322ba4c64b5044cce971a5996184b6d3987024f1`이다. 소스·테스트·입력의 트리는 로컬 검증 후보 `a18d789b466b`와 일치했고, 시뮬레이션한 실제 병합 트리는 `2cf42ac4e643cb4500012618f74bced8dd02de0d`였다.

## 보정 코드의 원격 CI

원 브랜치의 보정 head `322ba4c64b50`에서 원격 Build & Test, CodeQL, Adapter inter-diff, Proptest, CI Impact Policy가 모두 성공했다. 경로 분류에서 원격 Rust 검사를 선택했고 Native Skia와 사용자 입력의 Native·fresh WASM 시각 검증은 위 로컬 결과에 기록했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47469468507/job/145523854885) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47469468464) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/47469468325) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/47469468338) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47472430201)

## Merge 후 contributor PR comment 계획

실제 병합 SHA, 최신 필수 검사와 보정 이유를 기여자에게 알린다. 낱말이 흐름 본문에 보이는 8·11쪽의 Native·WASM 확대 대조와 현재 독립 Print를 제시한다. 10쪽의 기존 본문·테두리 확인 자료와 너비 대조군의 저장 보존을 연결한다. [현재 증적](../assets/issue_8362/integration/)

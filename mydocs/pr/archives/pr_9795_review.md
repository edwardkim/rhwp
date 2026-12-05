# PR #9795 검토 — 중첩 도형 및 암시적 Wingdings 마름모

## 최종 판정

**승인.** Draft 원 PR의 공용 렌더러 변경을 검토했다. 8쪽의 중첩 도형·표 위치가 복원됐고 원 PR과 동일한 비교 조건에서 원본 26쪽의 Native/fresh WASM 출력이 일치했다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9795](https://github.com/edwardkim/rhwp/pull/9795) · seo-rii |
| 원 head | `8be301eefa44d706e5d2a982be9ac9307fd747f4` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `d88cb065d58d`, `4a27a9b23d44`, `1df7fafbf307`, `dff53719323a`, `86b661384778`, `f09c4ef33b62`, `97f6e9953ba4` |
| 접수 상태 | Draft · reviewer `jangster77` |

## 변경과 검토 범위

글상자·중첩 표의 배치 순서와 기본 마름모 글머리표의 그리기 경로를 점검한다. 일반 유니코드 마름모의 글꼴 선택과 부모 표의 테두리도 확인한다.

## 검증 입력과 증적

원 PR이 사용한 원본 8쪽 비교 수치를 기록한다. 공식 대조에는 한컴 2024 Hancom PDF Print 원본과 한컴 2020 Hancom PDF Print 축소본을 사용한다. 원 PR은 Draft 상태로 접수했다.

## 원본 전쪽 대조


통계청 HWPX를 데스크톱 한컴 2024 13.0.0.4225에서 `Hancom PDF`로 인쇄했다. 공식 PDF와 같은 26쪽을 96 DPI, Print, 저장본 조판 세대 `--compat 2022`로 대조했다.

| 비교 | 8쪽 | 16쪽 | 나머지 쪽의 변화 |
| --- | ---: | ---: | --- |
| Native 기준 → 통합 후보 | 62.34391% → 99.46806% | 97.59545% → 97.59545% | 없음 |
| WASM 기준 → 통합 후보 | 62.24521% → 99.47106% | 97.59561% → 97.59561% | 없음 |

원 PR이 게시한 WASM 프로그램의 SHA-256을 확인해 동일한 글꼴·PDF 조건으로 다시 출력했다. 통합 후보와 **26쪽의 raw PNG 바이트와 실루엣 값이 모두 일치**했다. 원 PR의 정확한 head로 Native Skia를 빌드해 같은 조건에서 실행한 결과도 26쪽의 raw PNG와 실루엣이 모두 일치했다. 원 Draft의 일반 CI는 skip됐으므로 통합 PR에서 Full CI를 검증한다. 중첩 도형 축소본과 부모 행 테두리 대조군은 Native와 fresh WASM 모두 100.00%다.

16쪽의 숫자·구두점은 Print PDF에서 TrueType `HCI Poppy`로 출력된다. Mac과 검증한 Windows에 설치된 `HMEPO.otf`는 같은 SHA의 CFF 프로그램이다. PDF의 ToUnicode/CID 대응과 설치 파일의 cmap을 확인해 두 프로그램의 전진폭 차이 41개를 확인했다. 조판 변경 이전과 통합 후보의 16쪽 PNG는 backend별로 바이트가 일치한다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md) · [원본 26쪽 대조](../assets/seo_rii_9599_9832_20261204/pr9795/original-comparison.json) · [Native 후보 TSV](../assets/seo_rii_9599_9832_20261204/pr9795/original/native/selected-fonts.tsv) · [원 Native TSV](../assets/seo_rii_9599_9832_20261204/pr9795/original/native/original-pr.tsv) · [fresh WASM 후보 TSV](../assets/seo_rii_9599_9832_20261204/pr9795/original/wasm/selected-fonts.tsv) · [원 WASM TSV](../assets/seo_rii_9599_9832_20261204/pr9795/original/wasm/original-pr-ci.tsv) · [8쪽 Native review](../assets/seo_rii_9599_9832_20261204/pr9795/original/native/review-008.png) · [overlay](../assets/seo_rii_9599_9832_20261204/pr9795/original/native/overlay-008.png) · [8쪽 fresh WASM review](../assets/seo_rii_9599_9832_20261204/pr9795/original/wasm/review-008.png) · [overlay](../assets/seo_rii_9599_9832_20261204/pr9795/original/wasm/overlay-008.png) · [16쪽 글꼴 실측](../assets/seo_rii_9599_9832_20261204/pr9795/p016-poppy-metrics.json) · [Hancom PDF 인쇄 영수증·파일 해시](../assets/seo_rii_9599_9832_20261204/hancom-print-provenance.json)

- [검증 입력](../../../samples/issue9795/2024work.hwpx) · [한컴 Print PDF](../../../pdf/issue9795/2024work-2024.pdf)
- [검증 입력](../../../mydocs/pr/assets/2024work-page8/inputs/nested-shape-placement.hwpx) · [한컴 Print PDF](../../../pdf/issue9795/nested-shape-placement-2020.pdf)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.

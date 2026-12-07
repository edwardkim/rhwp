# ArcSolver 네 PR의 시각 대조

Windows 데스크톱 한컴 2024의 Hancom PDF 인쇄를 기준으로 96 DPI에서 Native Skia와
최적화된 브라우저 WASM을 비교했다. [전쪽 TSV](target-pages.tsv)는 두 backend의
172쪽씩을 포함한다. [입력·인쇄·실행 환경](target-provenance.tsv)에 원본과 기준
PDF의 SHA-256, 실행한 소스, 실행 파일의 SHA-256, 출력별 TSV의 SHA-256을 기록했다.

시각 대조를 실행한 검토 소스는 `9746ca6782`이고 Native·WASM 바이너리가 사용하는
제품 소스는 `106a5cf192`다. 두 커밋 사이에는 회귀 파일과 검증 주석만 바뀌었다.
브라우저 초기화 시 실제 응답으로 받은 WASM의 SHA-256도 빌드 증적과 일치했다.

| 원 PR | 증적 |
| --- | --- |
| #9988 | [역방향 선](pr9988-line.png) · [겹침 비교](pr9988-line-overlay.png) |
| #9989 | [도형 캡션](pr9989-shape-caption.png) · [겹침 비교](pr9989-shape-caption-overlay.png) · [그림 캡션](pr9989-picture-caption.png) · [겹침 비교](pr9989-picture-caption-overlay.png) |
| #9990 | [쪽 번호 뒤 수식](pr9990-page-number.png) · [겹침 비교](pr9990-page-number-overlay.png) · [각주 번호 뒤 수식](pr9990-footnote.png) · [겹침 비교](pr9990-footnote-overlay.png) |
| #9991 | [결합 표](pr9991-merged-table.png) · [겹침 비교](pr9991-merged-table-overlay.png) · [행 삭제 표의 위쪽 테두리](pr9991-row-deletion-top.png) · [같은 범위의 겹침 비교](pr9991-row-deletion-top-overlay.png) |

행 삭제 증적의 그림은 대상 표 위쪽 테두리만 잘라 제시한다. 일치율은 원래 크기의
전체 쪽에서 측정했다. 행 삭제 HWPX에서 전체 화면 캡처를 비교할 때는 선택 쪽을
동일하게 맞춰, 기존 devel이 저장한 파일과 보완본의 결과가 7쪽 모두 픽셀까지 같은지
재확인했다. [동일 쪽 선택의 대조](legacy-hwpx-same-selection.tsv)

원 PR의 제출 커밋과 누적 적용 순서는 [원 head 목록](heads.tsv)과
[누적 적용 순서](cumulative-commits.tsv)에 기록했다.

## 재현에 사용한 입력과 기준 PDF

모든 기준 PDF는 Windows 한컴 2024에서 Hancom PDF로 인쇄했다.
결합 표는 실제 결합 결과를 한컴에서 다시 저장해 인쇄했다.
행 삭제의 공통 편집 전 원본은 [76076 HWP](../../../../samples/76076_regulatory_analysis.hwp)다.
검증에서 읽은 파일과 아래 저장 경로의 SHA-256 일치를 확인했다.

| 입력 | 기준 PDF | 생성 과정 |
| --- | --- | --- |
| [deleted-hwp](../../../../samples/issue9983/deleted-row.hwp) | [한컴 Print](../../../../pdf/issue9983/deleted-row-hwp-2024.pdf) | 기존 76076 HWP에서 첫 대상 표의 마지막 행을 삭제하고 HWP로 저장했다. |
| [deleted-hwpx](../../../../samples/issue9983/deleted-row.hwpx) | [한컴 Print](../../../../pdf/issue9983/deleted-row-hwpx-2024.pdf) | 같은 편집 결과를 HWPX로 저장했다. |
| [different-total-hwp](../../../../samples/issue9983/base-different-total.hwp) | [한컴 Print](../../../../pdf/issue9983/merged-table-hwp-2024.pdf) | 결합할 두 표의 칸 폭을 9000·9000과 12000·4000으로 지정한 HWP다. |
| [different-total-hwpx](../../../../samples/issue9983/base-different-total.hwpx) | [한컴 Print](../../../../pdf/issue9983/merged-table-2024.pdf) | 같은 편집 전 입력을 HWPX로 저장했다. |
| [footnote](../../../../samples/issue9982/footnote-equation-input.hwpx) | [한컴 Print](../../../../pdf/issue9982/footnote-equation-input-2024.pdf) | 각주 번호에 수식을 붙인 검증용 HWPX다. |
| [line](../../../../samples/issue9979/line-3.hwpx) | [한컴 Print](../../../../pdf/issue9979/line-3-2024.pdf) | 빈 문서에서 오른쪽 아래 모서리로부터 화살표를 삽입해 저장했다. |
| [page-number](../../../../samples/issue9982/page-number-equation-input.hwpx) | [한컴 Print](../../../../pdf/issue9982/page-number-equation-input-2024.pdf) | 쪽 번호에 수식을 붙인 검증용 HWPX다. |
| [picture-caption](../../../../samples/issue9981/picture-caption-128.hwpx) | [한컴 Print](../../../../pdf/issue9981/picture-caption-128-2024.pdf) | 원래 해상도 128px 그림을 삽입하고 캡션 기본값을 적용해 저장했다. |
| [same-total-hwpx](../../../../samples/issue9983/base-same-total.hwpx) | [한컴 Print](../../../../pdf/issue9983/same-total-18000-2024.pdf) | 두 행의 선언 폭 합을 같게 만든 결합 전 대조군이다. |
| [shape-caption](../../../../samples/issue9981/shape-caption.hwpx) | [한컴 Print](../../../../pdf/issue9981/shape-caption-2024.pdf) | 빈 문서에서 캡션 기본값이 적용된 사각형을 저장했다. |

## 전체 회귀와 보호 문서 대조

코드와 회귀 assertion의 검증 소스는 `9746ca678206fb9844dff573ab2f8b6990b11088`이다. 제출용 추가 커밋은
검토 기록, 재현 입력, 기준 PDF와 테스트 첫머리의 측정 설명을 보존한다.
실행한 검증 코드는 해당 소스와 같다.

- Rust 전체 회귀 14,685건, Native Skia 라이브러리와 CI 통합 21개 모듈 총
  4,248건, 집중 회귀 9건이 통과했다. 최소 글꼴 환경에는 검증용 글꼴 다섯 파일만
  노출했다.
- Native·WASM32·workspace all-targets Clippy, workspace 빌드, 포맷, Rust
  suite·unit 정책 검사를 통과했다.
- [Native 원본 TSV](raw-target-tsv/native)와 [fresh WASM 원본 TSV](raw-target-tsv/wasm)를
  입력별로 보존했다. 입력·PDF·TSV 해시의 관계는 [검증 출처](target-provenance.tsv)에 기록했다.
- 보호 문서 23종의 양쪽 2,023쪽씩을 최신 devel과 대조했다. 점수와 PNG가
  모든 쪽에서 같고 새 하락·누락은 0쪽이다. 기존 공식 하한 미달은 Native
  220쪽·WASM 19쪽으로 총 239쪽이다.
  [Native 비교](protected-native-comparison.tsv) · [WASM 비교](protected-wasm-comparison.tsv)
- sample10의 WASM 표지 측정에서 연결 그림 파일 세 개를 공급해 양쪽 모두
  공식값 99.96%와 동일 PNG를 재현했다. 두 빌드의 763쪽 렌더 트리를 각각
  조사해 이 참조가 1쪽에만 존재하고 재측정 뒤 같은 레이아웃을 갖는지
  확인했다. 나머지 762쪽은 동일 입력의 측정 결과를 보존했다.
  [그림 공급과 트리 감사](sample10-linked-audit.json)

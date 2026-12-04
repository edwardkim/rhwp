# PR #9812 검토 — CanvasKit 바탕체 명조 공급과 탭·수식 진단

## 최종 판정

**승인.** 바탕체의 명조 선택과 실제 탭·수식 렌더 경로를 확인했다. `HyhwpEQ`가 없을 때 Canvas2D로 복귀했고, 원본 글꼴을 공급했을 때 세 수식이 CanvasKit glyph replay로 그려졌다. 통합 PR은 공통 검증과 최신 head CI를 마친 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9812](https://github.com/edwardkim/rhwp/pull/9812) · seo-rii |
| 원 head | `5fc601b9ed9139c1bd3b0fccb95e99d2dcc9d106` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `2181f197d8da`, `cba624a5d0fb`, `36268f52b01d`, `031ee5e79e8d`, `30d8d926a69f`, `05c2422ade9a`, `92f99522539d`, `32a2b24463be` |
| 접수 상태 | Open · reviewer `jangster77` |

## 변경과 검토 범위

바탕체의 serif 대체 프로그램과 탭 전후 글줄 위치를 확인한다. 수식 글꼴 설치 유무와 stroke의 변화도 점검한다.

## 검증 입력과 증적

이전 파일명에 2020이 들어간 PDF의 Creator는 Hwp 2022였다. 두 문서를 데스크톱 한컴 2024 13.0.0.4225의 Hancom PDF Print로 다시 출력했다.

## 실제 Studio 검증


통합 후보의 fresh WASM을 Vite에서 제공하고 응답 바이트의 SHA-256을 확인했다. 독립 한컴 2024 `Hancom PDF` Print와 대조했다.

| 입력 1쪽 | Native | fresh WASM 내보내기 | 실제 Studio Canvas2D Print | 실제 Studio CanvasKit software Print |
| --- | ---: | ---: | ---: | ---: |
| lseg-05-tab.hwp | 100.00% | 100.00% | 100.00% | 100.00% |
| eq-01.hwp | 100.00% | 100.00% | 99.53% | 99.53% |

글꼴 준비 검사의 첫 실행은 문서 열기에서 로컬 글꼴 선택 대화상자에 응답하지 않아 브라우저 프로토콜 시간 초과로 끝났다. 재실행에서 기존 UI의 “대체 글꼴로 보기”를 선택하고 명조 대체·원래 서체 우선·나중에 등록한 로컬 글꼴·Canvas2D 복귀를 확인했다. 원본 문서 바이트 보존과 첫 글꼴 요구 목록 공유 검사도 통과했다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md) · [탭 Native TSV](../assets/seo_rii_9599_9832_20261204/pr9812/tab/native/silhouette.tsv) · [탭 fresh WASM TSV](../assets/seo_rii_9599_9832_20261204/pr9812/tab/wasm/silhouette.tsv) · [수식 Native TSV](../assets/seo_rii_9599_9832_20261204/pr9812/equation/native/silhouette.tsv) · [수식 fresh WASM TSV](../assets/seo_rii_9599_9832_20261204/pr9812/equation/wasm/silhouette.tsv) · [CanvasKit 수식 review](../assets/seo_rii_9599_9832_20261204/pr9812/equation/canvaskit-default/review-001.png) · [overlay](../assets/seo_rii_9599_9832_20261204/pr9812/equation/canvaskit-default/overlay-001.png) · [Hancom PDF 인쇄 영수증·파일 해시](../assets/seo_rii_9599_9832_20261204/hancom-print-provenance.json)

- [검증 입력](../../../samples/lseg-05-tab.hwp) · [한컴 Print PDF](../../../pdf/issue7688/hancom-print/lseg-05-tab-2024.pdf)
- [검증 입력](../../../samples/eq-01.hwp) · [한컴 Print PDF](../../../pdf/issue7688/hancom-print/eq-01-2024.pdf)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.

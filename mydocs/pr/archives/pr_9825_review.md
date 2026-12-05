# PR #9825 검토 — CanvasKit 페이지 재생 해시 인코딩

## 최종 판정

**승인.** 같은 실제 페이지 트리의 BLAKE3 해시가 일치했고, 인코딩 구간의 CPU 시간이 감소했다. 실제 CanvasKit 수식의 화면·인쇄 PNG도 동일했다. 통합 PR은 공통 검증과 최신 head CI를 마친 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9825](https://github.com/edwardkim/rhwp/pull/9825) · seo-rii |
| 원 head | `9c0e4361ee204315c0db8ac88a09b3933e0244fa` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `5cd482776090` |
| 접수 상태 | Open · reviewer `jangster77` |

## 변경과 검토 범위

문자열을 묶어서 UTF-8로 인코딩하는 경로에 대해 동일 digest와 입력 변경 감지를 확인한다.

## 검증 입력과 증적

페이지 표시와 인쇄 출력의 바이트 동일성을 확인하고 성능 지표를 실행 환경과 함께 기록한다.

## 집중 검사 결과

기준 `devel`과 통합 후보에서 동일한 Print 페이지 트리를 처리했다. `lseg-05-tab.hwp`에서 해시 CPU 시간 중앙값은 15.83ms에서 8.43ms로, `eq-01.hwp`에서는 24.61ms에서 13.13ms로 줄었다. 두 입력 모두 256비트 해시가 일치했다. 15회씩 11배치를 교대로 실행했으며 문서 열기와 트리 생성은 측정 시간에서 제외했다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md) · [동일 레이어 CPU 측정](../assets/seo_rii_9599_9832_20261204/pr9825/fingerprint-cpu.json) · [실제 브라우저 픽셀 비교](../assets/seo_rii_9599_9832_20261204/pr9825/studio-performance-pixel-comparison.json)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.

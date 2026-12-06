# PR #9814 검토 — 글상자의 인쇄 경계와 겹침 진단

## 최종 판정

**승인.** Native 겹침 진단 회귀에서 글상자의 인쇄 경계와 대조군을 확인했다. 통합 PR은 공통 검증과 최신 head CI를 마친 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9814](https://github.com/edwardkim/rhwp/pull/9814) · seo-rii |
| 원 head | `3902b89cba0e2aedec74a4d2bc1b236b37d789e6` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `b09abe1a73e1` |
| 접수 상태 | Open · reviewer `jangster77` |

## 변경과 검토 범위

실제 인쇄되는 글상자 범위를 사용해 셀 안의 글자와 겹침을 검출한다. 인접하거나 범위 밖인 글자는 대조군으로 확인한다.

## 검증 입력과 증적

진단 결과와 인쇄 레이아웃의 경계를 함께 확인한다.

## 기하와 겹침 진단

최소 글꼴 환경에서 `layout_anomaly_text_overlap_contract` 12건이 통과했다. 좁은 인쇄 clip 밖 누락, 확장 clip 포함, clip 미지정 대조군, 공개 HWP의 실제 진단을 검사했다. 변경 소비자는 겹침 진단이다. 인쇄 함수가 쓰던 클립을 읽으므로 이 변경에서 그리는 픽셀은 동일하다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.

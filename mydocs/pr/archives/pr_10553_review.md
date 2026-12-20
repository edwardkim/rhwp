# PR #10553 검토 — 쪽 기준 자리차지 표 뒤 저장 줄 기준 유지

## 최종 판정

**승인.** 통합 후보의 Native와 fresh WASM 52쪽 전체에서 원 PR 수치를 보존했다. 최종 최소 글꼴 전체 회귀 15,649건, Native Skia 4,262건, 보호문서 5,264쪽의 무하락 검증을 완료했다. 원 기여를 그대로 통합했으며 이 PR을 위한 별도 메인터너 보정은 필요하지 않았다.

- [원 PR #10553](https://github.com/edwardkim/rhwp/pull/10553), 원 head `216d3e84a90118a935730343438bea39965a4ef7`.
- 통합 기준 devel `98bac0608836f49db8719ac246f0b80b17f98f6c`.
- 원 기여의 두 커밋을 원래 순서로 적용했다.

## 원인과 코드 검토

쪽 기준 자리차지 표 뒤의 저장 줄 vpos 사다리에서 이전 쪽 기준을 제거하여 표 이후 첫 줄이 본문 위끝으로 돌아갔다. 원 PR은 호스트 끝과 다음 줄 시작이 정확히 연결되는 저장 조건으로 해당 표가 사이 흐름을 밀지 않았음을 판단하고 조판·실제 배치에서 그 기준을 공통 소비하도록 했다. 문단 기준 표·TAC·편집 합성 줄에는 별도의 근거 없이 확장하지 않는다.

제9차 #9226 혼합 TAC 문단의 보정 뒤에도 원 PR의 표지 제목 위치 및 전체 페이지를 다시 검증했다.

## 시각 증적

- 입력 `samples/issue10548/polygraph_research_report.hwp`, 기준 `pdf/issue10548/polygraph_research_report-2020.pdf`. 데스크톱 한컴 2020 11.0.0.9172의 Hancom PDF Print, 52쪽.
- Native 96 DPI·2px raw 실루엣. 원 PR의 2쪽 100.00%, 후보 2쪽 100.00%. 전쪽 최저 99.33%, 공식 두 자리 원 PR 대비 변화 0/52.
- [원 Native TSV](../assets/issue_10548/native/polygraph_research_report_silhouette.tsv) · [통합 후보 Native TSV](../assets/issues-oldest-batch09-20261220/pr10553/native/silhouette.tsv).
- [2쪽 review](../assets/issues-oldest-batch09-20261220/pr10553/native/review_002.png) · [2쪽 overlay](../assets/issues-oldest-batch09-20261220/pr10553/native/overlay_002.png).
- 실제 사용 글꼴 공급은 원문·PDF를 대조하여 필요한 프로그램만 지정했다. 초기 모든 설치 폰트 디렉터리 공급의 WASM 등록량 초과는 측정 완료로 기록하지 않는다.

- fresh WASM 52쪽 최저 99.33%, 43쪽 100.00%, 원 PR 공식 두 자리 수치 대비 변화 0/52. [원 WASM TSV](../assets/issue_10548/wasm/polygraph_research_report_silhouette.tsv) · [후보 WASM TSV](../assets/issues-oldest-batch09-20261220/pr10553/wasm/silhouette.tsv).
- [2쪽 WASM review](../assets/issues-oldest-batch09-20261220/pr10553/wasm/review_002.png) · [2쪽 WASM overlay](../assets/issues-oldest-batch09-20261220/pr10553/wasm/overlay_002.png).

## Merge 후 contributor PR comment 계획

최종 통합 결과와 원 PR 제출값의 전쪽 비교, 독립 Print 출처와 통합 검토 문서·CI 링크를 명시한다. merge SHA에 고정한 2쪽 Native 및 WASM review·overlay를 Markdown 이미지로 첨부한 뒤 API로 게시 결과를 확인한다. 원 PR의 해당 자리차지 표 개선에 감사하는 존댓말로 검토 결과를 남긴다.

# PR #9924 검토 — 변경 추적이 있는 문단의 저장 줄

## 최종 판정

**메인터너 보정 후 수용 가능.** 최신 원본의 Native·fresh WASM 전쪽과 두 형식의 반복 저장을 확인했다.

## 접수와 변경 범위

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9924](https://github.com/edwardkim/rhwp/pull/9924), seo-rii |
| 원 head | `cd9b2c4629f693f0e12945b2d994c354c7a2722d` |
| 적용 순서 | 두 번째, 코드 `042f0aaca5`, 증적 `07ad724d82`, 충돌 없음 |
| 통합 기반 | `17f53cd2288ce56abdc6205ec50e9253919dea22` |
| 렌더링 실측 소스 | `c2f056ef47e591be6093e370bcb380df8c1bbd78` |
| 관련 사항 | #5169의 기존 종료 상태 유지 |

이어 붙인 문단의 저장 줄을 첫 문단이 소유하면 줄 시작을 표시되는 UTF-16 문자 위치로
옮긴다. 줄 소유가 불명확하거나 페이지·단 경계를 넘으면 기존 재조판 경로를 사용한다.
표지 3줄, 본문 2쪽의 4개 문단, 인라인 탭 2개 및 변경 이력 원본 보존을 확인한다.
[원 PR 검증 기록](../assets/issue_5169_saved_viewtext_rows/README.md)

## 원본 시각 검증

최신 원 PR head의 공개 입력은 `samples/issue5169_viewtext_changetracking.hwp`다. 같은 HWP를
데스크톱 한컴 2020 `11.0.0.9172`의 `Hancom PDF`로 한 쪽씩 인쇄했다. 전체 6쪽이다.
원 PR 제출 수치는 그 PR의 보관 인쇄본과 대조했다.
[MCP 출력 영수증](../assets/integration_9837_9924_20261206/viewtext/latest-original-print-receipt.json)

최신 인쇄본의 HCI Poppy 제목은 굴림 프로그램으로 그린 뒤 윤곽에 굵기를 적용한다.
표지 글리프의 윤곽·전진폭을 대조하고, 해당 글꼴 공급에서는 일반체 HCI Poppy 전진폭을
유지하도록 보정했다. 같은 원본·새 인쇄본·글꼴 공급에서 Native 1쪽이 94.78%에서 99.97%로 올랐고, 전체 6쪽
최저값은 Native 99.97%, fresh WASM 99.99%다. 보관 인쇄본 기준 Native는 원 PR head와 통합 후보의
PNG가 6쪽 모두 같았고 최저값은 99.58%다. 보관 인쇄본 기준 fresh WASM은 통합 재검증에서
6쪽의 PNG와 최저값 99.87%를 유지했다.
[공급 설정](../assets/integration_9837_9924_20261206/viewtext/print-gulim-font-environment.json) · [글꼴 대조](../assets/integration_9837_9924_20261206/viewtext/latest-original-print-font.json)

- 최신 인쇄본 Native 1쪽 [검토](../assets/integration_9837_9924_20261206/viewtext/latest-original/native/review-001.png) · [겹침](../assets/integration_9837_9924_20261206/viewtext/latest-original/native/overlay-001.png) · [전쪽 TSV](../assets/integration_9837_9924_20261206/viewtext/latest-original/native/silhouette.tsv)
- 같은 조건의 보정 전 Native 1쪽 [검토](../assets/integration_9837_9924_20261206/viewtext/latest-original/native-before/review-001.png) · [겹침](../assets/integration_9837_9924_20261206/viewtext/latest-original/native-before/overlay-001.png) · [전쪽 TSV](../assets/integration_9837_9924_20261206/viewtext/latest-original/native-before/silhouette.tsv)
- 최신 인쇄본 Native 2쪽 [검토](../assets/integration_9837_9924_20261206/viewtext/latest-original/native/review-002.png) · [겹침](../assets/integration_9837_9924_20261206/viewtext/latest-original/native/overlay-002.png)
- 최신 인쇄본 fresh WASM 1쪽 [검토](../assets/integration_9837_9924_20261206/viewtext/latest-original/wasm/review-001.png) · [겹침](../assets/integration_9837_9924_20261206/viewtext/latest-original/wasm/overlay-001.png) · [전쪽 TSV](../assets/integration_9837_9924_20261206/viewtext/latest-original/wasm/silhouette.tsv)
- 최신 인쇄본 fresh WASM 2쪽 [검토](../assets/integration_9837_9924_20261206/viewtext/latest-original/wasm/review-002.png) · [겹침](../assets/integration_9837_9924_20261206/viewtext/latest-original/wasm/overlay-002.png)
- 원 PR 보관 인쇄본 [Native 전쪽 TSV](../assets/integration_9837_9924_20261206/viewtext/archived-reference/native/silhouette.tsv) · [fresh WASM 전쪽 TSV](../assets/integration_9837_9924_20261206/viewtext/archived-reference/wasm/silhouette.tsv)

HWP와 HWPX 각각에서 `edit replace-text --verify`로 두 번 편집·저장했다. 재열기 검증 차이는
네 번 모두 0건이고, 마지막 저장본은 두 형식 모두 6쪽을 유지했다.

## 공통 검사

변경 추적 표시, 저장 줄 소유, HWPX 문단 구조의 집중 검사 7건이 통과했다. 최소 글꼴 환경에서
Rust 전체 회귀는 14,647건 통과, 45건 건너뜀이다. 최신 후보의 보호 문서 4,046쪽은 정본값과 일치했다.
[보호 문서 전쪽 비교](../assets/integration_9837_9924_20261206/protected/comparison.tsv)

# [PR #11333](https://github.com/edwardkim/rhwp/pull/11333) 외부 기여 11건 통합 검토

## 최종 판정

**승인**. [개별 판정과 보정 근거](../assets/open_20261231/README.md)를 검토했다. 원본을 그대로 수용한 3건과 메인터너 보정을 포함한 8건을 구분했다. 제출한 코드 [`31b435f56a`](https://github.com/edwardkim/rhwp/commit/31b435f56a0b9c2a6e622eb480ea980e90cc7588)의 기준은 [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa)이다.

- 표가 넘어가는 위치, 그림 뒤 문단 간격, 구형 수식의 글리프와 직접 PDF의 그림 표시에 대한 재현 조건을 개별 검토 기록에 남겼다. [#11239의 중복 적용 점검](pr_11239_review.md)에서 앞서 적용된 다섯 패치를 제외했다.
- [#10922의 편집·접근성과 인쇄 검토](pr_10922_review.md) 및 [#11247의 붙여넣기 검토](pr_11247_review.md)에서 편집 후 상태와 다시 열었을 때의 결과를 구분했다.
- 전체 회귀 17,235건 통과, 43건 건너뜀. 보정 후 macOS Skia 라이브러리 본체 3,856건과 CI 21개 모듈 235건, Ubuntu 5개 모듈 82건, 워크스페이스 Clippy, 보호값 갱신 뒤 Visual Sweep 검사 294건을 확인했다.

## 시각 검증

[전쪽 표](../assets/open_20261231/pages.tsv)에서 Native와 fresh WASM 각 112종 6,678쪽의 최저는 각각 98.13%, 98.11%다. [원 제출표와 차이 난 1,094행](../assets/open_20261231/submitted-decreases.tsv)을 포함한 [동일 조건 재측정 7,300행](../assets/open_20261231/originals.tsv)에 하락은 없다. [기준판보다 낮은 8행](../assets/open_20261231/devel-decreases.tsv)의 선·간격 차이도 별도로 검토했다.

작은 수식의 프라임 위치를 보정한 뒤 [Native 2,059쪽](../assets/open_20261231/native-retest.tsv)을 다시 측정했다. 9pt 1쪽은 99.41%에서 99.43%로 올라 원 PR 재측정값에 도달했다. [보호 문서](../assets/open_20261231/protected.tsv) 5,264행 중 [농업직업교육 보고서 4행](../assets/open_20261231/differences.tsv)을 상향하고 나머지는 유지했다.

## 코드 CI와 남은 조건

코드 커밋 [`31b435f56a`](https://github.com/edwardkim/rhwp/commit/31b435f56a0b9c2a6e622eb480ea980e90cc7588)에서 7개 워크플로가 성공했다. 상태 검사 36건 성공, 6건 건너뜀을 확인했다. [최종 정책 판정](https://github.com/edwardkim/rhwp/actions/runs/53162020020)도 통과했다.

[Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/53157981426) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/53157981385) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/53157981485) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/53157981463) · [CI](https://github.com/edwardkim/rhwp/actions/runs/53157981525) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/53157981429) · [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/53157981186)

작업지시자의 병합·후속 처리 승인을 받았다. 문서 전용 커밋의 필수 검사와 CI 재사용 판정, 실제 병합 및 원 PR 11건과 이슈 7건의 종료 확인이 남았다.

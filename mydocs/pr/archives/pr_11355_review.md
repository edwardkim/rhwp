# PR #11355 자체 검토 — 문단 편집 후의 표 분할과 그림 이월

[통합 PR #11355](https://github.com/edwardkim/rhwp/pull/11355) · [8건별 검토와 반영 범위](pr_11255_report.md) · [쪽별 대조와 로컬 검증](../assets/edit-flow-11228/README.md)

## 판정

기여자 turbobit의 21개 커밋과 보정·검토 4개 커밋을 보존해 병합하는 데 동의한다. 검증한 코드 후보는 `e47caf24d8d1741fb595ccf9befa065f33199273`다. 원 PR 8건의 CI가 각각 성공했고 작업지시자가 검사 통과를 조건으로 병합을 승인했다. 문서 커밋의 필수 검사와 직전 병합 가능 여부를 다시 확인한다.

## 충돌과 보정 확인

- [#11314](https://github.com/edwardkim/rhwp/pull/11314)의 `0dc56c8d3a53`은 기여자가 `13600a8811f2`를 병합한 커밋이다. `height_measurer.rs`에서 기여자는 표 안의 줄 변경을 변수로 두고, 통합본은 병합 칸 재조판을 먼저 검사한다. 둘 다 병합 칸이 다시 감겼거나 편집으로 표의 저장 줄이 무효화될 때만 해당 분기에 들어간다. 원 기능 3개 커밋을 유지하고 병합 커밋을 중복 적용하지 않았다.
- 표의 첫 조각을 재열기까지 지키고 위아래 캡션을 이미 예약한 경우 행 분할을 살렸다. [연속 표](pr_11314_review.md), [그림 아래 글줄](pr_11304_review.md), [위 간격이 있는 본문](pr_11311_review.md)에 보정 전후와 검증 범위를 기록했다.
- 검증 중 추가된 [#11337](https://github.com/edwardkim/rhwp/pull/11337)과 [#11348](https://github.com/edwardkim/rhwp/pull/11348)은 각각 커닝과 PDF 가져오기를 바꿨다. 겹치는 두 파일에서 수정한 줄은 분리돼 있다. `add2010fe8b6` 기준 병합 트리 `e09fb9fef38d5b33fb7a8f5797d0405057d49598`에 양쪽 파일 변경이 모두 유지됐다. 리뷰어 미지정 PR 11256·11271·11319·11331·11332·11335와의 개별·누적 검사까지 25회가 성공했다.

## 실행 결과

로컬 집중 139건, nextest 17,263건, Native Skia 4,273건이 통과했다. 주 문서 54쪽과 보호 문서 2,632쪽을 각각 Native·fresh WASM으로 검사했다. [원 PR별 비교 및 겹침 이미지 목록](../assets/edit-flow-11228/panels/files.tsv)과 [쪽별 지표](../assets/edit-flow-11228/panels/compare.tsv)를 함께 남겼다.

[Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/53252214027) · [CI](https://github.com/edwardkim/rhwp/actions/runs/53252214091) · [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/53252212514) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/53252214053) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/53252214060) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/53252213978)

코드 후보의 워크플로 6개가 성공했다. 상태 검사는 성공 32건, 생략 8건, 중립 1건이다. [CodeQL 종합 표시](https://github.com/edwardkim/rhwp/runs/164922593257)는 기준판의 Actions·JavaScript/TypeScript·Python 구성을 대조할 수 없었다. 해당 경로의 변경은 없고 Rust를 포함한 언어별 작업은 모두 성공했다. [렌더링 결과](https://github.com/edwardkim/rhwp/pull/11355#issuecomment-8299909092)에서 직접 PDF 대 호환 PDF 3쪽, Canvas 3쪽과 CanvasKit 전환 8건이 통과했다. 브라우저 대 호환 PDF 4쪽의 참고 경고는 0건이다.

병합 뒤 nextest 실행 시간 게시 결과를 확인하고 원 PR마다 검토 결과와 증적을 전달한다. 각 요청과 이슈 상태를 확인한 뒤 종료한다.

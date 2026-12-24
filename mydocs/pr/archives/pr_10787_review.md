# PR #10787 통합 검토 — 표 조판·HWPX 저장·편집과 기존 이슈 10건

## 최종 판정

**메인터너 보정 후 수용 가능.** 원 PR의 변경 10건과 기존 이슈 10건을 반영했다. 병합 전 문서 후행 커밋의 필수 검사와 원 head를 다시 확인한다.

## 원 PR별 검토

[#10764](pr_10764_review.md) · [#10766](pr_10766_review.md) · [#10767](pr_10767_review.md) · [#10769](pr_10769_review.md) · [#10770](pr_10770_review.md) · [#10772](pr_10772_review.md) · [#10773](pr_10773_review.md) · [#10775](pr_10775_review.md) · [#10776](pr_10776_review.md) · [#10778](pr_10778_review.md)

#10764에서는 빈 누름틀 뒤 본문의 이탈과 가운데 정렬 행 높이를 보정했다. #10775의 #10739는 원본 사진의 잘린 열과 JPEG 띠별 품질을 보정했다. #10778은 원본을 한컴 2024에서 다시 인쇄해 기준을 보완했다. 나머지 7건은 검증 후 승인했다.

## 통합 검증

기준 `9d2e46f571a807911d75e774b0126846f0c8a79e` · 코드 head `cd4ceed1139ddc6681abef1effe93f52d0ec24fd`

성공 34건, 생략 7건, 중립 0건을 확인했다. [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/51671201935) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51671202107) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51671202050) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51671202220) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51671201971) · [CI](https://github.com/edwardkim/rhwp/actions/runs/51671202056)

[CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51671200556)의 `pull_request_target` 실행은 작업 시작 전에 실패했다. 코드 head의 PR 검사에서는 별도 전체 실행이 수행됐다. 통합 판단에 사용한 검사는 위 실행과 GitHub 체크 목록이다.

[완료 이벤트의 정책 판정](https://github.com/edwardkim/rhwp/actions/runs/51674428836)에서 이 head의 검사 성공을 확인했다.

- [개별 이슈 분석과 전쪽 결과](../assets/oldest-batch34-20261225/README.md) · [입력·해시](../assets/oldest-batch34-20261225/inputs.json) · [원 커밋 대응](../assets/oldest-batch34-20261225/cherry-pick.json)
- [회귀와 Skia 검증](../assets/oldest-batch34-20261225/local-validation.json)에서 전체 nextest 16,058건과 Skia 통합 21개 모듈 220건이 통과했다. nextest 43건은 제외했다. 별도 clipping 검사는 원본 92개를 확보하지 못해 미검증으로 남겼다.
- [보호문서 5,264쪽](../assets/oldest-batch34-20261225/protected-bands.tsv)의 최저값은 Native 98.81%, fresh WASM 98.82%였다. 공식값 미달은 0쪽이다.
- [원본과 합성본의 전쪽 수치](../assets/oldest-batch34-20261225/10775/independent-inputs.json)에서 #10739 원본 5쪽은 Native 99.75%, WASM 99.74%로 개선됐다. 별도 합성본은 해당 쪽에서 모두 100.00%다.

## 후속 처리

#6757·#8114·#10119·#10762와 #10737~#10741·#10765·#10768·#10771·#10774는 병합 SHA와 재현 근거를 게시하고 종료한다. #8127·#8992·#9663·#10385·#10426·#10759는 검증한 범위와 남은 조건을 기록한다. 원 PR은 각 검토 결과와 해당 증적을 게시하고 리뷰 요청을 정리한 후 종료한다.

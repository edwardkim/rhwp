# PR #10805 통합 검토 — 클립보드·수식·인쇄·인라인 표와 기존 이슈 6건

## 최종 판정

**메인터너 보정 후 수용 가능.** 검증 코드 `7dc3794c35b69893d16ed3f3f57a2a457809b1e3`과 증적을 합친 CI head `a699e99a599ebfbce637e1080724077fc7ef526a`를 확인했다. 병합 전 후행 문서 커밋의 검사와 원 PR head를 다시 확인한다.

## 원 PR별 검토

[PR #10805](https://github.com/edwardkim/rhwp/pull/10805) · [#10783](pr_10783_review.md) · [#10784](pr_10784_review.md) · [#10785](pr_10785_review.md) · [#10786](pr_10786_review.md)

#10783과 #10784는 승인했다. #10785는 기존 인쇄 띠별 RGB 입력을 보존하도록 충돌을 해소했다. #10786은 전쪽 TSV 5개의 줄 끝을 통일했다. 원 PR별 검토 문서에는 원 head, 적용 순서, 보정 커밋과 실제 검증 결과를 남겼다.

## 통합 검증

`a699e99a599ebfbce637e1080724077fc7ef526a`의 검사 결과는 성공 34개, 생략 7개, 중립 0개다. [CI](https://github.com/edwardkim/rhwp/actions/runs/51709584389) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51709584254) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51709584088) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51709584375) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51709584255) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/51709584093)

[실행 기록](../assets/oldest-batch35-20261225/local-validation.json) · [입력과 공급 해시](../assets/oldest-batch35-20261225/inputs.json) · [원 커밋 대응](../assets/oldest-batch35-20261225/cherry-pick.json) · [이슈별 분석](../assets/oldest-batch35-20261225/README.md)

- 전체 회귀 16,085건, Native Skia 라이브러리 4,037건, 모듈 21개 220건이 통과했다. 전체 회귀 43건과 라이브러리 11건은 제외됐다. Studio 3,076건, HwpCtrl 36건과 WASM 자체 검증 101건을 확인했다.
- [보호문서 5,264쪽](../assets/oldest-batch35-20261225/protected-bands.tsv)의 최저는 Native 98.81%, WASM 98.82%였다. 공식값보다 낮은 쪽은 없었다. [최적화판 비교](../assets/oldest-batch35-20261225/optimized-wasm.json)에서도 보호문서 전쪽과 대상 문서 94쪽의 PNG 및 TSV가 일치했다.
- #10784·#10786에서 원 head와 최종 후보를 같은 환경에서 비교한 [146쪽](../assets/oldest-batch35-20261225/origin-comparison.json)의 PNG와 TSV가 일치했다. #10786의 원본 두 개는 인쇄본과 같은 39쪽, 32쪽으로 정리됐다.
- [#8556 재검증](../assets/oldest-batch35-20261225/8556/analysis.md)에서 그림 좌우 조각의 높이를 중복 차감하던 회귀를 보정했다. 5쪽과 33·34번 경계를 복원했고 표의 본문 초과는 0건이었다.

[CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51709584065)의 최초 실행은 시작 단계에서 실패했다. 통합 판단에는 같은 head의 각 실제 검사와 최종 체크 결과를 사용했다.

## 후속 처리

#10779~#10782·#10788~#10790은 병합 SHA와 확인한 결과를 게시하고 종료한다. #7944·#8992·#10384는 반영한 범위와 남은 확인 조건을 기록한다. 원 PR 4건의 지정 리뷰로 증적을 게시하고 원 PR을 종료한다.

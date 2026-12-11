# PR #10198 검토

## 최종 판정

**승인.** 경찰대학 보고서 118쪽을 Native와 최적화 브라우저 WASM에서 확인했고, 나뉜 표와 후속 문단의 배치 개선을 재현했다. 보호 문서 전쪽 대조에서 새 하락·누락은 0건이다. 작업지시자가 이번 네 PR의 기존 보호값 차이와 원 커밋 병합·후속 처리를 승인했다. [공통 보호 문서 대조](pr_10123_review.md#보호-문서-대조) [#10198](https://github.com/edwardkim/rhwp/pull/10198)

## 확인 결과

- 작성자 planet6897. 미지정 상태에서 리뷰어를 `edwardkim`으로 배정하고 API로 재확인했다. 원 head `7aabb2cf0f0ea5eaf4538cd0d0de5405ad8ab08c`, 최신 devel `eff4f9b5ee`와 충돌 0건. [필수 CI](https://github.com/edwardkim/rhwp/actions/runs/48714281913)
- 저장 줄과 표 높이에서 앞뒤 조각 컷을 계산해 조판과 실제 배치에 연결하는 경로를 확인했다. 입력 HWP `0c886ec8a508…`와 독립 한컴 2020 Print PDF의 바이트 및 118쪽을 확인했다.
- 병합 검증 커밋 `2ca0f83cd3`에서 43쪽 Native 99.98%를 확인했다. 최신 devel의 같은 쪽은 7.30%였다.
- 첫 비교에서 빠뜨린 저자의 한양견명조 대체 환경을 적용해 112쪽 99.65%를 재현했다. 환경 지정 전 112쪽의 최신 devel·후보 PNG는 바이트 단위로 같았고 두 점수는 95.38%였다. 같은 대체 설정으로 다시 산출한 후보 Native 전 118쪽의 최저는 98.65%(65쪽)였다.
- 같은 후보의 최적화 브라우저 WASM에서 43쪽은 7.12% → 99.96%, 전 118쪽 최저는 98.41%(65쪽)였다. 112쪽은 최신 devel과 후보의 PNG가 같다(99.81%).
- 원 head CI에서 기본 회귀 Archive A–E와 Native Skia 광범위 회귀가 모두 성공했다. 집중 검사 7건에서 첫 조각, 이어받기, 마지막 행과 후속 문단의 소속을 확인했다.

## 병합 및 후속 처리

- 원 PR [10198](https://github.com/edwardkim/rhwp/pull/10198)의 승인 리뷰는 원 커밋 `7aabb2cf0f0ea5eaf4538cd0d0de5405ad8ab08c`에 제출했다. 병합 직전 `devel`은 `b207471f95a2802a50cddcdf7ab63e0d8fd7a178`였다.
- 일반 병합 결과는 [`15f3462958`](https://github.com/edwardkim/rhwp/commit/15f3462958d30743efcb152d979cc1b4b86e06ed)이며 로컬에서 시뮬레이션한 트리 `bde3334d141047088ff47752e4cc671af131d1b8`와 일치했다. [네 PR의 검증 근거](../assets/planet6897-20261211/README.md)
- 연결 이슈 [#8485](https://github.com/edwardkim/rhwp/issues/8485)는 병합 후 GitHub에서 완료로 닫힌 상태를 확인했다.

## Merge 후 contributor PR comment 계획

저장된 줄 정보를 사용해 표 조각과 본문 글줄이 한컴과 같은 쪽에 배치되는 것을 확인했습니다. 보고서 43쪽은 Native 7.30%→99.98%, WASM 7.12%→99.96%였습니다. 118쪽 전체의 최저는 Native 98.65%·WASM 98.41%였습니다. 원 PR에는 병합 SHA와 정확한 head의 필수 CI, 집중 검사 7건의 결과를 적는다. 제출 비교 그림은 이 원 PR의 병합 커밋에서 review 및 overlay를 함께 연결한다. 연결 이슈에는 해결 근거와 같은 비교 자료를 게시한다.

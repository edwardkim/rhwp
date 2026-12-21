# PR #10571 검토 — 행의 가운데 조각·앵커 오프셋·중첩 행 원장

## 최종 판정

**승인 — #10555의 실제 30쪽 조판과 보호문서 검증 완료.** 원 PR의 신규 회귀와 최종 통합의 Native·fresh WASM 전쪽 검사를 통과했으며 추가 메인터너 보정이 필요하지 않았다.

## 접수 정보

원 PR [#10571](https://github.com/edwardkim/rhwp/pull/10571), 작성자 `planet6897`, 원 head `1a0f60db7ef2136385dcb408150f10c73f21b8d4`, 고정 devel `a9d15578607feb54139c52fb5f0808f01454e95c`. 관련 이슈는 #10555다. 원 CI 성공과 리뷰어 `jangster77` 지정을 확인했다. 여섯 커밋을 #10570 뒤에 순서대로 체리픽했다. 78개 커밋의 통합 리베이스는 충돌 없이 완료했다. 첫 기여자에 해당하지 않는다.

## 변경 및 검증 범위

- 14·15쪽 가운데 조각은 선언보다 내용이 긴 일반 행의 실제 저장 내용 컷으로 상자를 닫아 가운데 정렬의 불필요한 빈 띠를 제거한다.
- 23쪽은 앞 쪽에서 이어진 표 조각 뒤 선방출 앵커가 이번 쪽에 남을 때만 넘어온 표의 문단 기준 세로 오프셋을 소진한다. 같은 쪽에서 시작한 표와 함께 이동하는 앵커는 기존 오프셋을 유지한다.
- 27·28쪽 중첩 표의 저장 재시작 칸이 있는 행은 선언 높이의 실제 수용분을 원장 잔여에서 차감한다. 자리차지 표 뒤의 마지막 빈 문단은 표 바깥 상자가 저장 vpos에서 닫으면 줄 상자를 유지한다.
- 편람 327쪽의 회귀를 방지하기 위해 행 전체 내용을 저장 물리 프레임별 컷의 합으로 측정한다. 편람 전체 정본 검사를 포함한다.

원 PR의 새 회귀는 전체 30쪽 수, 가운데 조각 첫/끝 글줄의 안 여백 관계, 23쪽의 본문 위끝 및 바깥 여백 관계, 중첩 행 두 조각의 선언 합과 마지막 빈 줄 상자를 확인한다. #6143 및 #9060의 기존 반대 조건 회귀도 전체 검사에 포함한다. 원 PR에서 참고로 든 `156555538`의 Hwp 2022 기준은 공식 시각 판정 자료로 사용하지 않는다.

원본 `samples/issue10555/artist_rights_act_comparison.hwp`와 원 PR의 `pdf/issue10555/artist_rights_act_comparison-2020.pdf`를 사용한다. `pdfinfo`의 `Hwp 2020 11.0.0.9172`, `Hancom PDF 1.3.0.550`, A4 가로 전 30쪽을 확인했다. 독립 데스크톱 Print를 유지한다. #10570까지 적용한 직전 Mac 후보의 실측 최저는 Native 27.87%, WASM 28.35%였다. [접수 및 기준 재현](../assets/issues-oldest-batch11-20261220/pr10571/intake-and-base-reproduction.json).

## 원 PR 제출값과 통합 후보

96dpi raw 실루엣 기준 Native 30쪽 최저 99.89%, fresh WASM 30쪽 최저 99.90%로 원 PR 대비 하락 0쪽이고 98% 미만 0쪽이다. Native 제출 TSV와 통합 TSV는 SHA-256까지 같으며 WASM은 1쪽 99.96%→100.00%, 5쪽 99.89%→100.00%, 6쪽 99.94%→100.00%, 7쪽 99.92%→100.00%, 8쪽 99.99%→100.00%, 10쪽 99.89%→100.00%, 11쪽 99.92%→100.00%, 12쪽 99.93%→100.00%, 13쪽 99.95%→100.00%로 상승했다.

| 쪽 | 이전 Native | 원 Native | 통합 Native | 이전 WASM | 원 WASM | 통합 WASM |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 34.73% | 100.00% | 100.00% | 35.42% | 100.00% | 100.00% |
| 15 | 33.22% | 100.00% | 100.00% | 33.42% | 100.00% | 100.00% |
| 23 | 27.87% | 100.00% | 100.00% | 28.35% | 100.00% | 100.00% |
| 27 | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% | 100.00% |
| 28 | 68.38% | 99.89% | 99.89% | 68.57% | 99.90% | 99.90% |
| 29 | 57.22% | 100.00% | 100.00% | 57.30% | 100.00% | 100.00% |
| 30 | 95.38% | 100.00% | 100.00% | 95.42% | 100.00% | 100.00% |

- [NATIVE 전쪽 TSV](../assets/issues-oldest-batch11-20261220/pr10571/native/silhouette.tsv) · [원 제출값과 이전 후보 비교](../assets/issues-oldest-batch11-20261220/pr10571/native/comparison.json)
- [WASM 전쪽 TSV](../assets/issues-oldest-batch11-20261220/pr10571/wasm/silhouette.tsv) · [원 제출값과 이전 후보 비교](../assets/issues-oldest-batch11-20261220/pr10571/wasm/comparison.json)

- 14쪽 [Native review](../assets/issues-oldest-batch11-20261220/pr10571/native/review_014.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/native/overlay_014.png) · [WASM review](../assets/issues-oldest-batch11-20261220/pr10571/wasm/review_014.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/wasm/overlay_014.png)
- 15쪽 [Native review](../assets/issues-oldest-batch11-20261220/pr10571/native/review_015.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/native/overlay_015.png) · [WASM review](../assets/issues-oldest-batch11-20261220/pr10571/wasm/review_015.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/wasm/overlay_015.png)
- 23쪽 [Native review](../assets/issues-oldest-batch11-20261220/pr10571/native/review_023.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/native/overlay_023.png) · [WASM review](../assets/issues-oldest-batch11-20261220/pr10571/wasm/review_023.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/wasm/overlay_023.png)
- 27쪽 [Native review](../assets/issues-oldest-batch11-20261220/pr10571/native/review_027.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/native/overlay_027.png) · [WASM review](../assets/issues-oldest-batch11-20261220/pr10571/wasm/review_027.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/wasm/overlay_027.png)
- 28쪽 [Native review](../assets/issues-oldest-batch11-20261220/pr10571/native/review_028.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/native/overlay_028.png) · [WASM review](../assets/issues-oldest-batch11-20261220/pr10571/wasm/review_028.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/wasm/overlay_028.png)
- 29쪽 [Native review](../assets/issues-oldest-batch11-20261220/pr10571/native/review_029.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/native/overlay_029.png) · [WASM review](../assets/issues-oldest-batch11-20261220/pr10571/wasm/review_029.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/wasm/overlay_029.png)
- 30쪽 [Native review](../assets/issues-oldest-batch11-20261220/pr10571/native/review_030.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/native/overlay_030.png) · [WASM review](../assets/issues-oldest-batch11-20261220/pr10571/wasm/review_030.png) · [overlay](../assets/issues-oldest-batch11-20261220/pr10571/wasm/overlay_030.png)

14·15쪽 가운데 글줄이 표 위끝부터 아래끝 안에 위치하고, 23쪽 넘어온 표 위끝이 한컴과 일치했다. 27·28쪽 중첩 행과 마지막 빈 줄 및 이어지는 별표의 위치, 29·30쪽 후속 내용 배치를 확인했다. 28쪽에는 일부 표 아래 선과 제목의 미세한 위치 차이가 남지만 원 PR 제출값을 보존했다. 최소 글꼴 전체 회귀 15,696건이 성공했고 새 실물 관계형 회귀 3건을 포함한다. Native Skia 라이브러리 4,037건과 지정 모듈 220건, fmt·Native/WASM Clippy·workspace 빌드 및 Clippy·suite manifest gate를 통과했다.


## 최종 통합 및 후속 처리

최신 정본 보호 Native·fresh WASM 각각 24조건 2,632쪽을 검사하여 기존 공식 TSV 및 이전 후보 PNG를 모두 보존했다. 원 PR 편람 383쪽 Native 제출값도 하락 0쪽이다. [편람 원 PR 비교](../assets/issues-oldest-batch11-20261220/pr10571/handbook-native-comparison.json) · [Native 보호](../assets/issues-oldest-batch11-20261220/protected/native-revalidation-10572.json) · [WASM 보호](../assets/issues-oldest-batch11-20261220/protected/wasm-revalidation-10572.json). 통합 PR 원격 CI 및 병합 후 실제 SHA와 raw 증적을 원 PR에 게시한다.

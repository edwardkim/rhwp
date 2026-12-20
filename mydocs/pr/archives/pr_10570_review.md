# PR #10570 검토 — 저장 글자 높이 전진과 표 쪽 되감김

## 최종 판정

**메인터너 보정 후 수용 가능 — 저장 글자 높이 전진과 표 쪽 되감김 범위의 로컬 검증 완료.** 줄 전진값을 `i64`로 계산하도록 보정하여 기존 경계와 입력값 범위를 보존했다.

## 접수 정보

원 PR [#10570](https://github.com/edwardkim/rhwp/pull/10570), 작성자 `planet6897`, 원 head `b2b1b1d0a8352d1ec0177f1370d06ce7ad8eabf0`, 최종 통합 기준 devel `a9d15578607feb54139c52fb5f0808f01454e95c`. 리뷰어 `jangster77` 지정 후 원 head를 고정했다. 첫 기여자가 아니다. 원 PR CI는 성공·skip 상태로 완료했고 원본 두 커밋을 #10564·#10568 뒤에 순서대로 체리픽하여 기존 11차 이슈 보정 앞에 배치했다. 59개 커밋 리베이스는 충돌 없이 완료했다. 원 PR의 문서 이슈 #322는 별도 저장소의 문서다.

[접수와 원본 해시](../assets/issues-oldest-batch11-20261220/pr10570/intake-and-rebase.json) · [TSV 줄바꿈 정규화와 원본 해시](../assets/issues-oldest-batch11-20261220/pr10570/tsv-normalization.json).

## 변경 내용 및 메인터너 보정

국회입법조사처 보도자료의 표 행 7 안에 줄 0의 저장 좌표 24772, 줄 높이 29844HU, 글자 높이 1300HU, 간격 652HU와 이어지는 줄 1 좌표 26724가 있다. 앞 줄은 사진 높이를 포함한 줄 상자로 저장됐지만 다음 줄은 글자 높이와 간격만 전진했다. 기존 판정은 앞 줄의 아래끝보다 위로 나타난 다음 줄을 저장 쪽 되감김으로 처리해 3쪽으로 나눴다. 원 PR은 앞 줄의 실제 글자 높이 전진과 정확히 일치하는 경우 되감김을 제외한다.

메인터너는 새 부호 검사에서 `LineSeg`의 `i32` 글자 높이 및 줄 간격 합산이 표현 가능한 합을 넘을 수 있음을 확인했다. 기존 줄 높이 전진과 새 글자 높이 전진을 `i64`로 계산해 같은 폭에서 부호와 저장 좌표를 검증하도록 보정했다. 원 PR의 경계 조건과 사용 경로를 유지한다. [보정 분석](../assets/issues-oldest-batch11-20261220/pr10570/maintainer-correction.md).

## 검증 입력 및 결과

HWP 원본 `samples/nars-mediation-conference/notice.hwp`는 한컴오피스 2018 저장본이다. 원 PR의 기준 PDF `pdf/nars-mediation-conference/notice.pdf`는 독립 데스크톱 `Hwp 2024 13.0.0.564`의 `Hancom PDF 1.3.0.404` Print 2쪽으로 확인했다. `pdfinfo`와 원본 SHA-256은 접수 감사에 보존했다. 원 PR이 사용한 독립 기준을 그대로 둔다.

고정 devel의 Native 실제 `info`와 이전 #10568 통합 후보는 모두 3쪽으로 재현됐다. 새 Native 후보는 2쪽이다. 기준 devel의 [2쪽 PNG](../assets/issues-oldest-batch11-20261220/pr10570/base-native/raw-002.png) · [3쪽 PNG](../assets/issues-oldest-batch11-20261220/pr10570/base-native/raw-003.png) · [쪽수 감사](../assets/issues-oldest-batch11-20261220/pr10570/base-page-count.json).

| 쪽 | 원 PR Native | 통합 Native | 원 PR WASM | 통합 WASM |
| --- | ---: | ---: | ---: | ---: |
| 1 | 100.00% | 100.00% | 99.95% | 99.99% |
| 2 | 99.98% | 99.98% | 99.98% | 99.98% |

공식 raw 실루엣(2px) 표시값을 사용한다. 색상 경계 보정 진단값은 별도다. [최종 Native 전체 TSV](../assets/issues-oldest-batch11-20261220/pr10570/native/silhouette.tsv) · [1쪽 review](../assets/issues-oldest-batch11-20261220/pr10570/native/review_001.png) · [1쪽 overlay](../assets/issues-oldest-batch11-20261220/pr10570/native/overlay_001.png) · [2쪽 review](../assets/issues-oldest-batch11-20261220/pr10570/native/review_002.png) · [2쪽 overlay](../assets/issues-oldest-batch11-20261220/pr10570/native/overlay_002.png).

[fresh WASM 전체 TSV](../assets/issues-oldest-batch11-20261220/pr10570/wasm/silhouette.tsv) · [1쪽 review](../assets/issues-oldest-batch11-20261220/pr10570/wasm/review_001.png) · [1쪽 overlay](../assets/issues-oldest-batch11-20261220/pr10570/wasm/overlay_001.png) · [2쪽 review](../assets/issues-oldest-batch11-20261220/pr10570/wasm/review_002.png) · [2쪽 overlay](../assets/issues-oldest-batch11-20261220/pr10570/wasm/overlay_002.png). 두 출력에서 제3세션과 세미나 안내 문단 아래 사진, 사진 아래 문의 문단, 표 아래끝과 NARS 로고가 같은 쪽에 배치됐다. 2쪽의 색상 경계 진단 보정값은 100.00%로 확인하되 공식 판정값 99.98%를 적용했다.

최소 글꼴 전체 회귀 15,696 passed, 43 skipped. 신규 `nars_mediation_text_step_not_rewind` 실물 회귀가 통과했다. Native Skia 라이브러리 4,037건, 지정 모듈 220건, native/wasm Clippy와 workspace build·Clippy가 모두 통과했다. [최신 Rust 검증 기록](../assets/issues-oldest-batch11-20261220/pr10572-rust-wasm-studio-validation.json).

## 최종 통합 및 후속 처리

#10571·#10572 추가 후 기존 Native·fresh WASM 2쪽 PNG와 TSV가 그대로 유지됐다. [최신 Native 주장 재검증](../assets/issues-oldest-batch11-20261220/pr10572-prior-native-claim-revalidation.json) · [최신 WASM 주장 재검증](../assets/issues-oldest-batch11-20261220/pr10572-prior-wasm-claim-revalidation.json). 최신 Native·fresh WASM 보호문서 각각 2,632쪽 및 편람 383쪽 원 PR Native 제출값에는 하락이 없다. [편람 대조](../assets/issues-oldest-batch11-20261220/pr10570/handbook-comparison-final.json). CI·병합 결과는 병합 절차에 따라 기록한다.

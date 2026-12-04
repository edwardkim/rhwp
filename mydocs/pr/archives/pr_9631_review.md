# PR #9631 리뷰

## 통합 후보 검토 · 2026-12-03

**메인터너 보정 후 수용 후보.** 기준 `upstream/devel`은 `ceacbcce3d9a7408a685bc61056f18a61174a9c7`, 실제 검증한 코드 커밋은 `35783c10404e9367eed733b3d8944fb93be8ed27`이다. Native Skia 실행 파일 SHA-256은 `2265cf9e7a4ad98d081404e64fcc8a4c07b4289cd24cc620b77851ee3a5c3cc7`, 새로 빌드한 WASM SHA-256은 `b73f0094e9e64de068218d352acd7cd92278f417fa5e54960d60c7eb223b17e7`이다.

96 DPI Print 보호 문서 23종의 Native·WASM 각 2,023쪽을 재측정했다. 4,046행의 점수와 출력 PNG SHA-256이 기준 devel과 모두 같다. 특별 하한 미달 행은 기존 수용 범위인 Native 216행과 WASM 6행이었다. 새로 측정한 하한·점수·출력 PNG와 정답지 PNG 해시는 행별로 기존에 보관한 TSV와도 모두 일치했다. [보호 전쪽 TSV](../assets/pr_9631/maintainer-correction/protected-9772.tsv)

Rust 전체 nextest는 14,442개 통과, 원래 제외 대상 45개였다. Native·WASM Clippy, workspace 빌드, all-targets Clippy, fmt 및 테스트 목록 검사를 통과했다. Studio에서 실제로 로드한 WASM 해시를 확인하고 파일 열기 10개 사례를 검사했다. 통합 PR의 원격 CI 및 승인 판정은 별도 절차다.

#9062의 2→3쪽과 #497의 밑줄 공백 정렬 회귀는 원 #9631과 #9632를 각각 적용한 빌드에서 재현되지 않았다. #9631의 15공백 메인터너 보정에서 재현됐고 최종 통합 코드에서 복구됐다. 15공백 합성 세 사례의 Studio 후속 문단 상대 위치는 각각 89.3px, 한 공백 대조군의 후속 문단 y는 268.3px였다. [원인과 보정 검증](pr_9631_review_impl.md) · [원 PR 제출 전쪽 비교](../assets/issue_9440/integration-original-pages.tsv)

## 이전 개별 후보 검증

#9769 및 #9772 병합 뒤 보호 문서 23종을 다시 측정했다. Native와 fresh WASM 각각 2,023쪽을 아래 기준 devel과 같은 글꼴 공급·독립 한컴 Print로 대조했다.

| 검증 경로 | 측정 쪽 | 특별 하한 미달 | devel과 점수 또는 출력 PNG가 다른 쪽 |
| --- | ---: | ---: | ---: |
| Native Skia | 2,023 | 216 | 0 |
| fresh WASM Canvas2D | 2,023 | 6 | 0 |

원 PR head는 `e04995fe1e922ccf29e0deed3b56b37e8726fbbb`, 기준 devel은 `d54705fe79251a355cf583e95783db4f2c39011d`, 보정 코드를 포함한 실제 검증 커밋은 `d68d6262f5c4c6244ebc433bdafc85503691f4b9`이다. 정본 TSV의 SHA-256은 `34b29647b98c2dc303a3a596903ab371c239d744b2393f9fb641738cef622ddf`다. 96 DPI, Print, 2px 실루엣의 공식 소수 둘째 자리 값을 페이지별로 비교했다. [페이지별 점수 및 PNG SHA-256](../assets/pr_9631/maintainer-correction/protected-9772.tsv)

편람 HWPX 383쪽은 위 Native 표에 포함했다. 정상 대조군과 보정 범위의 관측을 최초 보정 기록에 이어 확인했다.

특별 하한의 공식 판정은 [정본 보호 TSV의 공식 표시값 보존](../../manual/verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)을 따른다. #9677의 기존 미달 수용은 해당 PR과 검증한 215행에 대한 작업지시자의 한정 결정이다.

## 작업지시자의 한정 수용

2026-12-03 KST에 작업지시자가 기준 devel과 점수 및 출력 PNG가 일치한 Native 216행·fresh WASM 6행의 기존 하한 미달을 이 PR에 한정하여 수용했다. 표의 측정 기준은 `d54705fe7925`다. 이후 `1385fd1c4510`이 반영한 직접 PDF 출력과 링크 위치의 기능 보존 및 최종 후보의 검증 결과는 별도로 확인한다.

## 최초 보정의 검토 대상

- 원 PR [#9631](https://github.com/edwardkim/rhwp/pull/9631), 원 head `e04995fe1e922ccf29e0deed3b56b37e8726fbbb`
- 최초 보정 시 devel 기준 `a85b3941fb85e1331f5feaf95746c7b3c05784f2`
- 조판 코드 보정 `fb5441b35e55c9da49e81612b6bf7ca756546f54`
- 화면·Print 실측 검증 commit `d94b1039091c807626cd986e1250ea2fed1b84e8`, tree `0cfa2da9a9bcce91889ba598e3344f9a862d68d9`

원 기여자는 두 TAC 표 뒤 후행 공백이 쪽을 밀어야 하는 문제를 고쳤다. 단일 표로 시작하는 15개 공백 사례는 원 PR과 최신 devel 모두 한 줄을 잃어서 90% 미만이었다. 메인테이너 보정은 현재 줄의 남은 폭으로 공백 줄과 표 줄의 소유를 결정한다. [구현 기록](pr_9631_review_impl.md)

## 실제 확인

- 필수 편람 HWPX Native는 전 383쪽 최저 99.97%로 통과했다. Native·fresh WASM 공개 보호 대상 4문서도 전 8개 측정 조합에서 공식 하한을 충족했다.
- 원 PR 두 표 입력 전 2쪽 Native/fresh WASM 100.00% / 100.00%. Native Rust의 두 표와 한 표 집중 검사 3건도 통과했다.
- 기등록 #8581 단일 표 HWP5 대조군 전 1쪽 Native/fresh WASM 100.00% / 100.00%. 한컴 2020·2024 Print를 각각 대조했고 다음 문단은 268.3px에 유지됐다.
- 합성 후행 공백 15개 세 입력 전 1쪽 Native/fresh WASM 각각 100.00%. 실제 Studio에서 모두 1쪽이었으며 후속 문단 글줄 상단은 표 안 글줄 상단에서 89.3px 아래였다.
- 합성 HWP 3개와 대응하는 한컴 2020 Print PDF 3개는 커밋 `30ba0095c72e`에 포함했다. [합성 원본](../../../samples/issue9423) · [독립 Print PDF](../../../pdf/issue9423).
- 위 전쪽 재검증 결과와 최종 원격 head의 필수 CI를 병합 판단에 사용한다.

[Native·WASM 전쪽 TSV와 대표 판독](../assets/pr_9631/maintainer-correction/README.md)

## Merge 후 contributor PR comment 계획

두 표 문서의 Native·WASM 전 2쪽 100.00%, 단일 표 한 공백의 268.3px 유지와 15공백 합성 3건의 89.3px 간격을 기록한다. 지정 리뷰어는 원 head, 통합 병합 SHA와 보정 커밋, [전쪽 비교](../assets/pr_9850/target-pages.tsv)를 연결한다. 아래 기여자 입력별 판독 이미지의 병합 SHA 원본을 확인해 정식 Comment 리뷰에 첨부한다.

- [two_tac_trailing_spaces_hwp-native-overlay.png](../assets/issue_9423/two_tac_trailing_spaces_hwp-native-overlay.png)
- [two_tac_trailing_spaces_hwp-native-review.png](../assets/issue_9423/two_tac_trailing_spaces_hwp-native-review.png)

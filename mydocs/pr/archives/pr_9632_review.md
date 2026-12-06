# PR #9632 리뷰

## 통합 후보 검토 · 2026-12-03

**메인터너 보정 후 수용 후보.** 기준 `upstream/devel`은 `ceacbcce3d9a7408a685bc61056f18a61174a9c7`, 실제 검증한 코드 커밋은 `35783c10404e9367eed733b3d8944fb93be8ed27`이다. Native Skia 실행 파일 SHA-256은 `2265cf9e7a4ad98d081404e64fcc8a4c07b4289cd24cc620b77851ee3a5c3cc7`, 새로 빌드한 WASM SHA-256은 `b73f0094e9e64de068218d352acd7cd92278f417fa5e54960d60c7eb223b17e7`이다.

96 DPI Print 보호 문서 23종의 Native·WASM 각 2,023쪽을 재측정했다. 4,046행의 점수와 출력 PNG SHA-256이 기준 devel과 모두 같다. 특별 하한 미달 행은 기존 수용 범위인 Native 216행과 WASM 6행이었다. 새로 측정한 하한·점수·출력 PNG와 정답지 PNG 해시는 행별로 기존에 보관한 TSV와도 모두 일치했다. [보호 전쪽 TSV](../assets/pr_9631/maintainer-correction/protected-9772.tsv)

Rust 전체 nextest는 14,442개 통과, 원래 제외 대상 45개였다. Native·WASM Clippy, workspace 빌드, all-targets Clippy, fmt 및 테스트 목록 검사를 통과했다. Studio에서 실제로 로드한 WASM 해시를 확인하고 파일 열기 10개 사례를 검사했다. 통합 PR의 원격 CI 및 승인 판정은 별도 절차다.

원 PR에서 생긴 중첩 표 하단 괘선 차이는 셀 행의 기존 분할 위치를 우선 적용한 뒤 두 쪽 모두 Native·fresh WASM 100.00%였다. 두 원 PR의 발표 TSV 14행 중 WASM 두 행이 100.00%에서 99.99%로 표시돼 원 #9632 head와 최종 후보를 동일 환경에서 대조했다. `cold-cell-row-page-end` 1쪽은 devel 79.40132%, 원 head와 후보 99.99427%(1픽셀)다. `overlay-tail-cell-taller` 1쪽은 각각 92.65537%, 99.98804%, 99.98804%(3픽셀)다. 두 쪽 모두 원 head와 최종 후보의 PNG 파일 해시가 같았다. Studio에서 첫 문서의 END는 2쪽에, 둘째 문서의 R6는 1쪽에 남았다. [원 PR 제출 전쪽 비교](../assets/issue_9440/integration-original-pages.tsv) · [같은 환경의 원 head·devel·최종 후보 SHA 및 정밀 수치](../assets/issue_9440/integration-wasm-recheck.tsv)

## 이전 개별 후보 검증

#9769 및 #9772 병합 뒤 보호 문서 23종을 다시 측정했다. Native와 fresh WASM 각각 2,023쪽을 아래 기준 devel과 같은 글꼴 공급·독립 한컴 Print로 대조했다.

| 검증 경로 | 측정 쪽 | 특별 하한 미달 | devel과 점수 또는 출력 PNG가 다른 쪽 |
| --- | ---: | ---: | ---: |
| Native Skia | 2,023 | 216 | 0 |
| fresh WASM Canvas2D | 2,023 | 6 | 0 |

원 PR head는 `caafbceb146bc3595d295c46e2aa9b165266e71b`, 기준 devel은 `d54705fe79251a355cf583e95783db4f2c39011d`, 보정 코드를 포함한 실제 검증 커밋은 `023fb14328c641447d1503484d4b4e8c084b43d6`이다. 정본 TSV의 SHA-256은 `34b29647b98c2dc303a3a596903ab371c239d744b2393f9fb641738cef622ddf`다. 96 DPI, Print, 2px 실루엣의 공식 소수 둘째 자리 값을 페이지별로 비교했다. [페이지별 점수 및 PNG SHA-256](../assets/pr_9632/maintainer-correction/protected-9772.tsv)

편람 HWPX 383쪽은 위 Native 표에 포함했다. 정상 대조군과 보정 범위의 관측을 최초 보정 기록에 이어 확인했다.

특별 하한의 공식 판정은 [정본 보호 TSV의 공식 표시값 보존](../../manual/verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)을 따른다. #9677의 기존 미달 수용은 해당 PR과 검증한 215행에 대한 작업지시자의 한정 결정이다.

## 작업지시자의 한정 수용

2026-12-03 KST에 작업지시자가 기준 devel과 점수 및 출력 PNG가 일치한 Native 216행·fresh WASM 6행의 기존 하한 미달을 이 PR에 한정하여 수용했다. 표의 측정 기준은 `d54705fe7925`다. 이후 `1385fd1c4510`이 반영한 직접 PDF 출력과 링크 위치의 기능 보존 및 최종 후보의 검증 결과는 별도로 확인한다.

## 최초 보정의 검토 대상

- 원 PR [#9632](https://github.com/edwardkim/rhwp/pull/9632), 원 head `caafbceb146bc3595d295c46e2aa9b165266e71b`
- 최초 보정 시 devel 기준 `a85b3941fb85e1331f5feaf95746c7b3c05784f2`
- 조판 코드 보정 `f27e5149fbf5628a34bb3c333186636018fca16f`
- 화면·Print 실측 검증 commit `e0994db754e28bf66849fc29736f21937df0e934`, tree `4716d159f100bc409b07260a24e84b6e2a98db73`

기여자는 저장 줄 없는 단 정의 빈 문단과 문서 끝 글 앞으로 표의 잔여 행을 보존했다. 원 PR은 기존 중첩 표의 1쪽 하단 괘선을 약 2px 아래에 놓았다. 보정은 그리기와 이어받기가 기존에 확정한 셀 유닛 컷을 함께 사용하도록 우선순위를 고쳤다. [구현 기록](pr_9632_review_impl.md)

## 실제 확인

- 필수 편람 HWPX Native는 전 383쪽 최저 99.97%로 통과했다. Native·fresh WASM 공개 보호 대상 4문서도 전 8개 측정 조합에서 공식 하한을 충족했다.
- 기존 독립 한컴 Print의 하단 괘선 사례에서 보정 전 1쪽 Native/fresh WASM 99.19% / 99.18%, 보정 후 양쪽 경로의 두 쪽 모두 100.00%.
- 1쪽 중첩 행과 `END`, 2쪽의 다음 행과 셀 포함을 유지했다. 해당 기존 회귀에 독립 Print의 괘선 간격을 연결했다.
- 단 정의와 단순 빈 문단, 한 쪽에 남은 마지막 행, 다음 쪽 잔여 행, 높이 대조 문서의 Native 전쪽 100.00%, fresh WASM 최저 99.99%. 실제 Studio 파일 열기와 쪽수·행 소속을 확인했다.
- 기존 2024 한컴 재저장 대조군과 2020 Print의 페이지 여백·마지막 행 대조는 최신 devel과 보정 후보 Native에서 각각 전 2쪽 100.00%.
- Rust Native 집중 검사 11건이 보정 코드에서 통과했다. 원 PR에 같은 괘선 검사를 적용하면 1쪽 하단 y=1306.413px가 한컴 Print y=1304.369px에서 2px를 넘어 해당 검사만 실패했다.
- 보호 목록에 없는 한 개 fixture의 괘선 검증과, 전체 등록 문서·백엔드·쪽에 필요한 특별 하락 금지 검사를 각각 적용한다.

[전쪽 TSV와 대표 판독](../assets/pr_9632/maintainer-correction/README.md)

## Merge 후 contributor PR comment 계획

단 정의·마지막 행 원 입력의 Native 전쪽 100.00%, WASM 최저 99.99%, 중첩 표 하단 괘선의 보정 후 전 2쪽 100.00%를 기록한다. 지정 리뷰어는 원 head, 통합 병합 SHA와 보정 커밋, [전쪽 비교](../assets/pr_9850/target-pages.tsv)를 연결한다. 아래 기여자 입력별 판독 이미지의 병합 SHA 원본을 확인해 정식 Comment 리뷰에 첨부한다.

- [cold-cell-row-page-end_hwp-native-overlay.png](../assets/issue_9440/cold-cell-row-page-end_hwp-native-overlay.png)
- [cold-cell-row-page-end_hwp-native-review.png](../assets/issue_9440/cold-cell-row-page-end_hwp-native-review.png)
- [overlay-tail-cell-taller_hwp-native-overlay.png](../assets/issue_9440/overlay-tail-cell-taller_hwp-native-overlay.png)
- [overlay-tail-cell-taller_hwp-native-review.png](../assets/issue_9440/overlay-tail-cell-taller_hwp-native-review.png)
- [overlay-tail-rows-overflow_hwp-native-overlay.png](../assets/issue_9440/overlay-tail-rows-overflow_hwp-native-overlay.png)
- [overlay-tail-rows-overflow_hwp-native-review.png](../assets/issue_9440/overlay-tail-rows-overflow_hwp-native-review.png)

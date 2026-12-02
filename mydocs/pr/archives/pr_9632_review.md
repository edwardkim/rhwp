# PR #9632 리뷰

## 판정

**병합 보류.** #9769 및 #9772 병합 뒤 보호 문서 23종을 다시 측정했다. Native와 fresh WASM 각각 2,023쪽을 아래 기준 devel과 같은 글꼴 공급·독립 한컴 Print로 대조했다.

| 검증 경로 | 측정 쪽 | 특별 하한 미달 | devel과 점수 또는 출력 PNG가 다른 쪽 |
| --- | ---: | ---: | ---: |
| Native Skia | 2,023 | 216 | 0 |
| fresh WASM Canvas2D | 2,023 | 6 | 0 |

원 PR head는 `caafbceb146bc3595d295c46e2aa9b165266e71b`, 기준 devel은 `d54705fe79251a355cf583e95783db4f2c39011d`, 보정 코드를 포함한 실제 검증 커밋은 `023fb14328c641447d1503484d4b4e8c084b43d6`이다. 정본 TSV의 SHA-256은 `34b29647b98c2dc303a3a596903ab371c239d744b2393f9fb641738cef622ddf`다. 96 DPI, Print, 2px 실루엣의 공식 소수 둘째 자리 값을 페이지별로 비교했다. [페이지별 점수 및 PNG SHA-256](../assets/pr_9632/maintainer-correction/protected-9772.tsv)

편람 HWPX 383쪽은 위 Native 표에 포함했다. 정상 대조군과 보정 범위의 관측을 최초 보정 기록에 이어 확인했다.

특별 하한의 공식 판정은 [정본 보호 TSV의 공식 표시값 보존](../../manual/verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)을 따른다. #9677의 기존 미달 수용은 해당 PR과 검증한 215행에 대한 작업지시자의 한정 결정이다.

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

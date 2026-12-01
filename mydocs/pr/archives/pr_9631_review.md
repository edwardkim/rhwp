# PR #9631 리뷰

## 판정

머지 보류. 원 PR 영향 범위의 조판 보정과 대조군을 실제 Native·fresh WASM 및 Studio에서 확인했다. 메인테이너의 특별 정본 보호 검사와 새 합성 회귀 증거의 수용 조건이 남아 있다.

## 검토 대상

- 원 PR [#9631](https://github.com/edwardkim/rhwp/pull/9631), 원 head `e04995fe1e922ccf29e0deed3b56b37e8726fbbb`
- 최신 devel 기준 `a85b3941fb85e1331f5feaf95746c7b3c05784f2`
- 조판 코드 보정 `fb5441b35e55c9da49e81612b6bf7ca756546f54`
- 화면·Print 실측 검증 commit `d94b1039091c807626cd986e1250ea2fed1b84e8`, tree `0cfa2da9a9bcce91889ba598e3344f9a862d68d9`

원 기여자는 두 TAC 표 뒤 후행 공백이 쪽을 밀어야 하는 문제를 고쳤다. 단일 표로 시작하는 15개 공백 사례는 원 PR과 최신 devel 모두 한 줄을 잃어서 90% 미만이었다. 메인테이너 보정은 현재 줄의 남은 폭으로 공백 줄과 표 줄의 소유를 결정한다. [구현 기록](pr_9631_review_impl.md)

## 실제 확인

- 필수 편람 HWPX Native는 전 383쪽 최저 99.97%로 통과했다. Native·fresh WASM 공개 보호 대상 4문서도 전 8개 측정 조합에서 공식 하한을 충족했다.
- 원 PR 두 표 입력 전 2쪽 Native/fresh WASM 100.00% / 100.00%. Native Rust의 두 표와 한 표 집중 검사 3건도 통과했다.
- 기등록 #8581 단일 표 HWP5 대조군 전 1쪽 Native/fresh WASM 100.00% / 100.00%. 한컴 2020·2024 Print를 각각 대조했고 다음 문단은 268.3px에 유지됐다.
- 합성 후행 공백 15개 세 입력 전 1쪽 Native/fresh WASM 각각 100.00%. 실제 Studio에서 모두 1쪽이었으며 후속 문단 상단은 표 상단에서 89.3px 아래였다.
- 새 합성 Print는 로컬 검증 범위에 있다. 공개 정식 fixture와 함께 근거를 등록할 수 있는 배포 범위 확정이 필요하다.
- 정본 보호 글꼴 공급, 실제 선택, 각 등록 쪽 하한 및 최신 원격 code head Full CI를 확인한 뒤 판정을 갱신한다.

[Native·WASM 전쪽 TSV와 대표 판독](../assets/pr_9631/maintainer-correction/README.md)

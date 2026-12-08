# PR #10101 검토 — Skia 텍스트 출처 검증의 인덱스와 공유 준비 단계

## 최종 판정

**메인터너 보정 후 승인 — Skia 텍스트 출처 검증과 표지 위치 보정 확인.**

[통합 PR #10108](https://github.com/edwardkim/rhwp/pull/10108)이 `8d07c1283554280948fbc1a251ae6823e9f96159`로 병합됐다. 검증한 최종 head는 `f323bcd140eca37b616842c04b28352559271c13`이다. [최종 CI](https://github.com/edwardkim/rhwp/actions/runs/48184331831)

## 접수 정보

- [원 PR #10101](https://github.com/edwardkim/rhwp/pull/10101), seo-rii.
- 원 head `5cb14c2ce3f5c6761f83b4d11affa801eb1fa118` 및 제품 변경 `c2d3184a6299746efe1be3044c5362983e7bb8fa`.
- 통합 기준 `f9949ee9e0ca709ff0865fe134bbd28f0485552c`, reviewer jangster77.

## 검토 범위

텍스트 런과 출처 표가 커져도 각 런의 일치 개수를 인덱스로 집계한다.
누락과 중복은 기존 오류이며, 출처 기록 순서에 의존하지 않는다. Skia 호스트는 페이지
검증을 한 번 마친 뒤 변환·clip·배경 지우기를 적용한다.

## 시각 대조

`samples/issue3460/svg_picture_repro.hwpx`와 `pdf/issue3460/svg_picture_repro-hwpx-2024.pdf`
세 쪽을 96 DPI·compat 2024·공개 글꼴 경로로 비교했다.
기준 PDF는 데스크톱 한컴 2024 Hancom PDF Print다. 원 PR Native의 99.76%, 100.00%, 100.00%에
대응하는 1차 통합 Native 참조와 후보가 각각 99.87%, 100.00%, 100.00%로 같았다.

‘수행업체’의 앞 표 호스트 문단 뒤 간격을 유효 높이와 실제 배치가 따로 소비하던 경로를
보정했다. 해당 텍스트의 원점은 한컴 Print 919.80px, 보정 전 925.01px, 보정 후
921.68px다. 해당 표가 있는 1쪽의 원 PR WASM 값은 99.80%다.

최종 제품은 Native 3쪽 모두 100.00%, fresh WASM 1쪽 99.99%와 2·3쪽
100.00%를 기록했다. PNG와 TSV를 같은 입력에 연결했다.

[판정 원인](../assets/integration_20261209_edit_sample10/pr10101/cause.md) ·
[Native 원 PR](../assets/integration_20261209_edit_sample10/pr10101/native/original-pr.tsv) ·
[Native 후보](../assets/integration_20261209_edit_sample10/pr10101/native/candidate.tsv) ·
[WASM 원 PR](../assets/integration_20261209_edit_sample10/pr10101/wasm/original-pr.tsv) ·
[WASM 후보](../assets/integration_20261209_edit_sample10/pr10101/wasm/candidate.tsv)

[1쪽 Native review](../assets/integration_20261209_edit_sample10/pr10101/native/review-001.png) ·
[1쪽 Native overlay](../assets/integration_20261209_edit_sample10/pr10101/native/overlay-001.png) ·
[1쪽 WASM review](../assets/integration_20261209_edit_sample10/pr10101/wasm/review-001.png) ·
[1쪽 WASM overlay](../assets/integration_20261209_edit_sample10/pr10101/wasm/overlay-001.png)

## 체리픽과 로컬 검증 범위

통합 순서는 #10094 → #10099 → #10101 → #10103이다. 적용 중 Git 내용 충돌은 없었다. 이 PR의 적용 순서는 `ecfdc23a98` → `e5de8ab211`이다.

보정 `43e1de9f85`는 빈 표 호스트 뒤 간격을 조판 예약과 실제 배치에서 같은 조건으로 처리한다. 관계 검사 `65a7f324e7`은 뒤 간격만 바꾼 입력에서 후속 줄과 제목의 기준선이 같음을 확인했다.

최소 글꼴 Nextest 전체 14,839건 및 Native Skia 라이브러리 4,035건을 통과했다. CI와 같은 개별 Skia 검사, Native·WASM·workspace Clippy와 workspace 빌드도 통과했다.

[로컬 검증 영수증](../assets/integration_20261209_edit_sample10/local-validation.json) · [공식 보호문서 5,264행](../assets/integration_20261209_edit_sample10/protected/validation.json)

## Merge 후 contributor PR comment 계획

병합 SHA의 증적을 최종 devel에서 확인하고 아래 문안을 `--body-file`로 게시한다. 게시 후 API에서 본문과 이미지 경로를 대조한다.

> Skia의 텍스트 출처 검사를 페이지 단위로 인덱싱하는 변경을 검토한 뒤 [통합 PR #10108](https://github.com/edwardkim/rhwp/pull/10108)에 반영했습니다. 검토한 원 head는 `5cb14c2ce3f5c6761f83b4d11affa801eb1fa118`입니다. 중복·누락 출처의 판정과 출력 표면에 접근하기 전의 검증을 확인했습니다.
>
> 표지 1쪽의 ‘수행업체’가 한컴 Print보다 아래에 있어, 표 호스트 뒤 간격이 예약과 실제 배치에서 같은 조건으로 소비되도록 보정했습니다. 첫 글자의 기준선 차이는 5.22px에서 1.88px로 줄었습니다. 데스크톱 한컴 2024 Hancom PDF Print 기준 Native는 전 3쪽 100.00%, fresh WASM은 99.99%, 100.00%, 100.00%입니다. 후속 문자 위치는 `43e1de9f85`에서 보정했습니다.
>
> 직접 대조한 표지의 90% 미만 후보는 0쪽입니다. 확대 판독에서 ‘수행업체’가 기준 PDF 위치에 가까워졌으며 두 원점의 차이는 1.88px입니다. 실루엣 비율은 기준 PDF와의 내용 픽셀 일치 정도입니다. [Visual Sweep 검증 절차](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)를 따랐습니다.
>
> [Native 전쪽 TSV](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10101/native/candidate.tsv) · [fresh WASM 전쪽 TSV](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10101/wasm/candidate.tsv) · [표 배치 보정 근거](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10101/cause.md) · [통합 CI](https://github.com/edwardkim/rhwp/actions/runs/48184331831)
>
> ![표지 1쪽 Native 실제 출력](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10101/native/raw-001.png)
>
> ![표지 1쪽 Native와 한컴 인쇄본 대조](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10101/native/review-001.png)
>
> ![표지 1쪽 Native 겹침 비교](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10101/native/overlay-001.png)
>
> ![1쪽 fresh WASM 실제 출력](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10101/wasm/raw-001.png)
>
> ![1쪽 fresh WASM 한컴 인쇄본 대조](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10101/wasm/review-001.png)
>
> ![1쪽 fresh WASM 겹침 비교](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10101/wasm/overlay-001.png)

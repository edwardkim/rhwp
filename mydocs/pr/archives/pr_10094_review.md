# PR #10094 검토 — 본문 중간 입력의 페이지 단위 화면 갱신

## 최종 판정

**메인터너 보정 후 승인 — 본문 중간 입력과 편집본 26쪽 검증 완료.**

[통합 PR #10108](https://github.com/edwardkim/rhwp/pull/10108)이 `8d07c1283554280948fbc1a251ae6823e9f96159`로 병합됐다. 검증한 최종 head는 `f323bcd140eca37b616842c04b28352559271c13`이다. [최종 CI](https://github.com/edwardkim/rhwp/actions/runs/48184331831)

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10094](https://github.com/edwardkim/rhwp/pull/10094) |
| 작성자 | seo-rii |
| 원 head | `34b9f317955bd34d5dad1d3427463a3e5d6fb86a` |
| 통합 기준 | `f9949ee9e0ca709ff0865fe134bbd28f0485552c` |
| 적용 | 6개 커밋, 통합 체리픽 결과 `671e3a4f28359b33b6a28fb58519c15bb97e0c88` |
| reviewer | jangster77 |

## 원 기여와 확인 범위

본문의 글줄과 쪽 흐름이 유지되는 중간 입력에서 편집한 쪽만 갱신한다.
편집 입력이 줄 흐름이나 전체 쪽수에 영향을 줄 때는 기존 조판 경로를 사용한다.
원 PR의 타일 캐시 검사는 설치된 한글 글꼴과 무관하게 상태가 바뀐 타일을 판정한다.

같은 원본 `samples/issue9795/2024work.hwpx`의 구역 0·문단 248·오프셋 10에
‘가’를 삽입했다. 현재 테스트한 통합 WASM은 물리 14쪽만 무효화했으며 문단의 줄과
26쪽 간 페이지 구성이 유지됐다. 저장·재개방과 실행 취소도 확인했다.
실제 Studio 입력 이벤트에서도 14쪽 무효화와 편집 내용을 확인했다.

## 시각 대조와 메인터너 보정

편집 재저장본 `pdf/middle-text-insertion/2024work-middle-edited.hwpx`에 대응하는 기준은
한컴 2024 13.0.0.4225 데스크톱의 Hancom PDF 1.3.0.550 독립 인쇄 26쪽이다.
25쪽 글머리표, 16쪽 위첨자, WASM 표지의 원인과 보정 경계는
[원인 분석](../assets/integration_20261209_edit_sample10/pr10094/cause.md)에 연결한다.
현재 글꼴 조건의 메인터너 보정 전 통합 후보와 기준은 Native 26쪽 PNG 해시가 모두 같다.

8쪽의 그라데이션 화살표는 원본 RGB 재압축으로 조정한다. 편람의 일반 JPEG가 같은
경로를 타지 않도록 JFIF의 두 축 500dpi 확인을 추가했다. 6·10쪽의 굵은 HCI Poppy는
독립 Print의 F8 `/Widths`와 `TJ`로 검증한 전진을 적용한다.

| 확인 항목 | Native | fresh WASM |
| --- | --- | --- |
| 전쪽 최저, 25쪽 | 99.09% | 99.11% |
| 8쪽 화살표 | 99.46% | 99.46% |
| 10쪽 문장 | 99.96% | 99.95% |
| 원 PR 대비 하락 | 0/26쪽 | 0/26쪽 |

고정한 devel 비교에서 Native 9쪽 −0.01%p, 14쪽 −0.09%p, WASM 14쪽
−0.07%p를 기록했다. 원 PR이 장비를 달리해 제공한 측정과 별개로, 같은
로컬 조건의 devel과 후보를 고정했다. 별도의 편람 HWPX Native 383쪽은
원 PR의 제출 TSV와 바이트 단위로 일치한다.

[원 PR Native TSV](../assets/middle-text-insertion/native.tsv) ·
[원 PR WASM TSV](../assets/middle-text-insertion/wasm.tsv) ·
[최종 Native TSV](../assets/integration_20261209_edit_sample10/pr10094/native/candidate.tsv) ·
[최종 WASM TSV](../assets/integration_20261209_edit_sample10/pr10094/wasm/candidate.tsv)

[14쪽 Native review](../assets/integration_20261209_edit_sample10/pr10094/native/review-014.png) ·
[14쪽 Native overlay](../assets/integration_20261209_edit_sample10/pr10094/native/overlay-014.png) ·
[14쪽 WASM review](../assets/integration_20261209_edit_sample10/pr10094/wasm/review-014.png) ·
[14쪽 WASM overlay](../assets/integration_20261209_edit_sample10/pr10094/wasm/overlay-014.png)

[10쪽 Native review](../assets/integration_20261209_edit_sample10/pr10094/native/review-010.png) ·
[10쪽 Native overlay](../assets/integration_20261209_edit_sample10/pr10094/native/overlay-010.png) ·
[10쪽 WASM review](../assets/integration_20261209_edit_sample10/pr10094/wasm/review-010.png) ·
[10쪽 WASM overlay](../assets/integration_20261209_edit_sample10/pr10094/wasm/overlay-010.png)

[실제 편집·저장과 Studio 영수증](../assets/integration_20261209_edit_sample10/actual-edit-save.json)

## 체리픽과 로컬 검증 범위

통합 순서는 #10094 → #10099 → #10101 → #10103이다. 적용 중 Git 내용 충돌은 없었다. 이 PR의 적용 순서는 `039bff623b` → `53cc7ee062` → `cc76150bea` → `043fcd1f38` → `c2299ca498` → `b4d6e3ed14`이다.

보정은 16쪽 첨자 자간 및 25쪽 글머리표를 고친 `41c7c02025`, 표지의 원본 글꼴 별칭을 연결한 `130c6a8e75`, 8쪽 JPEG와 6·10쪽 인쇄 전진을 고친 `d636615826` 및 `76f7a6713d`에 있다.

최소 글꼴 Nextest 전체 14,839건 및 Native Skia 라이브러리 4,035건을 통과했다. CI와 같은 개별 Skia 검사, Native·WASM·workspace Clippy와 workspace 빌드도 통과했다.

[로컬 검증 영수증](../assets/integration_20261209_edit_sample10/local-validation.json) · [공식 보호문서 5,264행](../assets/integration_20261209_edit_sample10/protected/validation.json)

## Merge 후 contributor PR comment 계획

병합 SHA의 증적을 최종 devel에서 확인하고 아래 문안을 `--body-file`로 게시한다. 게시 후 API에서 본문과 이미지 경로를 대조한다.

> 본문 중간 입력의 쪽 단위 갱신을 검토한 뒤 [통합 PR #10108](https://github.com/edwardkim/rhwp/pull/10108)에 반영했습니다. 검토한 원 head는 `34b9f317955bd34d5dad1d3427463a3e5d6fb86a`입니다. 실제 Studio에서 ‘가’ 입력이 14쪽만 무효화하며, HWP와 HWPX를 각각 두 차례 저장하고 다시 열어 본문과 26쪽 구성이 유지되는 것을 확인했습니다.
>
> 메인터너 검증에서 한컴 Print와 다른 그림 계조 및 글자 위치가 확인되어 보정했습니다. 8쪽은 전체 JPEG의 원본 RGB를 보존했고, 10쪽은 HCI Poppy의 실제 인쇄 전진으로 뒤 한글의 위치를 맞췄습니다. 최종 Native와 fresh WASM의 26쪽 최저는 각각 99.09%, 99.11%이며 원 PR의 제출값보다 하락한 쪽은 없습니다. 기준은 데스크톱 한컴 2024 13.0.0.4225의 Hancom PDF Print입니다. 보정 커밋은 `41c7c02025`, `130c6a8e75`, `d636615826`, `76f7a6713d`입니다.
>
> 직접 대조한 14쪽 fresh WASM의 raw 실루엣은 99.77%이며, 8쪽과 10쪽은 각각 99.46%, 99.95%입니다. 26쪽에서 90% 미만 후보는 0쪽입니다. 확대 판독에서 8쪽의 계조와 10쪽의 뒤 한글 위치가 개선되었고, 10쪽 KOSIS에는 작은 획 차이가 남습니다. 이 비율은 기준 PDF와의 내용 픽셀 일치 정도입니다. [Visual Sweep 검증 절차](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)를 따랐습니다.
>
> [Native 전쪽 TSV](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/native/candidate.tsv) · [fresh WASM 전쪽 TSV](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/wasm/candidate.tsv) · [보정과 직접 판독 근거](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/cause.md) · [통합 CI](https://github.com/edwardkim/rhwp/actions/runs/48184331831)
>
> ![14쪽 fresh WASM 실제 출력](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/wasm/raw-014.png)
>
> ![14쪽 fresh WASM과 한컴 인쇄본 대조](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/wasm/review-014.png)
>
> ![14쪽 겹침 비교](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/wasm/overlay-014.png)
>
>
> ![8쪽 fresh WASM 실제 출력](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/wasm/raw-008.png)
>
> ![8쪽 fresh WASM 한컴 인쇄본 대조](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/wasm/review-008.png)
>
> ![8쪽 fresh WASM 겹침 비교](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/wasm/overlay-008.png)
>
> ![10쪽 fresh WASM 실제 출력](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/wasm/raw-010.png)
>
> ![10쪽 fresh WASM 한컴 인쇄본 대조](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/wasm/review-010.png)
>
> ![10쪽 fresh WASM 겹침 비교](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/pr10094/wasm/overlay-010.png)

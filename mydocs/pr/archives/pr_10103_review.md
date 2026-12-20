# PR #10103 검토 — OCX 커서와 공개 필드 위치의 단위 보존

## 최종 판정

**승인 — OCX 커서와 공개 필드 위치의 단위 보존 확인.**

[통합 PR #10108](https://github.com/edwardkim/rhwp/pull/10108)이 `8d07c1283554280948fbc1a251ae6823e9f96159`로 병합됐다. 검증한 최종 head는 `f323bcd140eca37b616842c04b28352559271c13`이다. [최종 CI](https://github.com/edwardkim/rhwp/actions/runs/48184331831)

## 접수 정보

- [원 PR #10103](https://github.com/edwardkim/rhwp/pull/10103), seo-rii.
- 원 head `8503823afc02216f6bf501aa9205b2d957d6b0e2`, 통합 기준 `f9949ee9e0ca709ff0865fe134bbd28f0485552c`.
- reviewer jangster77.

## 검토 범위

공개 필드 목록은 기존 표시 좌표를 유지하며 OCX 이동은 전용 조회의 UTF-16
커서를 쓴다. 이전 WASM에는 기존 조회를 사용한다. 탭의 필드와 보조 평면 문자는
기존 HWP 스트림 길이에 맞춰 이동한다.

`samples/field-01.hwp`에서 만든 빈 문단에 `A😀B𠀀C`를 입력했다.
UTF-16의 `[1,3)`를 삭제한 뒤 HWP와 HWPX를 각각 두 번 저장·재개방했다.
모두 본문 `AB𠀀C`와 캐럿 정지점 `[0,1,2,4,5]`를 보존했다.
검증 경계는 텍스트 편집과 커서 단위다.

최종 fresh WASM의 실제 `MoveToField`와 `GetPos`에서 빈 누름틀과 이모지·탭
누름틀 시작 위치는 10이며 끝 위치는 각각 12, 20이다. 같은 문서의 공개 목록
범위는 각각 9–10, 9–11이다. 이전 WASM에 대응하는 공개 목록 폴백도 통과했다.
커서와 OCX package 관련 Node 테스트 15건을 통과했다.

[반복 저장 결과](../assets/integration_20261209_edit_sample10/actual-edit-save.json)

## 체리픽과 로컬 검증 범위

통합 순서는 #10094 → #10099 → #10101 → #10103이다. 적용 중 Git 내용 충돌은 없었다. 이 PR의 적용 순서는 `d4a47ad89a` → `671e3a4f28`이다.

공개 목록과 편집 경로의 좌표 계약을 원 PR의 변경으로 검증했다.

최소 글꼴 Nextest 전체 14,839건 및 Native Skia 라이브러리 4,035건을 통과했다. CI와 같은 개별 Skia 검사, Native·WASM·workspace Clippy와 workspace 빌드도 통과했다.

[로컬 검증 영수증](../assets/integration_20261209_edit_sample10/local-validation.json) · [공식 보호문서 5,264행](../assets/integration_20261209_edit_sample10/protected/validation.json)

## Merge 후 contributor PR comment 계획

병합 SHA의 증적을 최종 devel에서 확인하고 아래 문안을 `--body-file`로 게시한다. 게시 후 API에서 본문과 이미지 경로를 대조한다.

> 공개 필드 목록의 표시 좌표와 OCX의 UTF-16 커서 좌표를 보존하는 변경을 검토한 뒤 [통합 PR #10108](https://github.com/edwardkim/rhwp/pull/10108)에 반영했습니다. 검토한 원 head는 `8503823afc02216f6bf501aa9205b2d957d6b0e2`입니다.
>
> fresh WASM의 실제 `MoveToField`와 `GetPos`에서 빈 필드와 이모지·탭 필드의 시작 위치 10과 끝 위치 12·20을 확인했습니다. 같은 두 조건에서 공개 목록은 9–10, 9–11을 반환했고, 이전 WASM을 지원하는 폴백 검사도 통과했습니다. 보조 평면 문자가 있는 본문을 HWP와 HWPX로 각각 두 차례 저장하고 다시 열어 `AB𠀀C`와 캐럿 정지점 `[0,1,2,4,5]`가 유지되는 것을 확인했습니다.
>
> [실제 편집·저장 증적](https://raw.githubusercontent.com/edwardkim/rhwp/8d07c1283554280948fbc1a251ae6823e9f96159/mydocs/pr/assets/integration_20261209_edit_sample10/actual-edit-save.json) · [통합 CI](https://github.com/edwardkim/rhwp/actions/runs/48184331831)

# PR #10557 검토 — 빈 호스트 표 점유 및 폭 0 경계

## 최종 판정

**메인터너 보정 후 수용 가능 — 빈 호스트 표 점유 및 모순 열 경계 해결 범위의 로컬 검증 완료.**

## 접수 정보

원 PR [#10557](https://github.com/edwardkim/rhwp/pull/10557), 작성자 `planet6897`, 초기 원 head `07d73d7a118b54e170ef6ebdb4b688edf287510e`, 최신 원 head `bbd8585196acb3ba659f308b2b431356fc27f628`, 검토 base `4c2b23ac86c12319856a49f3b2d947d5c48c139b`, 통합 코드 `b3a648b64b8b420895b372195a5fee0f9521d779`. 리뷰어 `jangster77` 사전 지정.

## 구현과 메인터너 보정

계산된 인라인 표와 문단 기준 자리차지 표가 빈 호스트 문단의 시작 위치를 공유하도록 쪽 나눔과 배치가 같은 예약을 소비한다. 기존 #8626의 저장 행 폭 우선 조건과 원 PR의 폭 0 재풀이가 충돌하여 유효한 선언 폭에서만 0 간격 재풀이를 허용했다. [충돌 해결 근거](../assets/issues-oldest-batch10-20261220/pr10557/cherry-pick-conflict.md).

## 독립 인쇄 및 시각 검증

입력 `samples/manager-relocation-form/form.hwp`, 기준 `pdf/manager-relocation-form/form.pdf`는 원 PR의 한컴 2024 MCP Hancom PDF Print, 96 DPI, compat 2024. 원 PR과 동일 `ttfs/opensource` 공급. 전체 2쪽. Mac 로컬 fresh WASM은 `--no-opt` 빌드. Native 99.87/100.00%, WASM 99.89/100.00%. 원 PR Windows Native 99.87/100.00%, WASM 99.90/99.99%. 초기 원 head를 동일 Mac에서 fresh 빌드해 직접 대조한 결과 99.89/100.00%로 두 PNG의 SHA-256까지 후보와 동일했다. 작성자가 검토 도중 최신 devel로 리베이스하고 같은 충돌 조건을 반영했으며, 최신 원 head와 후보의 수정 파일은 변수명과 주석 차이 외 동작이 동일하다. [같은 Mac 양쪽 증거](../assets/issues-oldest-batch10-20261220/pr10557/same-mac-original-comparison.json) · [최신 원 head 검토](../assets/issues-oldest-batch10-20261220/pr10557/latest-source-audit.md).

- [Native TSV](../assets/issues-oldest-batch10-20261220/pr10557/native/silhouette.tsv), [1쪽 review](../assets/issues-oldest-batch10-20261220/pr10557/native/review_001.png), [overlay](../assets/issues-oldest-batch10-20261220/pr10557/native/overlay_001.png)
- [WASM TSV](../assets/issues-oldest-batch10-20261220/pr10557/wasm/silhouette.tsv), [1쪽 review](../assets/issues-oldest-batch10-20261220/pr10557/wasm/review_001.png), [overlay](../assets/issues-oldest-batch10-20261220/pr10557/wasm/overlay_001.png)

원 기여의 표 좌표·2쪽 유지 검사는 별도 회귀로 보존했다. 최신 원 head의 동일 동작을 확인했으며 통합 회귀에서 원 기여의 두 검사가 모두 통과했다.

전체 최소 글꼴 nextest 15,667건 통과, 실패 0건, Native Skia 4,257건 통과, Native/fresh WASM 정본 보호 전체 5,264쪽 하락 없음, 기능별 Clippy·workspace build·doc test 모두 통과했다. [공통 검증](../assets/issues-oldest-batch10-20261220/README.md). 원격 CI는 통합 PR에서 확인한다.

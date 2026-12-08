# PR #10024 검토 — 메모 앵커와 인접 링크의 저장 경계

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10024](https://github.com/edwardkim/rhwp/pull/10024) · turbobit |
| 원 head | `8888ae8e4240934a64bc5d695d43a793209c9ac1` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 통합 후보 | `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0` |
| 적용 커밋 | `9e91d1216467495ec687c648c8d4b7b687eb525f`, `48d6c0158866ab64196f6e7ea08297f850593aa9` |
| 인수 시점 | 공개 검토 중, 충돌 없음, reviewer jangster77 |
| 관련 범위 | [#9630](https://github.com/edwardkim/rhwp/issues/9630)의 두 합성 재현 |

## 변경과 검토 범위

인라인 도형 앞의 삽입과 메모 대상 글 전체의 치환이 도형 위치와 메모 범위를 유지하도록 한다.
인접 하이퍼링크의 시작 위치는 새 메모 대상 글 뒤에 유지한다. 한글 한 글자, 길이가 달라지는
치환, 유니코드 보조 평면 문자, 메모와 링크가 맞닿는 구간을 검사한다.

## 검증 입력과 결과

원 PR의 합성 입력을 같은 배치·기댓값으로 WASM 공개 바인딩에 넣었다. 입력 및 저장 형식의
HWP·HWPX 조합에서 편집 → 저장 → 열기 → 재저장 → 열기를 수행한다.

최신 devel의 fresh WASM에서 두 검사가 실패했다. 도형 앞에 삽입한 글이 메모 범위에
포함됐으며, 메모 치환 뒤 HWP를 HWPX로 저장하여 열면 뒤 링크가 `링크`에서
`새글링크`로 늘어났다.

통합 후보의 fresh WASM에서 두 재현과 공개 바인딩 전체 5건을 통과했다. 메모의 대상 문자, 도형 위치, 링크의 시작·끝·문구·주소가 두 번 열었을 때 모두 유지됐다.

이 변경의 판단 대상은 메모·링크의 소유 및 저장 직렬화 경계다. 독립 인쇄 PDF와 대조하는
시각 순위는 적용하지 않는다.

## 병합 후 기록

원 PR에 확정한 통합 커밋과 공개 API에서 확인한 동작, 반복 저장 검증 결과를 남긴다.

[저장·재저장 검증 영수증](../assets/integration_20261208_seo_planet_mars_arc/roundtrip-pr10024.json)

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## Merge 후 contributor PR comment 계획

원 head 8888ae8e4240934a64bc5d695d43a793209c9ac1의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.
개별 검토에서 확인한 API·편집·반복 저장 또는 성능 동작을 적는다.

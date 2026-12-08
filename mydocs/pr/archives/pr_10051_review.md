# PR #10051 검토 — 중첩 표와 글상자의 도형 선택 주소

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10051](https://github.com/edwardkim/rhwp/pull/10051) · seo-rii |
| 원 head | `21dc0f5bca6643246365f9d30f7ebbab5c1b5b5b` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `ad49a9a97423567cc6d0187ad1a95c8766ba0b37`, `0d27e8c5ce2dcc3cf4ac8c13b48b207cd8a40e88`, `567fbee76fca4b9ddc840e157ec63e8f3c26c7fe`, `efb7db628568205eb65864306e7bba8255737a55` |
| 초기 전체 회귀 | `5d04e17e991756d2cd894ba034879583f3006570` |
| 초기 Native·WASM 산출 | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

히트 테스트가 조상 셀과 글상자 경로를 보존해 선택 테두리와 속성 패널이 같은 도형을 가리킨다.

`issue_10022_nested_shape_hit` 4건을 통과했다. 중첩 형제 셀의 서로 다른 도형,
셀을 포함한 글상자, 중첩된 글상자의 전체 주소와 본문·일반 셀의 기존 주소를 확인했다.
이 Mac의 Chromium에서 통합 후보 WASM을 받은 것을 응답 해시로 확인하고
중첩 부분표 도형 선택 E2E를 실행했다. 실제 클릭에서 안쪽 표 개체의 테두리와 주소가 일치했다.
원 PR이 별도로 제출한 네 도형 합성 입력의 경계는 해당 주장과 실물 E2E를 구분해 기록한다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## Merge 후 contributor PR comment 계획

원 head 21dc0f5bca6643246365f9d30f7ebbab5c1b5b5b의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.
개별 검토에서 확인한 API·편집·반복 저장 또는 성능 동작을 적는다.

# PR #10039 검토 — IR 비교의 셀 속성과 중첩 표 경로

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10039](https://github.com/edwardkim/rhwp/pull/10039) · marsimon |
| 원 head | `f16075ef23ff401fc324bd3d50d65999bd049e1c` |
| 검토 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 통합 코드 | `5d04e17e991756d2cd894ba034879583f3006570` |
| 적용 | `09262e6c8a4ee1d8513cb10f74060b54f70b5d53` |

## 변경과 검증

진단용 IR 비교에서 표 셀의 안 여백·병합·배치 등의 의미 속성과 중첩 표의 바깥 경로를 보존한다.

전체 회귀에서 실제 CLI의 `edit set-cell-props`와 `ir-diff`를 호출하는 세 검사가 모두 통과했다. 바꾼 셀 한 줄만 보고되고, 중첩 표의 바깥 셀·문단·컨트롤 위치가 출력되며, 동일 파일 비교는 차이가 0이었다.

관련 #10037의 셀 속성·중첩 경로 재현을 해결했다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## Merge 후 contributor PR comment 계획

원 head f16075ef23ff401fc324bd3d50d65999bd049e1c의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.
개별 검토에서 확인한 API·편집·반복 저장 또는 성능 동작을 적는다.

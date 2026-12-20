# PR #9977 검토 — CanvasKit 비트맵 재생의 행렬 조회

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9977](https://github.com/edwardkim/rhwp/pull/9977) · seo-rii |
| 원 head | `c4c147a2562deba5edbd0ff366ae37600c80f158` |
| 검토 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 통합 코드 | `5d04e17e991756d2cd894ba034879583f3006570` |
| 적용 | `60146629cc0d9a2fbc8c37c65faa72e6c439ce36` |

## 변경과 검증

실수 기기 좌표가 필요한 이미지 재생 경로에서만 변환 행렬을 조회한다. 동일 이미지의 타일, 축소, 필터 경로는 한 번 읽은 행렬을 재사용한다.

Mac의 실제 Chrome에서 `canvaskit-image-matrix-query.test.mjs`를 실행했다. 기본 화면·빠른 화면·자른 화면에서 조회 0회, 다른 대상 분기에서 1회였다. 네 타일이 모두 그려졌고 고품질 cubic과 Print 기기 좌표 재구성 호출도 확인했다.

이 성능 보정의 전용 검사는 실제 CanvasKit 호출 횟수와 유효한 그리기 계약을 비교한다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## Merge 후 contributor PR comment 계획

원 head c4c147a2562deba5edbd0ff366ae37600c80f158의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.
개별 검토에서 확인한 API·편집·반복 저장 또는 성능 동작을 적는다.

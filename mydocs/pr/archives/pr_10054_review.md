# PR #10054 검토 — HWPX OLE·차트의 첫 글자 장식 보존

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10054](https://github.com/edwardkim/rhwp/pull/10054) · ArcSolver |
| 원 head | `c0549913b2aa558b4c56d33e7ab9185c92dd8dcc` |
| 검토 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 통합 코드 | `5d04e17e991756d2cd894ba034879583f3006570` |
| 적용 | `e1d656e4d7637e76116ad4570231e6ee4cab952b`, `ffa3f737eaf0e9be8770d147b5b3493e6632bb27` |

## 변경과 검증

OLE·차트 시작 태그의 `dropcapstyle`을 읽고 각각의 원본 속성을 보존한다.

후보의 `issue_10052_hwpx_ole_drop_cap` 4건이 통과했다. 공개 HWP 어댑터, Native HWP와 HWPX에서 편집 뒤 두 번 저장·열기를 수행했고 차트와 대체 경로의 속성이 각각 남았다. 미지정·미인식 속성의 기본값도 확인했다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## Merge 후 contributor PR comment 계획

원 head c0549913b2aa558b4c56d33e7ab9185c92dd8dcc의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.
개별 검토에서 확인한 API·편집·반복 저장 또는 성능 동작을 적는다.

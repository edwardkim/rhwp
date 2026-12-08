# PR #10035 검토 — 열린 문서의 MCP 표와 셀 범위 조회

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10035](https://github.com/edwardkim/rhwp/pull/10035) · seo-rii |
| 원 head | `b5da3a83d1513b8256fd84c1083603ab6eb35ac2` |
| 검토 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 통합 코드 | `5d04e17e991756d2cd894ba034879583f3006570` |
| 적용 | `c8a24205797349b149386e5fe81b8654cca7cd5b` |

## 변경과 검증

`hwp_doc_tables`의 `window`가 세션에서 표·앵커 셀을 나눠 조회한다. 각 페이지는 최대 20개, 한 셀의 텍스트 이어 읽기는 유니코드 스칼라 256개를 한도로 한다.

전체 회귀에서 실제 `rhwp mcp-serve` stdio를 사용하는 계약 검사 4건을 확인했다. 요청 한도, 기존 순서, 물리 셀 위치와 필터 위치의 구별, 유니코드 경계의 이어 읽기가 통과했다.

조회 경로의 검증으로 관련 #9993의 해결 범위를 확인했다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## Merge 후 contributor PR comment 계획

원 head b5da3a83d1513b8256fd84c1083603ab6eb35ac2의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.
개별 검토에서 확인한 API·편집·반복 저장 또는 성능 동작을 적는다.

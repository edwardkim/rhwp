# PR #9978 검토 — Direct PDF preflight의 capabilities 응답

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9978](https://github.com/edwardkim/rhwp/pull/9978) · seo-rii |
| 원 head | `4a3e10b0d73e679fda5e78520673c96509e89b5b` |
| 검토 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 통합 코드 | `5d04e17e991756d2cd894ba034879583f3006570` |
| 적용 | `ef139ee37c6adde7d83c33ed0c2bf93043bf72a3` |

## 변경과 검증

`capabilities --search export-pdf --json`가 Direct PDF의 `--preflight`를 공개하고 스트림의 별도 JSON 계약을 기술한다.

Native Skia 후보 CLI에서 capabilities 응답과 샘플 11 140쪽의 실제 사전 검사 응답을 확보했다. `admitted: true`이고 후보 CLI의 전체 회귀에서 공개 JSON 계약 검사가 통과했다.

메타데이터 변경 범위는 명령의 자기서술과 JSON 스키마에 한정된다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## Merge 후 contributor PR comment 계획

원 head 4a3e10b0d73e679fda5e78520673c96509e89b5b의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.
개별 검토에서 확인한 API·편집·반복 저장 또는 성능 동작을 적는다.

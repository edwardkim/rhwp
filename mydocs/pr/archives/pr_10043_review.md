# PR #10043 검토 — 수식 캡션의 HWP·HWPX 편집 저장

## 최종 판정

**승인 — 원 PR의 변경 동작을 통합 후보에서 확인했다.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10043](https://github.com/edwardkim/rhwp/pull/10043) · ArcSolver |
| 원 head | `7d54b38ef03bee3584306db23e999f8b326f3c67` |
| 검토 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 통합 코드 | `5d04e17e991756d2cd894ba034879583f3006570` |
| 적용 | `4b1788197f6d0b11f53ff0335970b84e49112d5d`, `d3b05327a11c22f5199788e979677345c85d51db` |

## 변경과 검증

수식 캡션의 레코드·비트와 텍스트를 함께 처리하고 잘못 설정된 캡션 비트를 새 저장에서 바로잡는다.

후보의 `issue_10042_equation_caption_roundtrip` 6건이 통과했다. 원본 열기, 캡션 레코드 순서, 잘못된 캡션 비트, 편집하지 않은 HWP 구역 바이트 보존, 공개 어댑터 HWP·Native HWP·HWPX의 편집과 두 번 재열기를 확인했다.

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## Merge 후 contributor PR comment 계획

원 head 7d54b38ef03bee3584306db23e999f8b326f3c67의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.
개별 검토에서 확인한 API·편집·반복 저장 또는 성능 동작을 적는다.

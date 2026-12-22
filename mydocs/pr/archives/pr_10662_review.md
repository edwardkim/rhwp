# PR #10662 리뷰 — HWPX 오른쪽 캡션 폭의 왕복 보존

## 최종 판정

**승인.** 실제 Native/fresh WASM 저장·재열기에서 기존 결함을 재현하고 원 PR의 수정 효과를 확인했다. 통합 CI 성공 후 수용한다.

## 접수 정보

- [원 PR #10662](https://github.com/edwardkim/rhwp/pull/10662), planet6897, 원 head `24c40490b7767ef9ffbe52e43e8026d4d5e55983`, 원 base `81ce56b35c60a60342f252e3812b85e30d26595e`. 리뷰어 `jangster77` 지정. 다른 세 원 PR과의 병합 시뮬레이션 및 실제 체리픽 성공.
- 기여자 커밋 `c23dff8c2eb7f600d2b6a0a570db77f59e5d487b`, `24c40490b7767ef9ffbe52e43e8026d4d5e55983`. 원 PR의 [문서 이슈 #1267](https://github.com/planet6897/rhwp-issue-docs/issues/1267).

## 원인 및 실제 경로 검증

`parse_caption`에서 32비트 원문 비트열을 십진수 i32로만 읽던 문제다. `width="-65536"`, `lastWidth="4294901760"`의 동일 비트열은 0xffff0000이다. 실제 원본 3063721에서 기존 `devel`의 첫 `export-hwpx --verify --verify-pages`는 `(4294901760,0)`과 exit 3, 두 번째는 `(0,0)`과 exit 0으로 재현된다. 기존 `parse_i32_wrapping`을 두 필드에 적용해 원본과 저장기의 표기를 읽는다. 이미 잃은 이전 버전 저장본의 `lastWidth=0`을 임의로 채우지 않는다.

기존 버전의 재저장본 `3063721-develop.hwpx`를 포함한 다섯 입력의 편집 후 Native CLI 및 실제 fresh WASM에서 HWP/HWPX 두 형식으로 두 번 각각 저장·재열기를 검사했다. 편집 텍스트 `확인`과 두 폭을 모두 보존했다. [Native와 WASM 왕복 결과](../assets/issues-oldest-batch20-20261222/10662/reopen-validation.json).

## 독립 한컴 Print 대조

원 PR은 렌더러끼리 재저장 비교를 제출했다. 별도 Windows 데스크톱 한컴 2020 11.0.0.9172의 동일 원본 `Hancom PDF` 4종을 MCP로 인쇄하여 1·4·3·1쪽을 확보했다. [인쇄 영수증](../assets/issues-oldest-batch20-20261222/10662/print-receipts.json). 이전 저장본은 동일 원본의 3쪽 기준을 재사용했다.

| 문서 | 쪽 | Native 최저 | WASM 최저 |
| --- | ---: | ---: | ---: |
| 3063721 | 3 | 99.34% | 99.39% |
| 2757411 | 1 | 100.00% | 99.98% |
| 2798457 | 4 | 100.00% | 100.00% |
| 3210825 | 1 | 99.84% | 99.84% |

동일 공급의 고정 devel 대비 표시값은 모든 페이지에서 유지됐다. Native의 원본 9개 PNG는 바이트도 모두 동일하다. 언어/폰트 변경이 없는 파서 수정이므로 저장 폭의 회복과 원래 출력의 보존을 함께 검증한다. [전쪽 비교](../assets/issues-oldest-batch20-20261222/10662/page-comparison.tsv).

최종 제품 source SHA `e0ad4479da903dc4b66919b4acf0361c80f8230a`에서 Native 20회와 fresh WASM 20회 왕복 저장을 전부 재검증했다. 별도 메인터너 코드 보정은 불필요했다.

![캡션 원본 Native 1쪽](../assets/issues-oldest-batch20-20261222/10662/native/3063721/overlay_001.png)

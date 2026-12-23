# 표시 언어 선택 기능을 반영한 차트 편집 재검증

Issue: #10687

2026-12-23 · [Studio 편집 검증](task_m100_10687_stage4.md) · [표시 언어 지침](../../rhwp-studio/src/i18n/README.md) · [#10688](https://github.com/edwardkim/rhwp/pull/10688)

## 새 기준 반영

`c08a1f26a4` 검증 중 `upstream/devel`에 언어 선택 PR이 병합됐다. 새 기준은 `0f0eeca90fdb6a8a8c227652cffaa60c79a7e958`이다. 날짜별 작업 기록이 같은 위치에 추가돼 두 기록을 모두 남겼다. 편집창과 두 언어 카탈로그의 변경을 확인하고 로컬에서 `8b480e06c4`로 합쳤다.

이전 기준 `44ca27a941`과 새 기준은 Studio 및 문서만 다르다. 두 기준의 `src` 트리는 `f2cac72950`, `crates` 트리는 `628ac2f463`으로 각각 같고 Rust 검사·빌드 정의와 시각 기준도 같다. 이전 단계의 Rust·Native·WASM 소스와 바이너리를 유지하고 새 Studio에서 동작을 대조했다.

## 실제 조작과 회귀 검사

| 검사 | 결과 |
| --- | --- |
| [한국어](assets/issue10687/studio-merged-ko.png) | 차트 종류, 묶은 세로 막대형, 묶은 가로 막대형, 꺾은선형 |
| [영어](assets/issue10687/studio-merged-en.png) | Chart type, Clustered column, Clustered bar, Line |
| 두 언어의 동작 | 취소·같은 값 확인·가로 막대로 변경·꺾은선과 숫자 동시 변경·실행 취소·다시 실행·외부 편집 감지·원형에서 선택란 제거 통과 |
| 반복 저장 | 언어별 [48건의 기대 행](assets/issue10687/wasm-roundtrip.tsv)과 다시 열린 종류·계열 수·값이 모두 같다. 문서 안의 한글 계열명, 범주도 유지됐다. |
| 기존 기능 | [차트 구조 편집](../../rhwp-studio/e2e/chart-data-structure-issue6053.test.mjs) 전 단계 및 [언어 설정](../../rhwp-studio/e2e/i18n-language-issue5852.test.mjs) 15건 통과 |
| 개발·배포 검사 | TypeScript `--noEmit`, Studio 단위 검사 3,054건, 배포 빌드 통과 |

처음에 브라우저 검증용 Vite를 단위 검사와 동시에 띄우자 기존 화면 검사 한 건이 캐시 경로 `node_modules/.vite/deps`를 정리할 때 `ENOTEMPTY`로 실패했다. Vite가 끝난 뒤 같은 소스에서 단위 검사를 단독으로 실행해 누락·실패·건너뜀 0건을 확인했다.

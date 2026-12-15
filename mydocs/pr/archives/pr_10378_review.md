# PR #10378 리뷰 — Canvas와 Studio 브라우저 검사 병렬 실행

## 최종 판정

**승인.** 작업지시자 승인 후 [작성자 자체 검토](https://github.com/edwardkim/rhwp/pull/10378#pullrequestreview-6356681487)와 전체 검사를 마치고 2026-12-16에 일반 권한으로 병합했다. 별도 리뷰 요청과 미해결 보류 의견은 없었다.

| 항목 | 검토 기록 |
| --- | --- |
| 대상 | [#10378](https://github.com/edwardkim/rhwp/pull/10378) · postmelee → devel · 6개 파일, +128 / −20 |
| 코드 | `3ff3e7cd626bf2a8d142e1915dda4505e374ab2d` · PR 검사 기준 `6562ddba4ab748c80c7d7db1e5b7e874a723b653` |
| 병합 | [02dfda78b1c79ef324e3411e1e8fde279a2657c5](https://github.com/edwardkim/rhwp/commit/02dfda78b1c79ef324e3411e1e8fde279a2657c5) · 검토 당시 CLEAN · #10377 반영 후 시뮬레이션 트리 `e5873771069a` 일치 |

## 실행 경로와 실패 검증

Canvas가 필요하면 최적화된 WASM과 Vite 서버를 공유한다. 고정 Chromium에서 세 Canvas 검사를 순서대로 실행하는 동안 별도 Chrome 프로세스 두 개가 실행 취소와 반응형 화면을 검사한다. Canvas가 필요 없는 package 경로에서는 기존 두 npm 단계를 각각 한 번 실행한다. 다섯 검사마다 실패를 주입해 나머지 묶음의 종료를 기다리고 오류를 상위 명령으로 전달하는지 확인했다. 서버 종료는 `finally`에서 처리한다.

초기 후보에서 렌더러 선택 전 상태를 읽었고, 기존 순차 검사에서도 새 문서 생성 중 키보드 포커스 대기가 시간 초과됐다. 렌더러 선택, 문서 세대 변경과 초기화 종료를 기다린 뒤 원래 기댓값을 검사한다. 테스트 수와 허용치는 유지했다. 제품의 편집·저장·조판·페이지 배치·렌더링 규칙에 변화가 없어 신규 시각 TSV와 저장 형식 검증은 적용하지 않았다.

## 결과와 한계

- [같은 러너에서 수행한 사전 비교](https://github.com/postmelee/rhwp/actions/runs/49570975922/job/152636115705)에서 순차·병렬·병렬·순차 실행은 355.35초, 179.87초, 179.97초, 353.18초였다. 세 검사 구간의 평균 단축률은 49.2%였다.
- [최종 포크 검사](https://github.com/postmelee/rhwp/actions/runs/49587658387)에서 병렬 실행 230초와 181초, dev 경로의 순차 검사 성공을 확인했다. 로컬에서도 병렬 검사를 두 번 통과했다. 실행 취소는 255/255와 261/261이고, 각각 반응형 2,666건, CanvasKit 8건, WASM 응답 해시 78건이 일치했다.
- 로컬에서 TypeScript와 actionlint, Node 220건, Python 121건이 통과했다. Studio 단위 검사 2,934건과 Node WASM을 추가해 재실행한 두 파일의 6건이 통과했다. 후자에는 처음에 생략됐던 2건이 포함된다. #10377과 공통으로 변경한 워크플로와 검사 파일은 병합 순서에 관계없이 같았고 통합 상태의 워크플로 검사 92건이 통과했다.
- [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/49594928063/job/152747791978), [시각 회귀](https://github.com/edwardkim/rhwp/actions/runs/49594927979/job/152722366932), 최초 정책 컨트롤러의 시작 실패 이후 [최종 정책 검사](https://github.com/edwardkim/rhwp/actions/runs/49602156425)가 성공했다. PR 검사 33건 성공, 6건 조건부 생략이다.
- [원본 저장소의 브라우저 검사](https://github.com/edwardkim/rhwp/actions/runs/49594928063/job/152722453798)는 221초였다. 실행 취소 262/262, 반응형 2,666/2,666, CanvasKit 8/8, 실제 WASM 응답 78/78을 확인했다. 최적화 빌드에 1,369초가 걸려 CI 생성부터 필수 집계 완료까지 33분 4초가 걸렸다. 전체 PR 단축 효과와 실패율은 [#9911](https://github.com/edwardkim/rhwp/issues/9911)에서 계속 관측한다.

## 기존 브라우저 검사의 입력

로컬에서 사용한 Canvas 비교 3개와 CanvasKit 준비 확인 8개의 입력을 저장소의 위 코드 커밋과 병합 직전 devel 양쪽에 대조했다. 외부 기준 PDF를 새로 반입하지 않았다.

| 저장소 경로 | SHA-256 |
| --- | --- |
| `samples/basic/KTX.hwp` | `6c1a027d67b33c03f469b56548b4c7d6bca36b1c1190c7cc5eac88e35c403cf1` |
| `samples/biz_plan.hwp` | `8b786d6824622afae2220b203beeef6e5592157e1896fea055ebc602817113c1` |
| `samples/tac-case-001.hwp` | `c003385b7b3495dd93a2688ea74b8a07848543a6c0128cb693635d8ba6fe43da` |
| `samples/lseg-01-basic.hwp` | `86e607233a2218928fabe5969155116a46d4ab4400db1402fe45b0082149496c` |
| `samples/lseg-05-tab.hwp` | `0066108df04204324c0802414087563e7673e30f3d142dd014af14e318153d2c` |
| `samples/pua-test.hwp` | `592e00e3e8bc72afef829fd71a13cbc340bff3770425b9d1ee025afc1e1649fa` |
| `samples/re-font-batang-hancom.hwp` | `99ec0cd2f55ba45493b97c550333db6d0275831ae6150a041bdbe5e2bd174049` |
| `samples/render-p35-font-native-bitmap.hwpx` | `1c902d41d47e532f42d2b24a44058efd370ee6496927c32e76e955029a0b9eec` |
| `samples/hwp_table_test.hwp` | `dc3e57d7577447ae4b47f59bdb0f499a5ac29066b62af8a650bcdd8d70eee32a` |
| `samples/table-004.hwp` | `451ab7c40d47c4200e98b57b7cb3806e64968c32fa9441fc171e7babf64be915` |
| `samples/pic-crop-01.hwp` | `3b5afbe4cdb18faa49452a9cbed770d5caa27aed2f83b708e9ab8516c65ebf4c` |

## 병합 후 실행 시간 자료

[게시 로그](https://github.com/edwardkim/rhwp/actions/runs/49604670172/job/152757198760)의 원본 병합 SHA가 일치했고 `published=true`였다. [자료 커밋 dfe92fb36edd3fde258dfeaf4abbde6c4993dcea](https://github.com/edwardkim/rhwp/commit/dfe92fb36edd3fde258dfeaf4abbde6c4993dcea)에 반영됐다.

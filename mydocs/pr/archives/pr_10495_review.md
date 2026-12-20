# #7195 · #7173 · #7480 · #7481 현행 조판 회귀 검토

## 최종 판정

**승인 — 로컬 및 GitHub 필수 검증 완료**

기존 다섯 제외 계약은 현재 구현과 독립 인쇄 근거를 확인해 정비했다. 세 기존 표시 이슈는 원본에서 해당 결함이 재현되지 않으며, Native와 fresh WASM의 해당 페이지에서 98% 이상을 확인했다.

| 이슈 | 검사 결과 |
| --- | --- |
| #7195 | #552 시험지 고정형 ±1px, Task77 행·그림 소유 관계, #2279 기존 상시 검사 유지, #2308 실제 81→82쪽 글줄 단위 검사, #3798 실제 페이지 경계 및 글자 중복 방지로 정비. [원인 및 직접 출력](../assets/issue7195-restored-regressions/cause.md) |
| #7173 | 원본과 동일 SHA, 205쪽. 17→18쪽 그림과 후속 35–39쪽의 표 소속을 직접 확인, 물리 7쪽 Native/fresh WASM 최저 99.83% |
| #7480 | 저장 줄 없는 인라인 표 뒤 문단 겹침 해소, 1쪽 Native/fresh WASM 99.89% |
| #7481 | 저장 줄 없는 어울림 표 옆 제목 복원 및 뒤 표 이월 해소, 전폭 반례까지 Native/fresh WASM 99.68%/100.00% |

[세 표시 이슈의 원문·Print 해시 및 양쪽 review/overlay](../assets/issues7173_7480_7481-recheck/README.md).

#7195의 [기존 메인테이너 결정](https://github.com/edwardkim/rhwp/issues/7195#issuecomment-5699630657)에 따라 원래 다섯 계약을 상시 회귀로 실행한다. 별도로 발견한 #2308 물리 82쪽 하단 주석 줄바꿈 차이(Native 92.57%, WASM 92.83%)는 기존 전체 페이지 100%를 복원해야 할 후속 제품 과제다. 본래 81→82쪽에서 확인하는 첫 글줄의 소유 경계는 기존 독립 인쇄와 일치한다. 이번 PR은 테스트 코드와 검토 자료만 변경하며 렌더·조판·글꼴 공급 구현을 바꾸지 않는다.

한컴 2020/2024 실제 독립 진단 인쇄의 영수증에 scripts_disabled가 표시된 경우 이를 공식 Print pair로 등록하지 않았다. 기존 PDF 및 보호 기준의 수치 변경은 없다.

## 로컬 사전 검증

- Mac 최소 글꼴 환경의 전체 nextest 15,464 PASS, 0 FAIL, 43 skip (364.977초). 앞선 실행의 신규 sample 보안 검사 한 건은 실제 대상이 없는 브랜치에 tests/fixtures 경로를 잘못 전달한 입력 오류였다. 입력 계약을 바로잡아 동일 바이너리의 해당 검사를 재실행한 뒤 최종 전체 검사를 완료했다.
- Rust format, root Clippy, WASM Clippy, workspace build, workspace all-target Clippy, suite manifest, unit test tiers 모두 통과했다. 검토 범위에 신규 또는 변경 samples/ 문서가 없다.
- `f3fc7cbb71bf89a786ace7ae309f574beb0504fe`의 검사 자료를 #10493 병합 `689beab01284b9c93063e3daee9b1db12ac466c9` 위에 충돌 없이 rebase했다. 재배치된 `88fce2ac450b7f758b6f88a8f88384ab936f9239`와 검사 당시 tree를 비교한 결과 오늘할일 및 #10493 검토 문서 이동만 다르며 source·test·입력·스크립트는 모두 일치한다. rebase 뒤 manifest 검사도 통과했다.
- 이번 변경은 테스트와 근거 기록만 포함하여 기존 제품 조판의 보호문서 및 Native Skia 제품 결과는 이전 병합본과 동일하다. 새 회귀는 전체 default-feature 검사에서 직접 실행했다.

## GitHub 코드 head 검증

- 검증 head `b46bbb8909223d24d33e661686ef66b25819441f`. [CI](https://github.com/edwardkim/rhwp/actions/runs/50209797535) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50209797533) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50209797432) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50209797536) · [Print 영수증](https://github.com/edwardkim/rhwp/actions/runs/50209797445).

- 전체 필수 상태 38개 성공 또는 해당 실행 정책의 skip, [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50213116812) SUCCESS. 정확한 code head의 검토 완료를 확인했다.

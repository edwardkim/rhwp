# PR #10887 셀프 리뷰 — rhwp 크레이트에서 저장소 전용 테스트 자료 제외

## 최종 판정

**일반 병합에 동의한다.** 소스 압축본과 Cargo 패키지가 모두 저장소의 10,000,000바이트 미만 기준을 충족했다.
기존 테스트는 저장소에 남아 실행됐고 실행 파일 4종, 내장 글꼴과 고지도 유지됐다.
배포 전 확인이 필요한 PDF 의존성 문제는 아래에 구분했다.

## 검토 대상

- 작성자와 검토자는 `edwardkim`이다. 작업지시자가 [PR #10887](https://github.com/edwardkim/rhwp/pull/10887) 제출과 CI 성공 후 셀프 리뷰·일반 병합을 승인했다. 별도 리뷰어 요청은 없었다.
- `devel` 기준은 `55b98d26fb3a56e394f838d21b570ae1662c2e66`이고 `packaging/crate-test-exclusions`의 코드 제출본은 `e317da13b717b5d2eedc6e4547b423d3bf22271e`이다.
- [Cargo 매니페스트](../../../Cargo.toml)와 [소스 정책](../../../packaging/crates-io/source-policy.json)의 경로와 처리 순서를 대조했다. 저장소 전용 Rust 파일 27개와 수식 회귀 자료 261개만 제외했다. 원본 288개의 해시와 테스트 등록은 그대로다.
- [사전 검사](../../../scripts/crates_io_source_preflight.py)는 루트 기준의 개별 파일과 지정 폴더 전체를 순서대로 제외한다. 비슷한 이름의 이웃 폴더는 유지하고 일치하지 않는 경로나 지원하지 않는 패턴은 거부한다. [설치 안내](../../../packaging/crates-io/README_PACKAGE.md)에는 저장소에서 테스트하는 방법을 명시했다.

## 로컬 검증

Rust와 Cargo 1.93.1에서 같은 방법으로 측정했다.

| 측정 항목 | 기준 | 제출본 | 감소량 |
| --- | ---: | ---: | ---: |
| Git 소스 압축본(바이트) | 10,162,696 | 9,726,184 | 436,512 |
| Cargo 패키지(바이트) | 10,129,189 | 9,692,465 | 436,724 |
| 패키지 파일 수 | 2,258 | 1,970 | 288 |

- 패키징·릴리즈 계약 검사 54건과 14개 크레이트의 소스 검사가 통과했다. 회귀 검사 입력 3,121개, 통합 대상 48개와 생성 소스 28개를 대조했다. 저장소에서는 기본 기능과 `dev-tools`로 전체 실행 파일의 컴파일을 확인했다.
- 검증용 로컬 레지스트리에서 `rhwp-svg2pdf 0.13.0-rhwp.2`를 공급해 포장했다. 압축을 푼 뒤 최소 기능 검사와 `--no-default-features --features wasm-api,dev-tools` 구성의 실행 파일 4종 빌드·실행이 통과했다. 수식 카탈로그 검사 2건과 MCP 종료 안내 검사 1건도 통과했다.
- Node에서 WASM으로 빈 문서 1쪽을 열고 HWP·HWPX로 저장한 뒤 각각 1쪽으로 다시 열었다. 조판·렌더링 코드나 글꼴 공급 경로는 변경하지 않아 별도 전쪽 시각 대조 대상에 해당하지 않는다.

### 검증 입력 커밋 확인

두 입력 모두 기준과 제출본의 Git 객체가 같고 작업 폴더의 파일도 제출본과 바이트 단위로 일치했다.

| 입력 | SHA-256 |
| --- | --- |
| [빈 문서](../../../saved/blank2010.hwp) | `43f472751fafefb8c66b0f831660ebed51e443a46bebe44c75bba918154ce4c9` |
| [수식 카탈로그](../assets/issue7445/remaining-regressions-20261019/catalog-full-scope/equation-command-catalog-generated-saved-2024.hwp) | `d9e12d2f5ee51ff66d4935e779723c9255113534639722389f252991c85cf313` |

## 원격 검증과 남은 조건

2026년 12월 26일 19시 25분 KST에 코드 제출본의 검사 33개 성공과 7개 생략을 확인했다.
[CI](https://github.com/edwardkim/rhwp/actions/runs/51931215836)의 필수 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51931215836/job/160570170783)에서 준비한 수와 실행한 수가 모두 15,950건이었다.
Native Skia, 프런트엔드 패키지와 lint가 통과했다.
[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51931215859), [렌더링 비교](https://github.com/edwardkim/rhwp/actions/runs/51931215745), [어댑터 비교](https://github.com/edwardkim/rhwp/actions/runs/51931215788), [왕복 저장](https://github.com/edwardkim/rhwp/actions/runs/51931215843), [인쇄 영수증](https://github.com/edwardkim/rhwp/actions/runs/51931215695)도 성공했다.
최초 정책 감사는 작업 시작 전에 실패했다. CI 완료 후 [정책 감사](https://github.com/edwardkim/rhwp/actions/runs/51934321701)가 같은 코드와 기준에서 전체 검사 성공을 게시했다.
이 기록을 포함한 최종 커밋에서 필수 검사와 재사용 판정, 최신 기준과의 병합 가능성을 다시 확인한 뒤 병합한다.

## 배포 전 확인 사항

공개 `rhwp-pdf-import-backend 0.3.78-rhwp.2`로 포장본의 기본 기능을 컴파일하면 변경 전후 모두 같은 위치에서 E0599 두 건과 E0609 세 건이 발생했다.
실제 게시 전에 PDF 관련 의존성의 API 버전과 게시 순서를 맞춰야 한다. 이번 작업에는 게시가 포함되지 않는다.
CLI 분리 설계는 [별도 이슈 #10883](https://github.com/edwardkim/rhwp/issues/10883)에서 계속 다룬다.

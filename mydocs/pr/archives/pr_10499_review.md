# #6970 저장 줄 없는 Square 어울림의 선언 글꼴 전진 검토

## 판정과 보정

[이슈 #6970](https://github.com/edwardkim/rhwp/issues/6970)의 원본 3쪽에서 글줄이 그림과 겹치고 본문 영역을 벗어나는 기존 결함은 현행 devel에서 이미 해소됐다. 현재 Native 3쪽은 전부 100.00%이지만 WASM은 2·3쪽의 폭 오차가 남아 있었다.

원문 한글 슬롯의 Arial에 현대 한글 완성형이 없는 경우, 독립 한컴 2020 Print는 원문에 선언된 함초롬돋움을 공급하며 그 자연 전진 0.97em을 사용한다. 실제 font cmap 확인 범위를 공용 검증 자료에 등록하여 기존 선언 체인의 대체 전진 선택을 복원했다. 실제 영어 슬롯 Arial 및 기존 글꼴 선택 계약을 유지한다.

| 물리 쪽 | Native 이전 / 보정 | fresh WASM 이전 / 보정 |
| --- | --- | --- |
| 1 | 100.00 / 100.00% | 100.00 / 100.00% |
| 2 | 100.00 / 100.00% | 94.88 / 100.00% |
| 3 | 100.00 / 100.00% | 91.27 / 100.00% |

[원인과 실제 프로그램 범위](../assets/issue6970-declared-hangul/cause.md) · [동일 PDF·글꼴 공급·판정](../assets/issue6970-declared-hangul/direct-validation.json).

- [Native 2쪽 review](../assets/issue6970-declared-hangul/native/review-002.png) · [overlay](../assets/issue6970-declared-hangul/native/overlay-002.png)
- [WASM 2쪽 review](../assets/issue6970-declared-hangul/wasm/review-002.png) · [overlay](../assets/issue6970-declared-hangul/wasm/overlay-002.png)
- [Native 3쪽 review](../assets/issue6970-declared-hangul/native/review-003.png) · [overlay](../assets/issue6970-declared-hangul/native/overlay-003.png)
- [WASM 3쪽 review](../assets/issue6970-declared-hangul/wasm/review-003.png) · [overlay](../assets/issue6970-declared-hangul/wasm/overlay-003.png)

2쪽 12pt 제목의 실제 한컴 Print 폭 62.08/31.04/46.56px을 ±1px 원점과 폭으로 고정했다. 고정형 한글 전진은 1,164HU, 인접 영문 숫자는 기존 556HU를 유지한다. 기존 관계형 그림/본문 교차 및 BehindText 대조, 원본 LineSeg 보존 회귀도 유지한다.

## 사전 검증

- Native의 기존 정확 출력과 새 출력 3쪽 각각의 raw PNG SHA가 모두 동일하다. fresh WASM은 같은 9개 설치 글꼴 파일을 공급하고 추가 환경 지정 없이 검사했다. 실제 3쪽의 너비·쪽 소속·내용을 확인했다.
- Mac 최소 글꼴 격리 및 실행별 TMPDIR에서 전체 nextest 15,467 PASS, 0 FAIL, 43 skip (739.288초). 해당 원본의 네 회귀 모두 실제 실행 성공.
- Native Skia 라이브러리 및 CI 지정 회귀 모듈 4,257 PASS, 0 FAIL, 11 ignored. 전체 Rust 사전 게이트 30/30 통과.
- [정본 보호 24종 Native/fresh WASM 5,264쪽](../assets/issue6970-declared-hangul/protected/comparison.json)의 두 자리 공식 표시값 전부 동일. [기여자 공통 보호 검사](../assets/issue6970-declared-hangul/contributor-gate/comparison.json) 8/8 통과. 편람 HWPX Native 383쪽도 같은 보호 실행에서 확인했다.
- [최종 시험 기록](../assets/issue6970-declared-hangul/validation.json). macOS 로컬 fresh WASM은 `--no-opt` 빌드이며 Docker 최적화 빌드는 CI에서 확인한다.

## 최신 devel 보존

#10496 코드 head `fd22752d2e`가 이전 후보의 부모에 이미 포함돼 있다. 병합 `e6a677951b4` 위로 6개 커밋을 무충돌 리베이스했고 range-diff 6/6 동일. 최종 트리 차이는 오늘할일과 #10496 검토 문서 archive 이동뿐이므로 source·test·입력과 모든 보호 조건이 동일하다. 앞 실행 결과를 재사용한다. [SHA 및 리베이스 기록](../assets/issue6970-declared-hangul/validation.json).

## 코드 CI 및 병합 전 판정

최종 코드 head `c6117c59ebb8982eb640721dfd170adb76baf300`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/50226586158), [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50226586089), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50226586062), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50226586103), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50226586012), [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50226586176) 모두 성공했다. 초기 CI Impact Policy Controller 실행은 startup_failure였으나 후속 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50230032771)는 SUCCESS로 확정됐다. 전체 40개 검사 중 성공 32개, 조건부 생략 7개, CodeQL 요약 중립 1개이며 실제 CodeQL 작업은 성공했다.

최종 코드 판정은 승인이다. 검토 기록과 오늘 작업 문서의 후행 커밋 검사 완료 후 병합하고 #6970에 최종 증적을 게시한다.

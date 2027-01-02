# 확장 프로그램의 WASM 패키징 구현 계획

[이슈 #11381](https://github.com/edwardkim/rhwp/issues/11381) · [수행 계획](task_m100_11381.md) ·
`task/11381-extension-wasm-packaging`

## 기존 동작과 원인

- v0.9.3 스토어 제출용 ZIP 세 개에 각각 동일한 30,321,537바이트 엔진이 두 번 들어 있었다.
  Vite가 뷰어와 Worker의 URL에서 `assets/rhwp_bg-*.wasm`을 생성하고 Chrome과 Firefox의
  빌드 스크립트가 `wasm/rhwp_bg.wasm`을 별도로 복사한다. 화면의 설정만 고치면 Worker에서
  다른 파일이 남는다. 고정 경로는 기존 확장의 공개 자원과 배포 검사에서 쓰인다.
- [#11348](https://github.com/edwardkim/rhwp/pull/11348)의 `08ff6eb0e7`과
  `25ad722f8b`에서 웹용 PDF Worker는 분리 모듈을 먼저 읽고 합본으로 복구한다.
  확장에서도 같은 방식으로 묶여 이전 빌드의 `pkg-pdf`가 개입한다. 분리 본체만 넣은
  패키지는 기존 검사 3건을 통과했으나 Chromium과 Firefox에서 PDF 열기가 실패했다.
- #11013의 `6e079f39b5`와 #11348의 `bdc680155d` 이후 Cargo 작업공간에 포함된
  `tools/font-metric-gen`과 `wasm-modules/rhwp-pdf-wasm`이 기존 AMO 안내에서 빠져 있다.
  두 경로를 추가하면 오프라인 Cargo 메타데이터가 13개 멤버를 인식한다.

## 구현 순서

1. Chrome·Firefox Vite 빌드에 화면과 Worker 공통 자산 이름 규칙을 적용한다.
   `wasm/rhwp_bg.wasm`은 한 번만 생성하고 입력 바이너리와 비교한다. 나머지 자산은 기존
   이름과 참조를 유지한다. 분리형 본체를 입력하면 합본을 만드는 명령을 안내하고 빌드를 중단한다.
2. 확장 빌드에서만 PDF Worker가 합본을 바로 선택하도록 한다. 기존 웹의 분리 모듈과 대체 경로를
   보존한다. `pkg-pdf` 유무에 따른 확장 산출물 변화와 잘못된 요청을 검사한다.
3. 기존 `scripts/frontend-extension-dist.test.mjs` 검사에서 실제 패키지의 WASM과 JS를 대조한다.
   엔진 중복, 누락, PDF 기능이 없는 본체와 잘못된 결합을 검출한다. 기존 CI 경로를 활용한다.
4. AMO 소스 묶음의 배포 가이드와 확장 빌드 안내를 갱신한다. 현재 작업공간을 빠짐없이 넣고
   심사용 소스 ZIP에서 테스트 입력, 캐시와 이전 산출물을 제거한다. ZIP 추출 후 Cargo의
   잠금 파일을 유지한 채 정식 WASM과 Firefox 확장을 다시 빌드한다.

## 검증과 복원

- 결함을 재현한 입력과 정상 합본을 비교하고, 이전 분리 모듈이 남은 상태에서도 결과를 대조한다.
  소스에서 새로 만든 합본으로 패키지 내 경로, 바이트, PDF API, CanvasKit과 글꼴을 검사한다.
- Chromium과 Firefox에서 HWP·HWPX와 PDF를 열고 네트워크 연결이 없는 환경을 확인한다.
  Chrome의 뷰어·설정·인쇄·서비스 워커·콘텐츠 스크립트 검사를 실행한다.
  Edge용 ZIP은 Chrome과 파일 해시로 비교하고 Safari는 Chrome 산출물을 복사하는 경로를 점검한다.
- 웹용 분리 상태에서 PDF를 처음 가져올 때 분리 모듈이 로드되는지 대조한다.
  npm 합본, 웹 배포 workflow와 스토어 버전은 변경하지 않는다.
- 기존 패키지나 검증 원본은 덮어쓰지 않는다. 문제가 있으면 이번 변경을 되돌리고
  고정한 소스의 합본으로 다시 빌드한다. PR 제출과 스토어 게시는 이 로컬 작업에 포함하지 않는다.

## CI 검증 보완

2027-01-03에 승인한 추가 범위다. 확장 Worker의 엔진 경로를 `./wasm/rhwp_bg.wasm`으로
바꾼 대조본은 기존 정적 검사와 바인딩 검사 7건을 통과하지만, 브라우저는
`/assets/wasm/rhwp_bg.wasm`을 요청해 가져오기에 실패했다. Firefox 심사용 소스 묶음은
기존 CI에서 만들지 않아 Cargo 작업공간 구성원 누락도 발견하지 못했다.

- 기존 `frontend-package-gates`의 확장 검사에서 Chrome·Firefox 배포용 Worker를
  설치된 Headless Chrome으로 각각 실행한다. 로컬의 공개 PDF를 가져와 한 쪽을 확인하고,
  HWPX로 내보낸 결과와 실제 WASM 요청을 검사한다. 잘못된 상대 경로가 실패하는지도 대조한다.
- 같은 단계에서 `scripts/package-firefox-source.sh`로 AMO 소스 ZIP을 만들어 추출 검사와
  오프라인 Cargo 메타데이터 검사를 거친 뒤 임시 파일을 지운다. 구성원 누락 대조본은 실패해야 한다.
- 개발용 합본과 최적화 합본에서 검사한다. 기존 작업의 실행 조건과 읽기 권한을 유지하고
  재컴파일·게시·캐시·추가 작업을 도입하지 않는다. 문제가 있으면 이번 CI 보완 커밋을 되돌린다.
  Pages의 웹용 분리 빌드 검증은 [#11384](https://github.com/edwardkim/rhwp/issues/11384)에서 다룬다.

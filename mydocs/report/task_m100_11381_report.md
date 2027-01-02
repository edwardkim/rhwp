# 브라우저 확장 프로그램의 합본 엔진과 Firefox 심사용 소스 검증

[이슈 #11381](https://github.com/edwardkim/rhwp/issues/11381) · [구현 계획](../plans/task_m100_11381_impl.md) · 2027-01-03 KST

## 결과

같은 WASM을 사용한 수정 전후 비교에서 세 스토어용 ZIP의 크기가 각각 12,251,290바이트 줄었다.
한 ZIP에 rhwp 엔진을 한 번만 넣는다. 뷰어와 Worker가 각자 초기화할 때 같은 파일을 다시 읽을 수 있다.
엔진 인스턴스 수나 문서 처리 시간의 감소를 측정한 결과로 해석하지 않는다.

| 패키지 | 수정 전 ZIP(바이트) | 수정 후 ZIP(바이트) | 감소율 | 수정 후 파일 수 |
|---|---:|---:|---:|---:|
| Chrome·Edge 각각 | 56,138,811 | 43,887,521 | 21.82% | 117 |
| Firefox | 56,134,236 | 43,882,946 | 21.82% | 115 |

기준은 `bad3093280`, 확장 수정은 `bfa4584dd8`, 소스 포장과 배포 안내를 포함한 검증 커밋은
`fccd1b2439`다. 기준의 Rust 소스에서 기본 기능으로 생성한 32,041,925바이트의 합본을
두 빌드에 공급했다. 배포 전 로컬 비교이며 기존 스토어 버전을 바꾸거나 제출하지 않았다.

- 수정 전에는 Vite의 `assets/rhwp_bg-*.wasm`과 별도 복사한 `wasm/rhwp_bg.wasm`의
  SHA-256이 같았다. 수정 후에는 [공용 빌드 규칙](../../rhwp-shared/extension-wasm.mjs)이
  뷰어·문서 Worker·PDF Worker에 고정 경로 하나를 공급한다. CanvasKit WASM, 글꼴, 라이선스,
  매니페스트는 수정 전후 바이트가 같다.
- 합본만 있는 기존 Chromium 확장은 PDF를 열면서 `/pkg-pdf/rhwp_pdf_wasm.js`를 먼저
  요청하고 `net::ERR_FILE_NOT_FOUND` 뒤에 합본으로 복구했다. 수정 후에는 처음부터 설치된
  합본을 읽는다. 뷰어와 PDF Worker에서 같은 경로의 응답 200을 확인했다.
- 분리형 본체로 빌드한 기존 확장 두 개는 PDF를 열 수 없었는데도 기존 검사 3건이 통과했다.
  [확장 배포 검사](../../scripts/frontend-extension-dist.test.mjs)에 추가한 4건은 이 출력에서
  모두 실패하고 수정 후에는 기존 검사를 포함한 7건이 모두 통과했다.

## 빌드 입력과 사용자 동작

| 검증 | 방법과 결과 |
|---|---|
| 잘못된 입력 | 본체 없음, 분리형 본체, 합본 JS와 분리 WASM, 분리 JS와 합본 WASM을 두 빌드에 각각 넣었다. 8건 모두 이전 dist를 정리하고 합본 빌드 명령을 출력한 뒤 Vite 실행 전에 중단했다. |
| 이전 분리 모듈 | 합본만 있는 상태와 별도 `pkg-pdf/`를 둔 상태의 Chrome 117개·Firefox 115개 파일별 해시가 모두 같다. |
| 오프라인 | 외부 네트워크 인터페이스와 경로가 없는 Linux 네임스페이스에서 Chromium 152와 Firefox 155.0.1의 최종 ZIP 추출본으로 HWP·HWPX·PDF를 각각 열었다. Firefox는 초기 다운로드를 위해 루프백만 켰다. 세 문서 모두 한 쪽이 열리고 빈 화면이나 가져오기 오류가 없었다. |
| 인쇄 | 두 브라우저에서 각 문서의 PDF 저장 명령을 선택하고 시스템 인쇄 호출 직전의 `print.html`을 수집했다. 수정 전후 6쌍의 HTML이 같다. Chromium은 해당 인쇄 화면에서 PDF도 생성해 96dpi 픽셀과 추출 텍스트가 각각 같은지 확인했다. |
| Chrome | Chromium 152와 Chrome for Testing 159에서 최종 ZIP 추출본을 대상으로 `rhwp-chrome/e2e/run.mjs`의 뷰어·설정·인쇄·서비스 워커·콘텐츠 스크립트, 다운로드 감지, 수명 주기 검사를 모두 통과했다. |
| Firefox | `rhwp-firefox/e2e/download-save.test.mjs`에서 뷰어 탭 1개, 다운로드 3건과 편집 내용 보존을 확인했다. 세 문서의 캔버스 레이어를 합친 이미지가 수정 전후 같다. |
| Edge·Safari | Edge ZIP은 Chrome과 바이트가 같다. Safari는 Linux에서 [빌드 스크립트](../../rhwp-safari/build.sh)의 복사·전용 소스 교체 단계를 GNU sed 문법에 맞춰 재현했다. 고정 경로와 CanvasKit 보존, Chrome 전용 도구 제거를 확인했다. Edge 실행, Xcode 빌드·Safari 실행, 스토어 설치와 실물 프린터 출력은 검증하지 않았다. |

오프라인 표본은 `rhwp-studio/public/samples/basic/KTX.hwp`,
`samples/table_merged_grid_column_boundaries.hwpx`, `pdf/lseg-06-multisize-2022.pdf`다.
Chromium 화면에서 HWP와 PDF의 차이는 상태 표시줄의 소요 시간 숫자에만 있었다.
HWPX 화면은 동일했다. Chromium에서 첫 KTX 문서의 인쇄 준비가 초기 관측 시간을 넘겨
검사 도구의 대기 시간을 늘려 다시 확인했다. 같은 환경에서 후보와 기준을 연이어 측정한 결과
각각 17.6초와 18.0초가 걸렸다. 인쇄 준비 지연은 두 빌드에서 모두 관측됐다.

## 웹과 npm

웹 Studio의 분리형 구성에서 [PDF 분리 로딩 검사](../../rhwp-studio/e2e/pdf-import-split-module.test.mjs)
10개 항목을 통과했다. 해당 탭이 받은 모듈 URL을 사용해 작업공간별 절대 경로 의존을 제거했다.
열기 전 분리 모듈 미로딩, 최초 PDF 변환과 편집용 문서 재열기, 미리보기 미지원 후 같은 세션의
내보내기를 확인했다. npm 합본의 기능과 공개 API를 유지했다.

- Studio 분리·합본 각각 `tsc && vite build` 통과. Node 바인딩 준비 후 Studio 테스트 3,194건 통과, 건너뜀 0건.
- 확장 관련 테스트 130건, WASM 바인딩과 편집기 임베드 검사 7건, 배포·승격 절차 검사 24건 통과.
- 변경한 문서의 상대 링크 및 세 매뉴얼 메타데이터 검사 통과. 저장소 전체 검사에서는 기준에 이미 있는
  #8902의 `focused-nextest.log` 링크 누락과 변경 밖 문서 60개의 메타데이터 오류가 남아 있다.

## Firefox 심사용 소스

[배포 절차](../manual/publish_guide.md#확장-배포-빌드)에 따라 Linux에서
Node 24.15.0, npm 11.12.1, Rust 1.93.1, wasm-pack 0.15.2를 사용했다.
기존 안내의 경로로 추출하면 `tools/font-metric-gen`, 이어서 `wasm-modules/rhwp-pdf-wasm`의
Cargo 매니페스트가 없어서 실패했다. [포장 스크립트](../../scripts/package-firefox-source.sh)로
생성한 56,302,738바이트 ZIP에서 심볼릭 링크 6개를 포함해 파일 5,416개의 해시를 대조했고
`cargo metadata --locked --offline --no-deps --format-version 1`이 멤버 13개를 확인했다.

검증 커밋의 ZIP을 별도 위치에 두 차례 추출했다. 두 경우 모두 소스와 ZIP의 SHA-256을 파일별로
대조하고 수정 시각을 갱신했다. Studio·Firefox에서 각각 `npm ci`를 수행하고
`sh scripts/wasm-pack-locked.sh --target web --release`, `npm --prefix rhwp-firefox run build`를
실행했다. Cargo가 해당 소스의 본체를 컴파일한 로그와 wasm-opt 실행을 확인했다.

- 다른 경로에서 만든 Firefox 확장은 파일 115개 중 114개가 일치했다.
  `wasm/rhwp_bg.wasm`은 32,042,144바이트로 219바이트 커졌다. 두 엔진에 같은
  `vendor/` 소스 22개의 서로 다른 절대 경로가 들어 있었다. 이 재빌드본의 오프라인
  HWP·HWPX·PDF 화면과 인쇄용 HTML은 세 문서 모두 제출 후보와 일치했다.
- 최초 합본을 만든 임시 소스 폴더를 옮겨 비운 뒤 같은 경로에 새로 추출한 소스만으로
  재빌드했다. 본체와 의존성을 다시 컴파일하고 최적화한 다음 Firefox의 **115개 파일 모두**에서
  원래 후보와 동일한 SHA-256을 확인했다. 압축 시각과 같은 ZIP 메타데이터는 비교에서 제외했다.

두 번의 재빌드에서 소스 ZIP은 같았다. 소스의 절대 경로가 바뀌면 바이너리 해시가 달라질 수 있으므로
[배포 가이드](../manual/publish_guide.md#확장-배포-빌드)에 동일한 경로에서 재현하는 방법을 기록했다.

| 검증 커밋 `fccd1b2439`의 로컬 파일 | SHA-256 |
|---|---|
| Chrome·Edge 공용 ZIP | `af1682e4e37e4b2441dd5bef851485327fca10a140b60ce7db6b75e9f8dfae39` |
| Firefox ZIP | `c9d3c151f21fa8e58c4f166f622fe44870cbf088889224ea57758b4d7d0f4c5b` |
| Firefox 심사용 소스 ZIP | `77aa6d2d5d2df028cac81c88ef2bb468389d8b0f747524d86e8033c19eb19ae8` |
| 원래 합본 및 같은 경로 재빌드 | `fe4308756ae2d75c330ff322a6c0066edae9ca69ea4f4bd5be886dd2e45d9f01` |
| 다른 경로 재빌드 | `e304824e37e859fcfb82fc4ef0811adeb9f7243d1096112af8e3571ae74684ea` |

## 확장 패키지 CI 검증 보완

`2dea7950ea`에서 [기존 확장 검사 단계](../../.github/workflows/ci.yml)에 실제 PDF 가져오기와
AMO 소스 ZIP 검증을 연결했다. `frontend-package-gates`의 실행 조건, `contents: read`,
`Build & Test` 집계와 Render Diff 경로는 유지했다. 새 작업·WASM 재컴파일·캐시·업로드는 없다.
문제 발생 시 이 커밋을 되돌리면 확장 제품 빌드 수정은 유지하면서 검사 변경을 복원할 수 있다.

- [배포물 검사](../../scripts/frontend-extension-dist.test.mjs)는 Headless Chrome에서 Chrome·Firefox
  각각의 배포용 Worker를 실행한다. 테스트가 [공개 PDF](../../pdf/lseg-06-multisize-2022.pdf)를
  직접 읽어 전달하면 Worker가 로컬 서버에 `/wasm/rhwp_bg.wasm`을 요청하고 한 쪽을 가져온다. 내보낸 HWPX의
  ZIP 헤더와 같은 패키지 바인딩으로 다시 열었을 때의 쪽 수도 검사했다.
- 두 Worker의 엔진 경로만 `./wasm/rhwp_bg.wasm`으로 바꾼 대조본에서 앞선 7건은 통과했다.
  추가한 2건은 모두 `/assets/wasm/rhwp_bg.wasm` 요청에서 HTTP 404로 실패했다.
  정상본은 두 빌드 모두 9건이 통과했다. Firefox 자체 설치 검증은 앞 절의 실측으로 구분한다.
- 심사용 소스 목록에서 `wasm-modules/rhwp-pdf-wasm`만 빼면 추출 후 Cargo 검사에서
  해당 매니페스트 누락으로 단계가 실패했다. 성공·실패 후 모두 임시 ZIP과 추출 폴더가 사라졌다.
- Node 22.18.0과 Chromium 152에서 YAML의 `Verify extension distributions` 명령 전체를
  실행했다. 최적화 합본은 8.82초, 최신 `devel` 병합 트리의 개발용 합본은 15.40초였다.
  각 1회 측정한 로컬 실행 시간이다. Node 24.15.0과 Puppeteer 기본 Chrome에서도 9건이 통과했다.
- 워크플로 계약 Python 402건·Node 248건, 캐시와 WASM 빌드·검증 28건,
  프런트엔드 29건(확장 검사 9건 포함), actionlint 1.7.12가 통과했다.

`2dea7950ea`의 심사용 ZIP은 56,303,774바이트이고 SHA-256은
`048893e5a24ed5848b57265ec239fff8b1b40d6ce7107b36944c167a02dc104c`다.
심볼릭 링크 6개를 포함한 5,416개 파일 중 `fccd1b2439`에서 바뀐 파일은 배포물 검사 스크립트
하나였다. 새 추출본에서 의존성을 다시 설치하고 앞서 검증한 합본으로 Firefox를 빌드한 결과,
115개 파일의 SHA-256이 모두 일치했다. Rust 소스부터의 전체 재빌드는 앞 절에 기록했다.

Pages의 분리 WASM은 [후속 이슈 #11384](https://github.com/edwardkim/rhwp/issues/11384)로
등록했다. 이번 작업은 스토어 제출과 Pages 배포 설정을 변경하지 않는다.

## 통합 전 확인

검증 중 `devel`에 들어온 [#11382](https://github.com/edwardkim/rhwp/pull/11382)는
오늘할일과 과거 PR 기록 세 파일만 변경했다. `27b934c5f4`와 병합 시뮬레이션에서 충돌은
없었고 확장과 심사용 소스의 입력 파일도 그대로였다. 기준 브랜치의 분류기와 정책에 최종 변경
20개를 입력하면 Full CI, 프런트엔드 패키지와 Canvas, Render Diff가 선택된다. 원격 PR 제출·CI와
스토어 게시는 별도 절차다.

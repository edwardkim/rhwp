---
kind: guide
status: active
canonical: mydocs/manual/e2e_verification_guide.md
last_verified: 2027-01-02
---

# CDP를 사용한 E2E 테스트 가이드

Chrome DevTools Protocol(CDP)을 통해 rhwp-studio의 편집 동작을 검사한다.

- Windows Chrome 창에서 편집 과정을 보려면 [Windows Node.js로 연결](#21-wsl2에서-windows-chrome에-연결)한다.
- 화면 없이 검사할 때는 1.1절과 1.3절을 준비한 뒤 [WSL2 로컬 headless 모드](#23-headless-모드-ci용)를 사용한다.

---

## 1. 사전 준비

### 1.1 WASM 빌드

저장소 루트에서 [개발 환경 가이드의 Studio 분리 WASM 구성](dev_environment_guide.md#studio-분리-wasm-구성-11307)에
따라 `pkg/`와 `pkg-pdf/`를 준비한다.

### 1.2 WSL2에서 실행 환경 확인

Windows Chrome을 제어할 때는 WSL2 셸에서 **Windows용 `node.exe`**를 호출한다.
Chrome과 CDP 클라이언트가 모두 Windows에서 실행되므로 WSL2에서 Windows의
디버깅 포트로 직접 연결할 필요가 없다. Windows에 Node.js가 설치되어 있고
WSL2에서 다음 명령이 동작하는지 확인한다.

```bash
node.exe -p "process.platform"  # win32
```

### 1.3 Vite 개발 서버 시작 (WSL2)

각 실행 예시는 저장소 루트에서 시작한다. 이미 7700 포트에 Studio가 떠 있으면
검증할 작업 트리와 WASM을 제공하는지 먼저 확인한다. 다른 작업이 사용 중이면
기존 서버를 유지하고 빈 포트에서 별도 서버를 시작해 `VITE_URL`도 같은 포트로 맞춘다.
새로 시작할 때는 별도 WSL2 터미널에서 실행한다.

```bash
cd rhwp-studio
npx vite --host 127.0.0.1 --port 7700 --strictPort
```

테스트할 Chrome에서 `http://127.0.0.1:7700/`에 접속할 수 있어야 한다.

### 1.4 Chrome 디버깅 모드 시작 (Windows 호스트)

[Chrome 136부터](https://developer.chrome.com/blog/remote-debugging-port) 기본 사용자 데이터
디렉터리에서는 원격 디버깅 옵션이 무시된다. Windows CMD에서 테스트 전용
`--user-data-dir`를 지정해 Chrome을 실행하고, 테스트하는 동안 이 창을 열어 둔다.
CDP 포트는 Windows의 `127.0.0.1`에서만 사용한다.

```cmd
start chrome --remote-debugging-port=19222 --user-data-dir="C:\temp\chrome-debug1"
```

WSL2 셸에서 Windows용 `curl.exe`를 실행한다. 응답 JSON에서 `Browser`와
`webSocketDebuggerUrl`을 확인한다.

```bash
curl.exe --noproxy "*" -fsS --max-time 5 http://127.0.0.1:19222/json/version
```

### 1.5 macOS에서 Chrome을 사용할 때

```bash
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
  --remote-debugging-port=19222 --user-data-dir="$HOME/tmp/chrome-debug1"
```

이 경우 2.1절의 로컬 `node` 명령을 사용한다.

---

## 2. 테스트 실행

### 2.1 WSL2에서 Windows Chrome에 연결

Windows CMD에서 1.4절의 Chrome을 실행한 뒤 WSL2 Bash에서 다음 명령을 실행한다.
Windows Chrome에 테스트 탭이 열리고, 검사가 끝나면 테스트가 연 탭만 닫힌다.

```bash
cd rhwp-studio
CHROME_CDP=http://127.0.0.1:19222 \
VITE_URL=http://127.0.0.1:7700 \
WSLENV="${WSLENV:+$WSLENV:}CHROME_CDP/w:VITE_URL/w" \
node.exe e2e/edit-pipeline.test.mjs --mode=host
```

[`WSLENV`의 `/w` 옵션](https://learn.microsoft.com/en-us/windows/wsl/filesystems#wslenv-flags)은
WSL2에서 Windows 프로그램을 시작할 때 지정한 환경 변수를 전달한다. 위 명령은 기존
`WSLENV` 항목을 유지하고 이번 실행에만 두 변수를 추가한다. `CHROME_CDP`는
Windows Node.js가 연결할 디버깅 주소이고 `VITE_URL`은 Chrome이 열 Studio 주소다.

#### 로컬 Node.js에서 직접 연결하는 경우

macOS에서 Chrome과 Node.js를 함께 실행하거나 WSL2의 [mirrored 모드](https://learn.microsoft.com/en-us/windows/wsl/networking#mirrored-mode-networking)에서
Linux용 `curl`로도 [CDP 응답을 확인](#cdp-연결-실패)했다면 로컬 `node`를 사용할 수 있다.

```bash
cd rhwp-studio
CHROME_CDP=http://127.0.0.1:19222 VITE_URL=http://127.0.0.1:7700 \
node e2e/edit-pipeline.test.mjs --mode=host
```

[공통 헬퍼](../../rhwp-studio/e2e/helpers.mjs)는 `--mode`를 생략하면 `host`로 실행한다.
`CHROME_CDP`의 기본값은 `http://172.21.192.1:19222`이므로 위 명령처럼 주소를 명시한다.

### 2.2 전체 테스트 목록

[`rhwp-studio/e2e/MANIFEST.md`](../../rhwp-studio/e2e/MANIFEST.md)에서 검사별 용도와
샘플, 실행 방법을 확인한다. 스크립트를 추가·변경·삭제할 때는 목록도 갱신하고 저장소 루트에서
`python3 scripts/check_e2e_manifest.py`로 실제 파일과 대조한다.

### 2.3 headless 모드 (CI용)

WSL2의 `node`로 로컬 Chrome을 실행한다. Windows Chrome이나 19222 포트는 필요 없다.

```bash
cd rhwp-studio
node e2e/edit-pipeline.test.mjs --mode=headless
```

특정 Chrome for Testing 버전을 쓰려면 `CHROME_PATH`에 WSL2의 Chrome 실행 파일 경로를 지정한다.

---

## 3. 테스트 구조

### 3.1 공통 패턴 (`runTest`)

모든 테스트는 `helpers.mjs`의 `runTest()` 래퍼를 사용하여 일관된 구조를 따른다:

```javascript
import { runTest, createNewDocument, clickEditArea, assert, screenshot } from './helpers.mjs';

runTest('테스트 제목', async ({ page, browser }) => {
  // 새 빈 문서 생성
  await createNewDocument(page);
  await clickEditArea(page);

  // 테스트 로직...
  assert(condition, '검증 메시지');
  await screenshot(page, 'step-name');
});
```

`runTest()`가 자동으로 처리하는 항목:

| 항목 | 설명 |
|------|------|
| 브라우저 연결 | `launchBrowser()` → CDP 또는 headless |
| 페이지 생성 | `createPage()` → 윈도우 크기 설정 (host: 1280x750, headless: 1280x900) |
| 앱 로드 | `loadApp()` → Vite 서버 + WASM 초기화 대기 |
| 에러 처리 | try/catch → 에러 스크린샷 + `process.exitCode = 1` |
| 탭 정리 | 테스트가 연 탭만 닫기 (호스트 Chrome의 기존 탭 유지) |
| HTML 보고서 | `output/e2e/{테스트명}-report.html` 자동 생성 |

옵션:
- `{ skipLoadApp: true }` — 앱 로드 생략 (hwpctl-basic처럼 별도 HTML 페이지 사용 시)
- `{ isolatedContext: true }` — 새 브라우저 컨텍스트에서 실행해 첫 로드의 글꼴 선택을 재현하고, 테스트가 만든 컨텍스트만 닫는다.

### 3.2 문서 로드 패턴

**새 빈 문서 생성:**

```javascript
await createNewDocument(page);  // eventBus emit + 캔버스 대기
```

**HWP 파일 로드:**

```javascript
const { pageCount } = await loadHwpFile(page, 'biz_plan.hwp');
// samples/ 폴더에서 fetch → WASM loadDocument → 캔버스 대기
```

**일반 편집기의 파일 선택 검증**

```javascript
await loadApp(page, '?layout=standard');
await openSampleInStandardEditor(page, 'issue9833/agri_vocational_education_report.hwp');
```

`openSampleInStandardEditor`는 Vite의 `/samples/`에서 문서를 읽어 Studio의 파일 선택으로 연다.
새 Chrome 컨텍스트의 **로컬 글꼴 감지** 창에서는 **대체 글꼴로 보기**를 선택한다.
파일 열기와 글꼴 준비가 끝나고 해당 문서의 첫 캔버스가 그려지면 다음 테스트 동작을 실행한다.

### 3.3 헬퍼 함수 (helpers.mjs)

#### 브라우저/페이지 생명주기

| 함수 | 설명 |
|------|------|
| `launchBrowser()` | Chrome CDP 연결 또는 headless 시작 |
| `createPage(browser, width?, height?)` | 테스트용 탭 생성 + 크기 설정 |
| `closePage(page)` | 탭 닫기 |
| `closeBrowser(browser)` | 테스트 탭 닫기 + CDP disconnect 또는 headless close |

#### 앱/문서 로드

| 함수 | 설명 |
|------|------|
| `loadApp(page)` | Vite 서버에서 앱 로드 + WASM 초기화 대기 |
| `createNewDocument(page)` | 새 빈 문서 생성 + 캔버스 대기 |
| `loadHwpFile(page, filename)` | HWP 파일 fetch + loadDocument + 캔버스 대기 |
| `openSampleInStandardEditor(page, sample)` | 일반 편집기에서 샘플 파일 선택, 글꼴 대화상자 처리, 새 문서의 첫 화면 대기 |
| `waitForCanvas(page, timeout?)` | 편집 영역 캔버스 대기 |

#### 편집/입력

| 함수 | 설명 |
|------|------|
| `clickEditArea(page)` | 편집 영역 캔버스 클릭하여 포커스 |
| `typeText(page, text)` | 키보드로 텍스트 입력 (글자별 30ms 지연) |

#### 조회/검증

| 함수 | 설명 |
|------|------|
| `getPageCount(page)` | WASM API로 페이지 수 조회 |
| `getParagraphCount(page, secIdx?)` | WASM API로 문단 수 조회 |
| `getParaText(page, secIdx, paraIdx, maxLen?)` | WASM API로 문단 텍스트 조회 |
| `assert(condition, message)` | PASS/FAIL 출력 + 리포터 자동 기록 |
| `screenshot(page, name)` | 스크린샷 저장 + 리포터에 자동 연결 |

#### 테스트 러너

| 함수 | 설명 |
|------|------|
| `runTest(title, testFn, options?)` | 테스트 실행 래퍼 (생명주기 + 에러 처리 + 보고서) |
| `setTestCase(name)` | 보고서 내 테스트 케이스 그룹명 설정 |

### 3.4 WASM API 직접 호출

키보드 입력 외에 WASM API를 직접 호출하여 정밀한 편집 테스트를 수행할 수 있다:

```javascript
const result = await page.evaluate(() => {
  const w = window.__wasm;

  // 텍스트 삽입
  w.doc.insertText(0, 0, 0, 'Hello');

  // 문단 분할
  w.doc.splitParagraph(0, 0, 5);

  // 표 삽입
  const tr = JSON.parse(w.doc.createTable(0, 1, 0, 2, 2));

  // 셀 텍스트 삽입
  w.doc.insertTextInCell(0, tr.paraIdx, tr.controlIdx, 0, 0, 0, 'Cell');

  // 페이지 브레이크
  w.doc.insertPageBreak(0, 0, 5);

  // 문단 병합
  w.doc.mergeParagraph(0, 1);

  // 캔버스 재렌더링 트리거 (WASM API 직접 호출 후 필수)
  window.__eventBus?.emit('document-changed');

  return { pageCount: w.doc.pageCount() };
});
```

> **중요**: WASM API를 직접 호출한 후에는 반드시 `window.__eventBus?.emit('document-changed')`를
> 호출하여 캔버스를 갱신해야 화면에 반영된다. 키보드 입력(`typeText`)은 자동으로 처리된다.

---

## 4. HTML 테스트 보고서

모든 테스트 실행 시 `output/e2e/` 폴더에 HTML 보고서가 자동 생성된다.

### 4.1 보고서 파일

`runTest()`를 사용하는 테스트는 자동으로 보고서를 생성한다:

```
output/e2e/
  blogform-report.html
  copy-paste-report.html
  debug-pagination-report.html
  debug-table-pos-report.html
  debug-textbox-report.html
  edit-pipeline-report.html
  footnote-insert-report.html
  footnote-vpos-report.html
  hwpctl-basic-report.html
  line-spacing-report.html
  page-break-report.html
  responsive-report.html
  shape-inline-report.html
  shift-end-report.html
  text-flow-report.html
  typesetting-report.html
```

### 4.2 보고서 내용

- **요약 대시보드**: Total / Passed / Failed / Skipped 카운트
- **TC별 카드**: 각 테스트 케이스의 assertion 결과 + 스크린샷
- **스크린샷 인라인**: base64로 인코딩되어 별도 파일 없이 단일 HTML로 확인 가능

### 4.3 보고서 확인

2.1절 또는 2.3절의 편집 테스트를 마친 뒤 같은 WSL2 셸의 `rhwp-studio` 디렉터리에서
보고서를 연다. 콘솔의 `SKIP:` 항목도 함께 확인한다.

```bash
explorer.exe "$(wslpath -w ../output/e2e/edit-pipeline-report.html)"
```

### 4.4 assert와 screenshot의 리포터 연동

`assert()`는 PASS/FAIL을 콘솔에 출력하는 동시에 내장 리포터에 자동 기록한다.
`screenshot()`은 스크린샷을 파일로 저장하고, 리포터의 마지막 assertion에 자동 연결한다.

```javascript
await screenshot(page, 'step-01');      // 스크린샷 저장
assert(count === 1, '페이지 수 = 1');   // PASS/FAIL + 리포터 기록 + 스크린샷 연결
```

### 4.5 자체 리포터 사용 (edit-pipeline, responsive)

`TestReporter` 클래스를 직접 사용하면 테스트 케이스 그룹화 등 세밀한 제어가 가능하다:

```javascript
import { TestReporter } from './report-generator.mjs';

const reporter = new TestReporter('나의 테스트');
reporter.pass('TC #1', '텍스트 삽입 성공');
reporter.fail('TC #2', '페이지 수 불일치');
reporter.skip('TC #3', 'API 미지원');
reporter.generate('../output/e2e/my-report.html');
```

---

## 5. 스크린샷

테스트 실행 시 각 단계의 스크린샷이 `rhwp-studio/e2e/screenshots/` 폴더에 저장된다.
스크린샷은 HTML 보고서에 base64로 인라인 포함된다.

```
rhwp-studio/e2e/screenshots/
  cp-01-typed.png
  cp-02-pasted.png
  cp-03-final.png
  edit-01-split.png
  edit-06-table-insert.png
  ...
  error.png              ← 에러 발생 시 자동 촬영
```

---

## 6. 새 테스트 추가 방법

### 6.1 새 빈 문서 테스트

```javascript
import {
  runTest, createNewDocument, clickEditArea, typeText,
  screenshot, assert, getPageCount,
} from './helpers.mjs';

runTest('나의 새 테스트', async ({ page }) => {
  await createNewDocument(page);
  await clickEditArea(page);

  await typeText(page, 'Hello World');
  await screenshot(page, 'my-01-input');

  const pages = await getPageCount(page);
  assert(pages === 1, `페이지 수 확인: ${pages}`);
});
```

### 6.2 HWP 파일 로드 테스트

```javascript
import { runTest, loadHwpFile, screenshot, assert } from './helpers.mjs';

runTest('나의 파일 테스트', async ({ page }) => {
  const { pageCount } = await loadHwpFile(page, 'my-sample.hwp');
  assert(pageCount >= 1, `문서 로드 성공 (${pageCount}페이지)`);
  await screenshot(page, 'my-01-loaded');

  // WASM API 직접 호출
  const text = await page.evaluate(() =>
    window.__wasm?.getTextRange(0, 0, 0, 50) ?? ''
  );
  assert(text.includes('기대하는 텍스트'), `첫 문단 텍스트 확인`);
});
```

### 6.3 검증 패턴

| 패턴 | 사용 함수 |
|------|----------|
| 문단 텍스트 확인 | `getParaText(page, sec, para)` 또는 `w.doc.getTextRange(sec, para, offset, count)` |
| 셀 텍스트 확인 | `w.doc.getTextInCell(sec, para, ctrl, cell, cellPara, offset, count)` |
| 문단 수 확인 | `getParagraphCount(page, sec)` 또는 `w.doc.getParagraphCount(sec)` |
| 페이지 수 확인 | `getPageCount(page)` 또는 `w.doc.pageCount()` |
| 줄 정보 확인 | `JSON.parse(w.doc.getLineInfo(sec, para, offset))` |
| SVG 렌더링 확인 | `w.doc.renderPageSvg(pageNum)` |

---

## 7. 트러블슈팅

### CDP 연결 실패

```
TypeError: Failed to fetch browser webSocket URL
```

WSL2에서 같은 주소를 Windows용 `curl.exe`와 Linux용 `curl`로 각각 확인한다.

```bash
curl.exe --noproxy "*" -fsS --max-time 5 http://127.0.0.1:19222/json/version
curl     --noproxy "*" -fsS --max-time 5 http://127.0.0.1:19222/json/version
```

| 결과 | 확인할 항목 |
|---|---|
| `curl.exe` 실패 | Windows CMD에서 `netstat -ano \| findstr 19222`로 수신 포트를 확인하고 1.4절의 전용 프로필과 실행 옵션을 점검한다. |
| `curl.exe`만 성공 | [2.1절](#21-wsl2에서-windows-chrome에-연결)의 `node.exe` 경로를 사용한다. |
| 둘 다 성공하지만 테스트 연결 실패 | `--mode=host`와 `CHROME_CDP`를 확인한다. `node.exe`를 쓰면 `WSLENV`에도 `CHROME_CDP/w`가 있어야 한다. |
| CDP 연결 후 Studio 로드 실패 | Windows Chrome에서 `VITE_URL`을 직접 열어 7700 포트와 Vite 서버를 확인한다. |

Chrome `159.0.8154.113`을 사용한 개발 PC에서는 WSL2가 `mirrored` 모드여도
Linux의 `curl`은 시간 초과됐고 Windows의 `curl.exe`와 `node.exe`는 연결에 성공했다.
WSL2에서 Windows의 일반 HTTP 서버에 접속해도 시간 초과가 재현되어 Chrome 버전만으로 원인을 단정할 수 없다.

### 캔버스를 찾을 수 없음

```
Error: 편집 영역 캔버스를 찾을 수 없습니다
```

- `VITE_URL`로 지정한 주소에서 Studio가 열리는지 확인
- WASM 빌드(`pkg/`)가 최신인지 확인
- 새 문서 생성 또는 파일 로드 후 캔버스가 생성되었는지 확인

### WASM API 호출 후 화면 미갱신

- `window.__eventBus?.emit('document-changed')` 호출 확인
- `await page.evaluate(() => new Promise(r => setTimeout(r, 300)))` 안정화 대기 추가

### 테스트가 타이밍 문제로 실패

- 첫 문서 열기에서 멈추면 **로컬 글꼴 감지** 창을 확인한다. 일반 편집기 테스트는 [파일 선택 검증](#32-문서-로드-패턴)의 준비 대기를 사용한다.
- `typeText` 대신 `page.keyboard.type(text, { delay: 5 })`로 빠르게 입력
- WASM API 직접 호출로 전환 (키보드 입력보다 안정적)
- 안정화 대기 시간 증가 (`setTimeout` 값 조정)

### 샘플 파일 누락

```
Error: 파일 로드 실패 (biz_plan.hwp): HTTP 404
```

- `rhwp-studio/public/samples/` 폴더에 해당 HWP 파일이 있는지 확인
- `samples/` 폴더에서 복사: `cp samples/biz_plan.hwp rhwp-studio/public/samples/`

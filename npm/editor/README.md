# @rhwp/editor

[![npm](https://img.shields.io/npm/v/@rhwp/editor)](https://www.npmjs.com/package/@rhwp/editor)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

호스팅된 rhwp-studio를 iframe으로 연결하는 JavaScript SDK입니다. 메뉴와 도구 모음이 있는 편집 화면에서
HWP·HWPX를 열고 서식과 표를 편집할 수 있습니다. UI 없이 문서를 직접 처리하려면
[@rhwp/core](https://www.npmjs.com/package/@rhwp/core)를 사용하세요.
버전별 변경 사항과 기여자는 [릴리즈 노트](https://github.com/edwardkim/rhwp/releases)에서 확인할 수 있습니다.

## 빠른 시작

Node.js 24와 Vite로 편집기를 실행합니다. Vite가 `@rhwp/editor` 모듈을 브라우저가 읽을 수 있는 경로로 변환합니다.

```bash
mkdir my-hwp-editor
cd my-hwp-editor
npm init -y
npm install @rhwp/editor
npm install --save-dev vite
```

프로젝트 루트에 `index.html`을 작성합니다.

```html
<!DOCTYPE html>
<html lang="ko">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>내 HWP 에디터</title>
  <style>
    body { margin: 0; }
    #editor { height: 100vh; }
  </style>
</head>
<body>
  <div id="editor"></div>
  <script type="module">
    import { createEditor } from '@rhwp/editor';

    const editor = await createEditor('#editor');
  </script>
</body>
</html>
```

```bash
npx vite --port 3000
```

브라우저에서 `http://localhost:3000`을 열면 [공개 Studio](https://edwardkim.github.io/rhwp/)가
iframe에 표시됩니다. Studio를 직접 운영하는 경우 [자체 호스팅](#자체-호스팅)의 `studioUrl`을 지정하세요.

SDK는 지원되는 Studio와 `MessageChannel` v1을 협상해 바이너리 데이터를 transferable로 전송합니다.
구버전 Studio와 연결하면 기존 `postMessage` 경로로 전환합니다. 호스트와 `studioUrl`은 HTTP(S) URL을
사용합니다. `file:`·`data:` 등 불투명한 origin의 연결은 SDK와 Studio 양쪽에서 거부합니다.

## 웹페이지에서 JavaScript로 제어하기 — `createStudio`

`createStudio`는 `createEditor`의 기능에 더해 Studio의 메뉴와 명령을 제어하고
HwpCtrl API로 문서를 편집할 수 있습니다.

```javascript
import { createStudio } from '@rhwp/editor';

const studio = await createStudio('#app', {
  plugins: ['hwpctrl'],            // HwpCtrl API 사용
  chrome: { statusbar: false },    // 상태 표시줄 숨기기
});

await studio.loadFile(buffer, 'doc.hwp');

// studio 커맨드 — 메뉴·툴바·키보드와 같은 경로를 탑니다
await studio.commands.execute('edit:copy');
const commands = await studio.commands.list();   // {id, label, enabled, opensDialog}

// 문서 편집 — 여러 호출을 한 메시지·한 트랜잭션으로
await studio.hwpctrl.batch(h => {
  h.PutFieldText('기안자', '홍길동');
  h.PutFieldText('기안일', '2026-08-12');
});
const bytes = await studio.hwpctrl.exportBytes();

await studio.hwpctrl.undo();       // 위 배치 전체가 undo 1스텝

// 사용자 캐럿 자리에 누름틀 — HwpCtrl 커서는 화면 캐럿을 따라가지 않으므로 먼저 맞춘다
await studio.hwpctrl.syncCursorFromCaret();   // {list, para, pos} 또는 null
await studio.hwpctrl.call('CreateField', ['이름', '', '기안자']);
studio.destroy();
```

**알아 둘 것 셋.**

- **배치를 쓰세요.** 실측상 100회 호출이 배치면 postMessage 1회·11ms, 개별이면 100회·583ms 입니다
  (약 45배). 배치 하나가 트랜잭션 하나이고 undo 도 1스텝입니다.
- **대화상자를 여는 커맨드는 기본 거절됩니다**(`{ok:false, reason:'needs-dialog'}`). 자동화가 그것을
  열면 사람이 누를 때까지 응답이 멈춥니다. 사용자가 앞에 있는 통합에서는
  `studio.commands.execute(id, params, { allowDialog: true })` 로 풉니다.
  값을 매개변수로 다 받는 커맨드는 대화상자 없이 실행됩니다. 예를 들어 누름틀은
  `studio.commands.execute('insert:field', { name: '기안자', guide: '이름', memo: '' })` 로
  캐럿 위치에 바로 넣습니다(`editable`·`type:'clickhere'` 선택, 잘못된 값은 `reason:'threw'`).
- **컨테이너 이동은 지원하지 않습니다.** iframe 을 다른 요소로 옮기면 브라우저가 문서를 재로드해
  편집 상태가 사라집니다. 화면상의 이동·숨김은 컨테이너 CSS 로 하고(`display:none` 은 상태를
  보존합니다), 정말 옮겨야 하면 `destroy()` 후 다시 만듭니다.

`chrome:{ menu:false }` 로 메뉴를 숨겨도 커맨드 레지스트리는 살아 있어 `commands.execute` 가 계속
동작합니다 — "UI 없는 편집기" 구성이 이것으로 섭니다.

### 검증

브리지 전 계약(자동화·플러그인·hwpctrl·성능)을 한 번에 확인하려면 저장소에서:

```bash
cd rhwp-studio && npm run gate:bridge
```

## PDF 가져오기

PDF를 가져올 수 있는 Studio를 `studioUrl`로 지정합니다. `pdfBytes`는 PDF 파일에서 읽은 `ArrayBuffer`
또는 `Uint8Array`입니다. 아래의 `/studio/`는 호스트와 같은 사이트에 Studio를 배포한 예시 경로입니다.

```javascript
import { createEditor } from '@rhwp/editor';

const editor = await createEditor('#editor', {
  studioUrl: '/studio/',
  requestTimeoutMs: 300_000,
});
await editor.loadFile(pdfBytes, 'input.pdf', { suppressDialogs: false });
const hwpx = await editor.exportHwpx();
```

연결된 Studio에서 쪽별 진행률과 취소를 제공합니다. 사용자가 PDF 설정과 필요한 열기 암호 입력, 로컬 글꼴
선택을 마치면 `loadFile()`이 완료됩니다. `requestTimeoutMs`는 호스트 요청의 대기 시간이며 Studio의
PDF Worker 제한 시간은 별도입니다.
SDK를 업데이트할 때는 호스팅한 Studio도 호환되는 릴리즈로 맞춥니다.
[CLI·Rust·WASM·Worker 시작 예제](https://github.com/edwardkim/rhwp/blob/main/mydocs/manual/pdf_developer_onboarding.md)
와 [English guide](https://github.com/edwardkim/rhwp/blob/main/mydocs/manual/pdf_developer_onboarding_EN.md)를 참고하세요.

## HWP 파일 로드

```javascript
import { createEditor } from '@rhwp/editor';

const editor = await createEditor('#editor');

// 파일 선택 또는 fetch로 HWP 데이터 가져오기
const response = await fetch('document.hwp');
const buffer = await response.arrayBuffer();

// 에디터에 로드
const result = await editor.loadFile(buffer, 'document.hwp');
console.log(`${result.pageCount}페이지 로드 완료`);
```

## API

### createEditor(container, options?)

에디터를 표시할 컨테이너를 아래 두 방법 중 하나로 지정합니다.

**CSS 선택자**로 지정할 때

```javascript
const editor = await createEditor('#editor');
```

**DOM 요소**를 직접 전달할 때

```javascript
const container = document.getElementById('editor');
const editor = await createEditor(container);
```

**옵션:**

| 옵션 | 기본값 | 설명 |
|------|--------|------|
| `studioUrl` | `https://edwardkim.github.io/rhwp/` | rhwp-studio HTTP(S) URL. opaque origin은 지원하지 않음 |
| `width` | `'100%'` | iframe 너비 |
| `height` | `'100%'` | iframe 높이 |
| `renderer` | `'canvas2d'` | 문서 단위 renderer 요청. `auto`, `canvas2d`, `canvaskit` 중 하나 |
| `requestTimeoutMs` | method별 기본값 | 모든 method 제한 시간 override(ms). 일반 10초, load/export 60초 |
| `handshakeTimeoutMs` | `1000` | v1 협상 후 legacy 전환까지의 제한 시간(ms) |

### editor.loadFile(data, fileName?, options?)

HWP 파일을 로드합니다.

```javascript
const result = await editor.loadFile(buffer, 'sample.hwp');
// result = { pageCount: 5 }

// 안내창에서 사용자가 직접 선택하도록 열기
await editor.loadFile(buffer, 'sample.hwpx', { suppressDialogs: false });
```

**options:**

| 옵션 | 기본값 | 설명 |
|------|--------|------|
| `skipUnsavedGuard` | `false` | 미저장 변경 확인 없이 문서 교체 |
| `suppressDialogs` | `true` | 로드 후 안내창(HWPX 검증, 로컬 글꼴 감지) 없이 열기 |

> `suppressDialogs`를 생략하면 검증 경고는 '그대로 열기'로 처리하고 글꼴은 웹 대체 글꼴로
> 표시하여 `loadFile` 응답을 즉시 반환합니다. 안내창(HWPX 비표준 lineseg 검증, 로컬 글꼴
> 감지)에서 사용자가 직접 선택해야 하는 대화형 흐름이 필요하면 `suppressDialogs: false`를
> 명시하세요.

### editor.pageCount()

현재 문서의 페이지 수를 반환합니다.

```javascript
const count = await editor.pageCount();
```

### 문서 에이전트 exact command

서버가 만든 HWP/HWPX 문단 교체 후보는 현재 문서의 epoch, change sequence, 전체 문서 SHA,
target 원문·서식·인접 문맥 SHA를 모두 결속한 뒤 한 snapshot transaction으로 적용할 수 있습니다.

```javascript
const state = await editor.getDocumentState();
const selection = await editor.getSelectionContext();
if (!selection.editable || !selection.target) throw new Error('편집할 수 없는 target');

const receipt = await editor.applyTextCommand({
  schemaVersion: 1,
  commandId: crypto.randomUUID(),
  expectedDocumentEpoch: state.documentEpoch,
  expectedChangeSeq: state.changeSeq,
  expectedDocumentSha256: state.documentSha256,
  target: selection.target,
  expectedBeforeSha256: candidate.beforeSha256,
  expectedFormatSha256: candidate.formatSha256,
  expectedAdjacentContextSha256: candidate.adjacentContextSha256,
  replacement: candidate.replacement,
});

await editor.focusTarget(receipt.target);
const off = editor.onDocumentChanged(event => console.log(event.reason, event.changeSeq));

await editor.revertTextCommand({
  schemaVersion: 1,
  commandId: receipt.commandId,
  expectedDocumentEpoch: receipt.documentEpoch,
  expectedChangeSeq: receipt.afterChangeSeq,
  expectedAfterDocumentSha256: receipt.afterDocumentSha256,
  expectedAfterSha256: receipt.afterTextSha256,
});
off();
```

v1 target은 control·field·혼합 글자 서식이 없는 본문 문단 전체(최대 4,000 Unicode code point)로
제한됩니다. apply 뒤 다른 편집이 있으면 agent revert는 실패합니다. `TRANSACTION_FAILED`와
`RENDER_FAILED`에는 snapshot 복구 여부인 `error.recovered`가 포함됩니다. SHA 정규형과 오류 계약은
[`document_agent_command.md`](https://github.com/edwardkim/rhwp/blob/main/mydocs/tech/wasm_agent_surface/document_agent_command.md)를
참조하세요.

### 누름틀 진입·이탈 이벤트

사용자 캐럿이 누름틀에 들어가거나, 다른 누름틀로 옮기거나, 누름틀 밖으로 나오면 알림을 받습니다.
같은 누름틀 안에서 움직이는 동안은 다시 오지 않습니다. 바깥 화면의 필드 패널에서 현재 누름틀을
강조할 때 씁니다(`field-focus-events-v1`).

```javascript
const off = editor.onFieldChanged((event) => {
  if (event.inField) console.log(event.name, event.guide, event.fieldId);
  else console.log('누름틀 밖');
});
off();
```

### editor.getPageSvg(page?, options?)

특정 페이지를 SVG 문자열로 렌더링합니다. `options.profile` 을 생략하면 편집 화면과 같은 렌더입니다.
인쇄·PDF 용으로는 `{ profile: 'print' }` 를 넘기세요 — 빈 누름틀 안내문처럼 편집 화면에서만 보이는
요소(#3375)가 빠집니다.

```javascript
const svg = await editor.getPageSvg(0);                          // 첫 페이지(화면)
const printSvg = await editor.getPageSvg(0, { profile: 'print' }); // 인쇄용
```

### editor.getRendererDiagnostics(page?)

선택된 renderer와 0부터 시작하는 페이지별 readiness 진단을 반환합니다.
Studio가 `renderer-diagnostics-v1` capability를 제공하지 않으면 명시적으로 실패합니다.
`auto`에서는 문서 capability preflight, 실제 선택 이유, fallback 이유, 문서 revision과
resource generation을 `selection`에서 확인할 수 있습니다. 현재 Studio는 `selection`을
반환하지만, 같은 v1 capability를 제공하는 이전 Studio와의 additive 호환을 위해 이 필드는
없을 수도 있습니다. `selectionError`는 preflight/리소스/replay 실패를, top-level
`initializationError`는 Studio 앱 초기화 실패를 나타냅니다. preflight의
`requiredFontFamilies`는 자동 선택에서 첫 replay 전에 준비해야 하는 문서 폰트 목록입니다.
기존 v1 소비자 호환을 위해 top-level `request.backend.backend`는 계속 `canvas2d` 또는
`canvaskit`만 반환하며, `auto` 요청과 실제 선택 과정은 additive `selection`에서 확인합니다.

```javascript
const diagnostics = await editor.getRendererDiagnostics(0);
console.log(diagnostics.schemaVersion, diagnostics.effectiveBackend);
```

### editor.getFontDecisionTrace(page?, options?)

문자가 document face에서 layout metric과 backend paint 후보까지 도달한 계보를 반환합니다.
`page`는 0부터 시작하고 `maxCharacters`는 1..4096만 허용합니다. 기본값은 1024이며, 상한에 도달하면
조용히 자르지 않고 `status: 'truncated'`, `recordsOmitted`와 reason을 반환합니다. Studio가
`font-decision-trace-v1` capability를 제공하지 않거나 입력이 범위를 벗어나면 명시적으로 실패합니다.

```javascript
const trace = await editor.getFontDecisionTrace(0, { maxCharacters: 256 });
console.log(trace.schemaVersion, trace.status, trace.layoutHash.value);
for (const record of trace.records) {
  console.log(
    record.source.character,
    record.document.face,
    record.layoutMetric.widthSource,
    record.paint.canvas2d.certainty,
    record.paint.canvaskit.certainty,
  );
}
```

`layoutHash`는 backend 환경과 무관한 portable layout 계보를, `normalizedHash`는 현재 backend capability
snapshot까지 포함한 결과를 고정합니다. Canvas2D가 실제 glyph face를 공개하지 않으면 CSS chain만
기록하고 `certainty: 'notObserved'`로 남깁니다. trace는 font 선택 authority나 fallback 교정 API가
아닙니다.

### editor.exportHwp()

현재 편집 중인 문서를 HWP 바이너리로 내보냅니다.

```javascript
const bytes = await editor.exportHwp();
const blob = new Blob([bytes], { type: 'application/x-hwp' });

const url = URL.createObjectURL(blob);
const a = document.createElement('a');
a.href = url;
a.download = 'document.hwp';
a.click();
URL.revokeObjectURL(url);
```

### editor.exportHwpx()

현재 편집 중인 문서를 HWPX(ZIP+XML) 바이너리로 내보냅니다.

```javascript
const bytes = await editor.exportHwpx();
const blob = new Blob([bytes], { type: 'application/vnd.hancom.hwpx' });

const url = URL.createObjectURL(blob);
const a = document.createElement('a');
a.href = url;
a.download = 'document.hwpx';
a.click();
URL.revokeObjectURL(url);
```

### editor.exportHwpVerify()

HWP 직렬화 + 자기 재로드 검증 메타데이터를 반환합니다 (#178).
검증 메타데이터만 반환하며, 실제 HWP bytes 가 필요하면 `exportHwp()` 를 별도 호출하세요.

```javascript
const verify = await editor.exportHwpVerify();
// {
//   bytesLen: 678912,
//   pageCountBefore: 9,
//   pageCountAfter: 9,
//   recovered: true
// }
if (!verify.recovered || verify.pageCountBefore !== verify.pageCountAfter) {
  console.warn('HWP 직렬화 검증 실패', verify);
}
```

### editor.exportHml()

현재 편집 중인 문서를 HML(XML) 바이너리로 내보냅니다.

```javascript
const bytes = await editor.exportHml();
const blob = new Blob([bytes], { type: 'application/xml' });

const url = URL.createObjectURL(blob);
const a = document.createElement('a');
a.href = url;
a.download = 'document.hml';
a.click();
URL.revokeObjectURL(url);
```

### editor.getHmlSaveState()

현재 문서의 HML 저장 가능 여부와 blocker 목록을 반환합니다.
저장 가능 여부는 `hmlSavable`로 판정하고, 실패 원인은 `blockers` 배열로 표시하세요.
`exportHml()`의 오류 문자열을 파싱하지 마세요.

```javascript
const state = await editor.getHmlSaveState();
// {
//   sourceFormat: 'hwp',
//   hmlSavable: false,
//   blockers: [
//     {
//       code: 'HML_SOURCE_REQUIRED',
//       xmlPath: '/HWPML',
//       message: 'HML source metadata is required',
//       preserved: false
//     }
//   ]
// }

if (state.hmlSavable) {
  const bytes = await editor.exportHml();
  // ... 저장 진행
} else {
  for (const item of state.blockers) {
    console.warn(`HML 저장 불가 [${item.code}] ${item.xmlPath} — ${item.message}`);
  }
}
```

**반환값:**

| 필드 | 타입 | 설명 |
|------|------|------|
| `sourceFormat` | `string` | 현재 문서의 원본 형식 — `'hwp'`, `'hwpx'`, `'hml'` |
| `hmlSavable` | `boolean` | HML로 저장 가능하면 `true` |
| `blockers` | `HmlSaveBlocker[]` | 저장을 막는 요소 목록. `hmlSavable`이 `true`이면 빈 배열 |

**`HmlSaveBlocker`:**

| 필드 | 타입 | 설명 |
|------|------|------|
| `code` | `string` | blocker 종류 코드 |
| `xmlPath` | `string` | 해당 요소의 XML 경로 |
| `message` | `string` | 사람이 읽을 수 있는 사유 |
| `preserved` | `false` | 항상 `false` — 해당 요소가 HML로 보존되지 않음을 뜻함 |
### editor.notifySaved(fileName?)

내보내기 바이트의 영속화(서버 업로드 또는 호스트 핸드오프) 완료를 스튜디오에
통지합니다 (#2660). 통지 시 스튜디오는 미저장(dirty) 상태를 해제하고 자동복구
draft(IndexedDB)를 삭제합니다. **draft 삭제가 완료된 뒤 resolve**되므로, resolve
이후 창을 닫아도 안전합니다.

```javascript
const bytes = await editor.exportHwp();
await uploadToServer(bytes);        // 호스트 저장
await editor.notifySaved();         // 저장 완료 통지 — dirty 해제 + 복구 draft 삭제
```

- `fileName` (선택): 호스트가 저장에 사용한 파일 이름. 전달하면 스튜디오의 현재
  파일 이름이 갱신됩니다.
- 반환: `{ ok: true, wasDirty: boolean }` — `wasDirty`는 통지 시점에 미저장
  변경이 있었는지 여부(멱등 호출 관찰용).
- 스튜디오가 `notify-saved-v1` capability를 광고하지 않으면(구버전 스튜디오 또는
  legacy 폴백 연결) 요청을 보내지 않고 예외를 던집니다.

### editor.destroy()

에디터를 제거합니다.

```javascript
editor.destroy();
```

## 저장 계약 — 내보내기와 저장 완료 통지

`exportHwp()`/`exportHwpx()`/`exportHml()`은 직렬화 바이트만 반환하며 **문서를
"저장됨"으로 표시하지 않습니다.** 호스트 저장(업로드)이 실패할 수 있으므로,
스튜디오는 호스트가 `notifySaved()`로 확정하기 전까지 자동복구 draft를
보존합니다. 통지 없이 종료하면 다음 실행 시 "문서 복구" 안내가 표시됩니다.

**iframe 임베드 (업로드 확정 후 통지):**

```javascript
const bytes = await editor.exportHwp();
try {
  await uploadToServer(bytes);
  await editor.notifySaved();       // 업로드 "성공 시에만" 호출
} catch (error) {
  // 통지하지 않음 — 복구 draft가 보존되어 재시도/복구 가능
}
```

**팝업 통합 (핸드오프 즉시 통지 후 닫기):**

스튜디오를 `window.open`으로 띄우고 `window.opener.postMessage`로 바이트를
넘기는 통합에서는, 핸드오프 시점에 통지하고 닫습니다. 바이트를 수신한 호스트가
이후 영속화(재시도 포함)를 책임집니다.

```javascript
window.opener?.postMessage(
  { action: 'documentExported', content: base64, format: 'hwp' },
  HOST_ORIGIN,                       // '*' 대신 반드시 명시적 오리진 사용 (문서 유출 방지)
);
await editor.notifySaved();          // draft 삭제 완료까지 대기
window.close();
```

SDK 없이 스튜디오 페이지 안에서 직접 통합(포크/주입)하는 경우에는 같은 동작의
`window.rhwpStudio.notifySaved(fileName?)`를 사용할 수 있습니다.

## 디버깅 도구 — rhwpDev

iframe 안의 rhwp-studio에는 **개발 모드 전용 디버깅 헬퍼** `rhwpDev`가 내장되어 있습니다. 검색, 커서 이동, 문단 ID 점검 등을 콘솔에서 직접 호출할 수 있습니다.

### 호스트가 쓰는 암호 보호 저장

SDK의 `password-save-v1`으로 현재 보호 상태를 읽고, 편집 중인 리비전의 암호화 바이트를
받을 수 있습니다. 같은 내보내기에서 생성된 `contentLoss` 보고서를 쓰기 전에 확인할 수
있습니다. 호스트는 영속 쓰기가 성공한 후 반환된 식별자로 저장을 확정합니다.

```js
const state = await editor.getSaveProtectionState();
const saved = await editor.exportPasswordProtectedDocument({
  schemaVersion: 1,
  format: 'hwpx',
  password: await requestPassword(),
  expectedDocumentEpoch: state.documentEpoch,
  expectedChangeSeq: state.changeSeq,
});

await writeDocumentDurably(saved.bytes);
await editor.acknowledgeHostSave({
  schemaVersion: 1,
  exportId: saved.exportId,
  documentEpoch: saved.documentEpoch,
  changeSeq: saved.changeSeq,
  format: saved.format,
  protection: saved.protection,
  fileName: 'document.hwpx',
});
```

`getSaveProtectionState()`는 마지막으로 확정된 `persistedProtection`과
`requiresPasswordForSave`, 현재 `loadedFormat`(`hwp3`, `hwp5`, `hwpx`), 문서 세대와
편집 순번을 반환합니다. `format: 'hwp'`는 HWP5 바이트를 생성합니다. HWP3 입력에도
같은 HWP5 변환이 적용됩니다. 새 암호는 JavaScript 문자열 길이 5 이상, UTF-8 4096바이트
이하여야 합니다. 저장이 확정된 뒤에도 다음 내보내기에는 암호를 다시 전달해야 합니다.

내보내기만으로는 dirty와 자동복구 draft가 유지됩니다. 쓰기 실패나 취소 시 확인 호출을
생략하세요. 문서 교체나 추가 편집이 있었다면 `STALE_SAVE_REVISION` 오류가 반환됩니다.
문서를 여는 중에는 `DOCUMENT_OPEN_PENDING`이 반환되므로 열기가 끝난 뒤 상태를 다시
조회합니다. 가장 최근에 성공한 암호 내보내기 한 건을 한 번 확정할 수 있습니다. 같은
Studio 세션에서 내보내기부터 쓰기와 확인까지 순서대로 처리하세요. 일치하는 확인이
들어오면 보호 상태와 선택적 파일명을 갱신하고 저장된 리비전의 dirty와 draft를 정리합니다.
평문 호스트 저장은 기존 `notifySaved(fileName?)`를 사용합니다.

암호 보호 메서드 세 개는 `rhwp-connect`와 `rhwp-connected`에서
`password-save-v1`을 협상한 MessagePort에서 사용할 수 있습니다. 구버전 연결에서는
`UNSUPPORTED_CAPABILITY`가 반환되며, 레거시 window 요청은
`UNSUPPORTED_TRANSPORT`로 거부됩니다. HTTP(S) iframe의 연결은 기존 부모 창과 정확한
origin으로 제한됩니다. custom-scheme WebView는 최상위 Studio 창 본인이
`transferable-array-buffer`와 `password-save-v1`을 협상하고 같은 창에 MessagePort를
전달할 수 있습니다. window 연결 메시지에는 handshake 정보만 포함하고 이후 요청은
확정된 port로 보냅니다.

Studio는 암호를 요청 범위에서 사용하며 장기 상태, 응답, 진단, DOM, URL, 저장소에
기록하지 않습니다. JavaScript와 WASM의 문자열 메모리를 완전히 지운다는 보장은 없습니다.

### 접근 방법

`rhwpDev`는 **iframe 내부 window**에 등록됩니다. 브라우저 DevTools의 콘솔 컨텍스트를 iframe으로 전환한 후 호출하세요.

**Chrome / Edge:** DevTools 콘솔 좌측 상단의 컨텍스트 드롭다운(`top ▾`)에서 `rhwp-studio iframe` 선택

**Firefox:** 콘솔 우측 상단의 `iframe` 버튼 → iframe URL 선택

```javascript
// iframe 컨텍스트로 전환 후
rhwpDev.help();   // 사용법 안내
```

> **주의:** rhwp-studio가 DEV 모드(vite dev server)로 빌드된 경우에만 `rhwpDev`가 등록됩니다. 프로덕션 빌드(기본 호스팅 URL `https://edwardkim.github.io/rhwp/`)에는 포함되지 않습니다. 디버깅 도구가 필요하면 셀프 호스팅 환경에서 `vite dev` 모드로 실행하세요.

### 주요 메서드

#### rhwpDev.search(text, includeCells?)

문서 영역에서 모든 매치를 일괄 검색합니다. 반환: `SearchHit[]`

```javascript
const hits = rhwpDev.search("사업계획");
// → 9 match(es), console.table 자동 표시
//
// [{sec: 0, para: 2, charOffset: 0, length: 13}, ...]

// 표 셀/글상자 내부 포함
const allHits = rhwpDev.search("사업계획", true);
```

#### rhwpDev.goto(hit, options?)

SearchHit으로 커서를 이동하고 화면을 스크롤합니다. 반환: `boolean`

```javascript
const hits = rhwpDev.search("사업계획");

// 3번째 매치로 이동 + 선택 (인덱스 2)
rhwpDev.goto(hits[2]);

// 캐럿만 이동 (선택 없음)
rhwpDev.goto(hits[2], { select: false });

// 한 줄 패턴
rhwpDev.goto(rhwpDev.search("text")[0]);
```

#### rhwpDev.showAllIds(pageNum?)

페이지의 모든 문단 ID를 `console.table`로 표시합니다.

```javascript
rhwpDev.showAllIds(0);    // 첫 페이지만
rhwpDev.showAllIds();     // 전체 페이지
```

#### rhwpDev.findNearest(targetId, pageNum?)

가장 가까운 paragraph 인덱스를 검색합니다.

```javascript
rhwpDev.findNearest(618);
// → { paraIdx: 0, distance: 618, text: "...", container: "cell[p0,c2,i0]" }
```

#### rhwpDev.help()

전체 사용법과 예시를 콘솔에 출력합니다.

### SearchHit 구조

```typescript
interface SearchHit {
  sec: number;          // 구역 인덱스
  para: number;         // 본문: 문단 인덱스 / 셀: parentPara
  charOffset: number;   // 문단 내 글자 오프셋
  length: number;       // 매치 길이
  cellContext?: {       // 셀/글상자 매치 시
    parentPara: number;
    ctrlIdx: number;
    cellIdx: number;
    cellPara: number;
  };
}
```

### 활용 예시 — 매치 일괄 강조

```javascript
// 모든 "회사" 매치를 순차적으로 보여주기
const hits = rhwpDev.search("회사");
let i = 0;
setInterval(() => {
  if (i >= hits.length) return;
  rhwpDev.goto(hits[i++]);
}, 1500);
```

## 글꼴 안내

편집 화면의 글꼴은 iframe 안의 Studio가 제공하거나 브라우저에서 사용할 수 있는 글꼴을 선택합니다.
기본 공개 Studio에는 Noto Sans KR·Pretendard 등 대체 글꼴이 포함됩니다. 로컬 글꼴의 사용 가능 여부와
실제 선택 결과, 렌더링 환경에 따라 글자 간격과 줄바꿈이 달라질 수 있습니다.

자체 배포 시 `dist/`의 `fonts/` 경로도 함께 올립니다. 제공하는 글꼴과 이용 조건은
[Studio 배포 글꼴 목록](https://github.com/edwardkim/rhwp/blob/main/assets/fonts/FONTS.md)을 참고하세요.

## 자체 호스팅

설치한 SDK와 호환되는 [rhwp 릴리즈 태그](https://github.com/edwardkim/rhwp/releases)에서 빌드합니다.
[개발 환경 가이드](https://github.com/edwardkim/rhwp/blob/main/mydocs/manual/dev_environment_guide.md#wasm-빌드)에 따라
빌드 도구를 준비한 뒤 저장소 루트에서 WASM 패키지를 먼저 생성합니다.
자체 배포본의 정적 `public/` 경로도 같은 WASM 패키지로 맞춥니다.

```bash
python3 scripts/measure_render_diff_wasm.py --profile release --build-mode standard
python3 scripts/sync_studio_wasm.py
cd rhwp-studio
npm ci
npx vite build --base=/studio/
```

`dist/` 전체를 HTTP(S) 서버의 `/studio/`에 배포합니다. 다른 경로에 배포하면 `--base`와 `studioUrl`을
그 경로에 맞춥니다. 외부 웹 글꼴을 사용하지 않는 환경에서는 Studio 빌드 때 다음 스위치를 적용합니다.

```bash
RHWP_DISABLE_EXTERNAL_WEBFONTS=1 npx vite build --base=/studio/
```

```javascript
const editor = await createEditor('#editor', {
  studioUrl: 'https://your-domain.com/studio/',
});
```

## Third-Party Licenses

`@rhwp/editor` 패키지에는 MIT 라이선스의 JavaScript SDK와 타입 정의가 포함됩니다. Studio UI·WASM·글꼴은
연결한 Studio 배포본에서 제공합니다. Studio를 자체 배포할 때는 해당 태그의
[서드파티 고지](https://github.com/edwardkim/rhwp/blob/main/THIRD_PARTY_LICENSES.md)와
[글꼴 라이선스](https://github.com/edwardkim/rhwp/blob/main/assets/fonts/FONTS.md)를 확인하세요.

## Notice

본 제품은 한글과컴퓨터의 한글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.

## Trademark

"한글", "한컴", "HWP", "HWPX"는 주식회사 한글과컴퓨터의 등록 상표입니다.
본 패키지는 한글과컴퓨터와 제휴, 후원, 승인 관계가 없는 독립적인 오픈소스 프로젝트입니다.

## License

MIT

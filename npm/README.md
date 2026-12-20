# @rhwp/core

[![npm](https://img.shields.io/npm/v/@rhwp/core)](https://www.npmjs.com/package/@rhwp/core)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

브라우저에서 HWP·HWPX를 열고 SVG로 렌더링하거나 문서를 편집·저장하는 Rust 기반 WASM API입니다.
메뉴와 도구 모음이 있는 편집 화면을 넣으려면 [@rhwp/editor](https://www.npmjs.com/package/@rhwp/editor)를 사용하세요.
버전별 변경 사항과 기여자는 [릴리즈 노트](https://github.com/edwardkim/rhwp/releases)에서 확인할 수 있습니다.

## 빠른 시작

Node.js 24와 Vite로 HWP·HWPX의 첫 쪽을 표시하는 브라우저 앱을 만듭니다.

### 1. 프로젝트 생성

```bash
mkdir my-hwp-viewer
cd my-hwp-viewer
npm init -y
npm install @rhwp/core
npm install --save-dev vite
```

### 2. WASM 파일 복사

Vite의 `public/`에 설치한 패키지의 WASM을 복사합니다. 패키지를 업데이트할 때 다시 복사해
JavaScript와 WASM의 버전을 맞춥니다.

```bash
mkdir public
cp node_modules/@rhwp/core/rhwp_bg.wasm public/
```

### 3. HTML 작성 — `index.html`

```html
<!DOCTYPE html>
<html lang="ko">
<head>
  <meta charset="UTF-8" />
  <title>HWP 뷰어</title>
</head>
<body>
  <h1>HWP 뷰어</h1>
  <input type="file" id="file-input" accept=".hwp,.hwpx" />
  <p id="status">파일을 선택해주세요.</p>
  <div id="viewer"></div>
  <script type="module" src="/main.js"></script>
</body>
</html>
```

### 4. JavaScript 작성 — `main.js`

```javascript
import init, { HwpDocument } from '@rhwp/core';

// ① 텍스트 폭 측정 함수 등록 (필수 — 아래 "왜 필요한가?" 참고)
let ctx = null;
let lastFont = '';
globalThis.measureTextWidth = (font, text) => {
  if (!ctx) ctx = document.createElement('canvas').getContext('2d');
  if (font !== lastFont) { ctx.font = font; lastFont = font; }
  return ctx.measureText(text).width;
};

// ② WASM 초기화
await init({ module_or_path: '/rhwp_bg.wasm' });
document.getElementById('status').textContent = '준비 완료!';

// ③ 파일 선택 시 렌더링
document.getElementById('file-input').addEventListener('change', async (e) => {
  const file = e.target.files[0];
  if (!file) return;

  const viewer = document.getElementById('viewer');
  const status = document.getElementById('status');
  viewer.replaceChildren();
  let doc;
  try {
    const buffer = new Uint8Array(await file.arrayBuffer());
    doc = new HwpDocument(buffer);
    viewer.innerHTML = doc.renderPageSvg(0);
    status.textContent = `${file.name} — ${doc.pageCount()}페이지`;
  } catch (error) {
    status.textContent = `문서를 열 수 없습니다. ${String(error)}`;
  } finally {
    doc?.free();
  }
});
```

### 5. 실행

```bash
npx vite --port 3000
```

브라우저에서 `http://localhost:3000`을 열고 HWP 또는 HWPX 파일을 선택하세요.

## API

### 초기화

```javascript
import init, { HwpDocument } from '@rhwp/core';
await init({ module_or_path: '/rhwp_bg.wasm' });
```

### 문서 로드

초기화 후 아래 두 방법 중 하나로 문서를 엽니다. 사용을 마치면 `doc.free()`를 호출하세요.

**파일 선택** — 빠른 시작의 파일 입력에서 사용자가 파일을 선택한 뒤 실행합니다.

```javascript
const file = document.getElementById('file-input').files[0];
if (!file) throw new Error('파일을 선택하세요.');
const doc = new HwpDocument(new Uint8Array(await file.arrayBuffer()));
```

**URL** — 서버에서 문서 파일을 가져옵니다.

```javascript
const resp = await fetch('/sample.hwp');
if (!resp.ok) throw new Error(`문서 요청 실패 (HTTP ${resp.status})`);
const doc = new HwpDocument(new Uint8Array(await resp.arrayBuffer()));
```

### PDF 가져오기

npm 표준 배포본은 PDF 가져오기, JBIG2·JPEG 2000 디코딩, ICC 색 변환과 자원 한도 내의 xref 복구를 지원합니다.
초기화 후 `JSON.parse(HwpDocument.getPdfImportSupport())`로 현재 WASM의 지원 범위를 확인합니다.
`pdfBytes`는 파일에서 읽은 `Uint8Array`입니다. 다음 예제는 첫 쪽을 가져와 HWPX로 내보냅니다.

```javascript
function convertFirstPdfPage(pdfBytes) {
  const doc = HwpDocument.importPdf(pdfBytes, {
    sourcePages: [0], layout: 'fidelity', resourceProfile: 'standard',
  });
  try {
    return {
      diagnostics: JSON.parse(doc.getPdfImportDiagnostics()),
      hwpx: doc.exportHwpx(),
    };
  } finally {
    doc.free();
  }
}
```

`options`는 객체이며 `sourcePages`는 0-based 엄격 증가 배열입니다. 생략하면 전체 쪽입니다.
`layout: 'editable'`은 본문 문단을 재편집하기 쉬운 구역 흐름으로 가져옵니다. 열기 암호는
`password`로 전달합니다. 결과 HWP/HWPX가 입력 PDF 암호를 자동 승계하지는 않습니다.
표준 입력은 64 MiB·선택 1,024쪽이며 다른 버퍼·명령·그림 예산도 함께 적용됩니다.
`resourceLimits`는 프로필 이내로 낮추는 policy 객체이며 CLI의 `execution`은 받지 않습니다.
오입력은 `PDF_PASSWORD_INVALID`, 암호 누락은 `PDF_PASSWORD_REQUIRED`, 자원 초과는
`PDF_RESOURCE_LIMIT`입니다. 미지원 표현은 `PDF_*_UNSUPPORTED`로 구분합니다.

`importPdf()`는 동기 호출입니다. 대형 PDF를 처리할 때는 별도 Worker에서 실행하고, 호스트가 Worker를
종료하고 다시 만들어 취소합니다. 쪽별 진행률과 취소가 필요하면 저장소의 `rhwp-shared/pdf/`를
별도로 배치하는 [PDF 개발자 시작 안내](https://github.com/edwardkim/rhwp/blob/main/mydocs/manual/pdf_developer_onboarding.md)와
[영문 안내](https://github.com/edwardkim/rhwp/blob/main/mydocs/manual/pdf_developer_onboarding_EN.md)를 참고하세요.
전체 parser 할당 상한은 미입증입니다
(`parserAllocationBoundsProven=false`). 스캔 문자는 OCR하지 않으며 글꼴·정밀 paint·표 추론은
[지원 경계](https://github.com/edwardkim/rhwp/blob/main/mydocs/manual/security_feature_limits.md)를 따릅니다.

### SVG 렌더링

```javascript
const svg = doc.renderPageSvg(0);   // 첫 페이지
document.getElementById('viewer').innerHTML = svg;
```

### 페이지 네비게이션

```javascript
const total = doc.pageCount();
for (let i = 0; i < total; i++) {
  const svg = doc.renderPageSvg(i);
  // ...
}
```

### 편집 API

`HwpDocument` 는 텍스트·표·그림·필드·서식을 편집하는 API 를 제공합니다. 대부분의
편집 메서드는 결과를 JSON 문자열로 반환합니다.

```javascript
// 텍스트 삽입 (구역 0, 문단 0, 오프셋 0)
doc.insertText(0, 0, 0, '안녕하세요');

// 표 생성 (2행 2열)
doc.createTable(0, 0, 0, 2, 2);
```

전체 편집 API 목록과 시그니처는 패키지에 포함된 타입 정의 `rhwp.d.ts` 를 참고하세요
(IDE 자동완성으로 인자·반환 타입을 확인할 수 있습니다).

### options object 변형 (`*Ex`) — 권장

인자가 많은 편집 API 는 **options object 변형 `<이름>Ex(optionsJson)`** 을 함께
제공합니다. positional 인자 대신 JSON 문자열로 호출하므로, 라이브러리 버전이 올라가며
인자가 추가·변경돼도 호출부가 덜 깨집니다(0.x 단계 권장).

```javascript
// positional — 인자 위치가 바뀌면 호출부를 모두 수정해야 함
doc.insertPicture(0, 0, 0, '', imageBytes, 4000, 3000, 100, 80, 'png', '', null, null);

// options object (권장) — 필드 추가/순서 변경에 안전
doc.insertPictureEx(
  JSON.stringify({
    sectionIdx: 0, paraIdx: 0, charOffset: 0,
    width: 4000, height: 3000, naturalWidthPx: 100, naturalHeightPx: 80,
    extension: 'png',
  }),
  imageBytes, // 이미지 바이너리는 별도 인자(Uint8Array)
);
```

- 키는 camelCase(`section_idx` → `sectionIdx`). 선택 키는 생략 시 기본값으로 처리됩니다.
- 반환값과 동작은 positional 버전과 동일합니다.
- 이미지 같은 바이너리 데이터는 JSON 이 아니라 별도 인자로 받습니다.
- 어떤 메서드에 `*Ex` 가 있는지는 `rhwp.d.ts` 에서 `Ex(options` 로 확인할 수 있습니다.

> 0.x 단계라 편집 API 시그니처가 바뀔 수 있습니다. 인자가 많은 API 는 `*Ex` 사용을
> 권장하며, 변경 사항은 [CHANGELOG.md](https://github.com/edwardkim/rhwp/blob/main/CHANGELOG.md)의
> `### API` 항목에 기록합니다.

## 필수 설정: measureTextWidth

WASM 내부에서 텍스트 레이아웃(줄바꿈, 정렬 등)을 계산할 때
브라우저의 Canvas 텍스트 측정 API가 필요합니다.
**WASM 초기화 전에 반드시 등록**해야 합니다.

```javascript
let ctx = null;
let lastFont = '';
globalThis.measureTextWidth = (font, text) => {
  if (!ctx) ctx = document.createElement('canvas').getContext('2d');
  if (font !== lastFont) { ctx.font = font; lastFont = font; }
  return ctx.measureText(text).width;
};
```

### 왜 필요한가?

HWP 문서의 텍스트 배치(줄바꿈 위치, 양쪽 정렬 간격)를 정확하게 계산하려면
각 글자의 실제 렌더링 폭을 알아야 합니다.
WASM 내부에는 브라우저 폰트에 접근할 수 없으므로,
JavaScript의 `Canvas.measureText()`를 콜백으로 호출합니다.

## 폰트 설정 가이드

### SVG 렌더링과 폰트

`renderPageSvg()`가 생성하는 SVG는 CSS `font-family` 속성으로 폰트를 지정합니다.
HWP 문서에서 사용된 폰트(한컴바탕, HY명조 등)가 사용자 환경에 없으면 **글자가 대체 폰트로 표시**되어 줄 바꿈 위치나 글자 간격이 원본과 달라질 수 있습니다.

### 권장: 오픈소스 폴백 폰트 로드

웹 글꼴은 호스트 페이지에서 공급합니다. 아래 예시의 Noto·나눔 글꼴을 브라우저의 대체 글꼴로
사용할 수 있습니다.

```html
<!-- Google Fonts CDN -->
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Noto+Sans+KR:wght@400;700&family=Noto+Serif+KR:wght@400;700&family=Nanum+Gothic&family=Nanum+Myeongjo&display=swap">
```

또는 셀프 호스팅:

```css
@font-face {
  font-family: 'Pretendard';
  src: url('/fonts/Pretendard-Regular.woff2') format('woff2');
  font-weight: 400;
}
@font-face {
  font-family: 'Pretendard';
  src: url('/fonts/Pretendard-Bold.woff2') format('woff2');
  font-weight: 700;
}
```

직접 공급하는 웹 글꼴은 첫 문서 로드 전에 `document.fonts.load()`로 필요한 글꼴이 준비될 때까지
기다립니다. 사용 가능한 글꼴과 글리프에 따라 브라우저에서 선택하는 대체 글꼴이 달라집니다.
[글꼴 대체 정책](https://github.com/edwardkim/rhwp/blob/main/mydocs/tech/font_fallback_strategy.md)을 참고하세요.

## 지원 기능

- **HWP 5.0** (바이너리) + **HWPX** (XML) 파싱
- 문단, 표, 수식, 이미지, 차트, 도형 렌더링
- 페이지네이션 (다단, 표 행 분할)
- 그림 자르기(crop), 이미지 테두리선
- SVG 출력
- 머리말/꼬리말/바탕쪽/각주/미주

## 링크

- **[온라인 데모](https://edwardkim.github.io/rhwp/)**
- **[GitHub](https://github.com/edwardkim/rhwp)**
- **[CHANGELOG.md](https://github.com/edwardkim/rhwp/blob/main/CHANGELOG.md)** — 버전별 변경·호환성·기여자 기록
- **[@rhwp/editor](https://www.npmjs.com/package/@rhwp/editor)** — 에디터 UI 임베드
- **[VS Code 확장](https://marketplace.visualstudio.com/items?itemName=edwardkim.rhwp-vscode)**

## Third-Party Licenses

이 패키지는 다음 오픈소스 Rust 크레이트를 WASM으로 컴파일하여 포함합니다.

| 크레이트 | 라이선스 |
|---------|---------|
| wasm-bindgen / web-sys / js-sys | MIT OR Apache-2.0 |
| quick-xml | MIT |
| cfb | MIT |
| flate2 | MIT OR Apache-2.0 |
| encoding_rs | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| usvg / svg2pdf | Apache-2.0 OR MIT |
| pdf-writer | MIT OR Apache-2.0 |
| unicode-segmentation / unicode-width | MIT OR Apache-2.0 |
| image | MIT OR Apache-2.0 |

전체 목록: [THIRD_PARTY_LICENSES.md](https://github.com/edwardkim/rhwp/blob/main/THIRD_PARTY_LICENSES.md)

> 모든 의존성은 MIT 라이선스와 호환됩니다.

## Notice

본 제품은 한글과컴퓨터의 한글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.

## Trademark

"한글", "한컴", "HWP", "HWPX"는 주식회사 한글과컴퓨터의 등록 상표입니다.
본 패키지는 한글과컴퓨터와 제휴, 후원, 승인 관계가 없는 독립적인 오픈소스 프로젝트입니다.

## License

MIT

서드파티 고지는 `notices/THIRD_PARTY_LICENSES.md`와 `notices/` 아래 원문 파일에서 확인합니다.

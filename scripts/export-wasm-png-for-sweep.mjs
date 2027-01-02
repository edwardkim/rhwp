#!/usr/bin/env node
// Print Canvas를 PNG로 직접 내보낸다. 각 작업자는 Chrome 하나·탭 하나를 재사용한다.
import {wasmConsumptionCheck} from '../rhwp-studio/e2e/wasm-artifact-check.mjs';
import {startFontProbe, readFontProbe} from './visual-sweep-font-probe.mjs';
import {inkProbeSettings, readInkProbe} from './visual-sweep-ink-probe.mjs';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import http from 'node:http';
import {createRequire, stripTypeScriptTypes} from 'node:module';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {isDeepStrictEqual} from 'node:util';
import {findChrome} from './rasterize-svg-webfonts.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const option = name => {
  const index = process.argv.indexOf(name);
  if (index < 0 || !process.argv[index + 1]) throw Error(`필수 인자 누락: ${name}`);
  return resolve(process.argv[index + 1]);
};
const sha = bytes => createHash('sha256').update(bytes).digest('hex');

// 암호는 stdin으로만 받는다. 원본 바이트와 실제 WASM 암호 문서 경로를 유지한다.
export function openSweepDocument(module, bytes, password = null) {
  if (password === null) return new module.HwpDocument(bytes);
  if (typeof module.HwpDocument.openWithPassword !== 'function') {
    throw Error('암호 문서 열기 API가 없는 WASM입니다.');
  }
  return module.HwpDocument.openWithPassword(bytes, password);
}

// 부재 관측은 Native 공급자가 수행한다. 다른 입력/사용자 환경의 관측은 재사용하지 않는다.
export function validateObservedFontReceipt(receipt, inputBytes, environmentJson) {
  if (receipt.sourceSha256 !== sha(inputBytes)
      || !Object.hasOwn(receipt, 'declaredFontEnvironment')
      || !isDeepStrictEqual(receipt.declaredFontEnvironment,
        environmentJson === null ? null : JSON.parse(environmentJson))) {
    throw Error('대체 글꼴 관측의 원본 입력 또는 사용자 환경이 다릅니다.');
  }
  const records = receipt.observedFontFallbacks;
  if (!Array.isArray(records) || !records.length || records.length > 256) {
    throw Error('실제 공급자의 대체 글꼴 관측이 없습니다.');
  }
  return records;
}

// 실제 Canvas가 요청한 family에 공급 program을 등록한다. 별칭은 글리프를 바꾸지 않는다.
export async function registerCanvasFont(family, bytes, weight, style) {
  // FontFace에는 원본 이름을 전달한다. JSON 문자열의 따옴표나 CSS 식별자의
  // 이스케이프를 붙이면 Canvas가 조회한 이름과 공급 이름이 달라질 수 있다.
  const font = new FontFace(family, bytes, {weight: String(weight), style});
  await font.load();
  document.fonts.add(font);
  return font;
}

// Native Skia와 Studio가 사용하는 공개 기호 글꼴을 같은 이름으로 제공한다.
// 문서 내장·명시 공급을 우선하고 실제 Canvas 요청이 있을 때만 FontFace에 등록한다.
export function supplySweepSymbolFont(faces, fontByUrl) {
  const family = 'Noto Sans Symbols2';
  if (faces.some(face => face.families.some(name => name.toLowerCase() === family.toLowerCase()))) return;
  const path = join(root, 'assets/fonts/NotoSansSymbols2-Regular.ttf');
  const digest = sha(readFileSync(path));
  const face = {
    path, source: path, sourceKind: 'bundled', sourceSha256: digest, sha256: digest,
    faceIndex: 0, families: [family], primaryFamily: family, weight: 400, style: 'normal',
    repairs: [], url: '/font/symbols2',
  };
  fontByUrl.set(face.url, face);
  faces.push(face);
}

// 공급 목록만 공개하며 URL을 파일시스템 경로로 해석하지 않는다.
export function createSweepServer(files, fontByUrl) {
  return http.createServer((req, res) => {
    if (req.url === '/') { res.end('<!doctype html><meta charset="utf-8"><canvas id="page"></canvas>'); return; }
    const entry = files.get(req.url);
    if (entry) { res.setHeader('Content-Type', entry[0]); res.end(entry[1]); return; }
    const font = fontByUrl.get(req.url);
    if (!font) { res.writeHead(404); res.end(); return; }
    try {
      const bytes = readFileSync(font.path);
      if (sha(bytes) !== font.sha256) throw Error('공급 글꼴 바이트가 catalogue 작성 뒤 변경됐습니다.');
      res.setHeader('Content-Type', 'application/octet-stream'); res.end(bytes);
    } catch (error) {
      // 상세 정보는 로컬 로그에만 남기고 HTTP 응답에 경로나 예외를 보내지 않는다.
      console.error('Visual Sweep 글꼴 공급 실패:', error);
      res.writeHead(500, {'Content-Type': 'text/plain; charset=utf-8'});
      res.end('Font resource unavailable.');
    }
  });
}

// Snap Chromium의 /tmp는 host의 /tmp와 다르다. host가 지우는 임시 경로 대신
// 양쪽에서 같은 파일을 가리키는 검토 output 아래에 전용 프로필을 만든다.
export function createSweepBrowserProfile(output, index) {
  mkdirSync(output, {recursive: true});
  return mkdtempSync(join(resolve(output), `chrome-worker-${index}-`));
}

// Print PNG는 투명 Canvas를 종이의 흰 배경에 합성한다.
// ceil로 늘어난 마지막 픽셀의 투명 RGB를 검정 잉크로 해석하지 않게 한다.
export function encodeCanvasOnWhitePaper(canvasId) {
  const source = document.getElementById(canvasId);
  const paper = document.createElement('canvas');
  paper.width = source.width; paper.height = source.height;
  const sourceContext = source.getContext('2d');
  if (sourceContext.isContextLost?.()) throw Error('Canvas context가 유실되어 PNG를 내보낼 수 없습니다.');
  // 실제 RGBA를 동기 readback한 뒤 흰 종이에 합성한다.
  const pixels = sourceContext.getImageData(0, 0, source.width, source.height);
  for (let i = 0; i < pixels.data.length; i += 4) {
    const alpha = pixels.data[i + 3];
    if (alpha === 255) continue;
    for (let channel = 0; channel < 3; channel++) {
      pixels.data[i + channel] = Math.round((pixels.data[i + channel] * alpha + 255 * (255 - alpha)) / 255);
    }
    pixels.data[i + 3] = 255;
  }
  paper.getContext('2d', {alpha: false}).putImageData(pixels, 0, 0);
  return paper.toDataURL('image/png').split(',')[1];
}

// getImageData 반복 뒤 Chrome이 readback 경로를 바꾸면 같은 paint 명령도
// 단독/전쪽 캡처에서 다른 glyph raster가 된다. 첫 context부터 조건을 고정한다.
// 이미 만든 context에는 뒤의 options가 무시되므로 실제 속성도 확인한다.
export function preparePrintReadbackCanvas(canvas) {
  const context = canvas.getContext('2d', {willReadFrequently: true});
  const attributes = context?.getContextAttributes?.();
  if (attributes?.willReadFrequently !== true) {
    throw Error('Print 캡처 Canvas의 최초 2D context에 반복 readback 조건을 적용하지 못했습니다.');
  }
  return attributes;
}

// width/height를 다시 지정해도 Chrome의 이전 paint 이력까지 초기화되지는 않는다.
// 글꼴·그림 준비는 문서/worker가 소유하고, 실제 쪽 캡처의 backing store만 새로 만든다.
export async function createPrintCaptureCanvas(page) {
  await page.evaluate(() => {
    const previous = document.getElementById('page');
    if (!(previous instanceof HTMLCanvasElement)) throw Error('Print 캡처 Canvas가 없습니다.');
    const canvas = document.createElement('canvas');
    canvas.id = previous.id;
    previous.replaceWith(canvas);
  });
  return page.$eval('#page', preparePrintReadbackCanvas);
}

// Keep each browser's original page assignment: it also determines its font supply.
export async function runSweepWorkers(count, worker) {
  const results = await Promise.all(Array.from({length: count}, async (_, index) => {
    try {
      return await worker(index);
    } catch (error) {
      if (count === 1 || error?.name !== 'ProtocolError' ||
          !/^Runtime\.callFunctionOn timed out\b/.test(error.message)) throw error;
      console.warn(`Canvas worker ${index + 1}/${count} timed out; retrying after the other workers finish`);
      return null;
    }
  }));
  for (const [index, result] of results.entries()) {
    if (result === null) results[index] = await worker(index);
  }
  return results.filter(Boolean);
}

async function main() {
  const pkg = option('--pkg'), input = option('--input'), output = option('--out');
  const settings = JSON.parse(readFileSync(option('--options'), 'utf8'));
  if (settings.printPngRgb555 === true && settings.printPngFullColor === true) {
    throw Error('PNG 색상 정책은 하나만 지정합니다.');
  }
  // 옵션 JSON·명령 인자·증적에는 비밀번호를 저장하지 않는다. 공백은 암호의 일부다.
  const sourcePassword = process.argv.includes('--password-stdin')
    ? readFileSync(0, 'utf8').split(/\r?\n/u, 1)[0] : null;
  const catalogue = JSON.parse(readFileSync(option('--fonts'), 'utf8'));
  if (!['2022', '2024'].includes(settings.compat) || !(settings.scale > 0)
      || !Number.isInteger(settings.workers) || settings.workers < 1) throw Error('PNG 출력 조건이 올바르지 않습니다.');
  // 문서 초기 파싱·조판도 CDP evaluate에 포함된다. 복잡한 실물 HWPX는
  // 180초를 넘으므로 유한한 10분을 기본으로 두고 실행 조건에도 보존한다.
  const protocolTimeout = settings.protocolTimeoutMs ?? 600000;
  if (!Number.isSafeInteger(protocolTimeout) || protocolTimeout < 1 || protocolTimeout > 2147483647) {
    throw Error('브라우저 통신 제한 시간은 유효한 양의 밀리초여야 합니다.');
  }
  const ink = inkProbeSettings(process.env);
  const wanted = settings.pages;
  if (wanted !== null && (!Array.isArray(wanted) || !wanted.length || wanted.some(p => !Number.isInteger(p) || p < 1)
      || new Set(wanted).size !== wanted.length)) throw Error('선택 쪽이 올바르지 않습니다.');
  const environmentJson = settings.fontEnvironment ? readFileSync(settings.fontEnvironment, 'utf8') : null;
  const printJobJson = settings.printJobContext ? readFileSync(settings.printJobContext, 'utf8') : null;
  const sourceBytes = readFileSync(input);
  const require = createRequire(join(root, 'rhwp-studio/package.json'));
  const studioModule = name => stripTypeScriptTypes(
    readFileSync(join(root, 'rhwp-studio/src/core', name), 'utf8'), {mode: 'strip'},
  );
  const observedFontFallbacks = settings.observedFontReceipt
    ? validateObservedFontReceipt(JSON.parse(readFileSync(settings.observedFontReceipt, 'utf8')),
      sourceBytes, environmentJson) : [];
  const files = new Map([
    ['/font-supply.js', ['application/javascript', 'export ' + registerCanvasFont.toString()
      + '\nexport ' + openSweepDocument.toString()]],
    ['/rhwp.js', ['application/javascript', readFileSync(join(pkg, 'rhwp.js'))]],
    ['/rhwp_bg.wasm', ['application/wasm', readFileSync(join(pkg, 'rhwp_bg.wasm'))]],
    ['/source', ['application/octet-stream', sourceBytes]],
    ['/font-registration.mjs', ['application/javascript', readFileSync(join(root, 'scripts/visual-sweep-font-registration.mjs'))]],
    ['/visual-sweep-font-registration.mjs', ['application/javascript', readFileSync(join(root, 'scripts/visual-sweep-font-registration.mjs'))]],
    ['/sweep-font-environment.js', ['application/javascript', readFileSync(join(root, 'scripts/visual-sweep-font-environment.mjs'))]],
    ['/canvas-metric-session.js', ['application/javascript', studioModule('canvas-metric-session.ts')]],
    // #11253: canvas-metric-session.ts가 로깅 프레임워크(./log.ts)를 임포트한다.
    ['/log.ts', ['application/javascript', studioModule('log.ts')]],
    ['/supplemental-text-metrics.ts', ['application/javascript', studioModule('supplemental-text-metrics.ts')]],
    ['/rhwp-studio/src/core/canvas-intrinsic-font.mjs', ['application/javascript', readFileSync(join(root, 'rhwp-studio/src/core/canvas-intrinsic-font.mjs'))]],
  ]);
  const linkedImages = (settings.linkedImages || []).map((asset, index) => {
    if (typeof asset.name !== 'string' || !asset.name || /[\\/]/.test(asset.name)) {
      throw Error('연결 그림 이름은 basename이어야 합니다.');
    }
    const bytes = readFileSync(asset.path);
    if (sha(bytes) !== asset.sha256) throw Error(`연결 그림 해시 불일치: ${asset.name}`);
    const url = `/linked-image/${index}`;
    files.set(url, ['application/octet-stream', bytes]);
    return {name: asset.name, url, sha256: asset.sha256};
  });
  // 실제 공급 목록만 HTTP로 읽을 수 있다. 요청 URL을 파일시스템 경로로 변환하지 않는다.
  const fonts = catalogue.faces.map((face, index) => ({...face, url: `/font/${index}`}));
  const fontByUrl = new Map(fonts.map(face => [face.url, face]));
  const server = createSweepServer(files, fontByUrl);
  await new Promise((accept, reject) => {
    server.once('error', reject); server.listen(0, '127.0.0.1', accept);
  });
  let pageCount;
  let environmentSignature;
  let fontEnvironment;
  const browsers = new Set();
  const workerCount = wanted ? Math.min(settings.workers, wanted.length) : settings.workers;
  mkdirSync(join(output, 'rhwp_png'), {recursive: true});
  mkdirSync(join(output, 'render_tree'), {recursive: true});
  try {
    rmSync(join(output, 'wasm-export-complete.json'), {force: true});
    async function worker(index) {
      const pageRecords = [];
      const workers = [];
      const userDataDir = createSweepBrowserProfile(output, index);
      let browser;
      try {
        browser = await require('puppeteer-core').launch({
          executablePath: findChrome(process.env.VISUAL_SWEEP_CHROME), headless: true,
          protocolTimeout, userDataDir,
        });
        browsers.add(browser);
        const page = await browser.newPage();
        const manifestPath = process.env.RHWP_WASM_BUILD_MANIFEST;
        const checkConsumption = manifestPath && wasmConsumptionCheck(page, manifestPath);
        await page.goto(`http://127.0.0.1:${server.address().port}`);
        const canvasContext = await page.$eval('#page', preparePrintReadbackCanvas);
        const info = await page.evaluate(async ({verifyWasm, compat, printPngRgb555, printBmpFullColor, printJpegFullColor, printPngFullColor, environmentJson, printJobJson, fonts, observedFontFallbacks, linkedImages, sourcePassword}) => {
          const module = await import('/rhwp.js');
          let wasmReceipt;
          if (verifyWasm) {
            const response = await fetch('/rhwp_bg.wasm');
            // Hash a clone of the exact response passed to streaming initialization.
            const bytes = response.clone().arrayBuffer();
            await module.default({module_or_path: response});
            const hash = new Uint8Array(await crypto.subtle.digest('SHA-256', await bytes));
            wasmReceipt = {url: response.url, status: response.status,
              sha256: Array.from(hash, b => b.toString(16).padStart(2, '0')).join('')};
          } else {
            await module.default({module_or_path: '/rhwp_bg.wasm'});
          }
          const {openSweepDocument} = await import('/font-supply.js');
          const doc = openSweepDocument(module, new Uint8Array(await (await fetch('/source')).arrayBuffer()), sourcePassword);
          if (typeof doc.renderPageToCanvasFilteredWithProfile !== 'function') throw Error('Print Canvas API가 없는 이전 WASM입니다.');
          doc.setHangul2024Compat(compat === '2024');
          if (printJobJson !== null) doc.setPrintJobContext(printJobJson);
          if (printPngRgb555) doc.setPrintPngRgb555(true);
          if (printPngFullColor) {
            if (typeof doc.setPrintPngFullColor !== 'function') throw Error('PNG 원본 색의 Print 장치 API가 없는 WASM입니다.');
            doc.setPrintPngFullColor(true);
          }
          if (printBmpFullColor) {
            if (typeof doc.setPrintBmpFullColor !== 'function') throw Error('BMP 원본 색의 Print 장치 API가 없는 WASM입니다.');
            doc.setPrintBmpFullColor(true);
          }
          if (printJpegFullColor) {
            if (typeof doc.setPrintJpegFullColor !== 'function') throw Error('JPEG 원본 색의 Print 장치 API가 없는 WASM입니다.');
            doc.setPrintJpegFullColor(true);
          }
          if (linkedImages.length) {
            if (typeof doc.getExternalImageBasenames !== 'function' || typeof doc.injectExternalImage !== 'function') {
              throw Error('연결 그림 주입 API가 없는 WASM입니다.');
            }
            const wanted = JSON.parse(doc.getExternalImageBasenames());
            for (const asset of linkedImages) {
              if (!wanted.includes(asset.name)) throw Error(`원본에서 요청하지 않은 연결 그림: ${asset.name}`);
              const response = await fetch(asset.url);
              if (!response.ok) throw Error(`연결 그림을 읽지 못했습니다: ${asset.name}`);
              const injected = doc.injectExternalImage(asset.name, new Uint8Array(await response.arrayBuffer()), '');
              if (!(injected > 0)) throw Error(`연결 그림을 주입하지 못했습니다: ${asset.name}`);
            }
          }
          const {applySweepFontEnvironment, loadSweepFontPrograms} = await import('/sweep-font-environment.js');
          // 실제 프로그램을 준비하고 공통 선택을 적용한 다음에 첫 pageCount를 계산한다.
          const fontEnvironment = await applySweepFontEnvironment(doc, environmentJson,
            plan => loadSweepFontPrograms(plan, fonts, globalThis, doc));
          globalThis.sweepDocument = doc;
          globalThis.sweepRequestedFonts = new Set();
          globalThis.sweepImages = new Set();
          globalThis.sweepImageErrors = [];
          // 실제 Canvas가 요청한 family 사다리를 수집한다. SVG 글꼴 정책용 내보내기는 하지 않는다.
          const fontDescriptor = Object.getOwnPropertyDescriptor(CanvasRenderingContext2D.prototype, 'font');
          Object.defineProperty(CanvasRenderingContext2D.prototype, 'font', {
            ...fontDescriptor, set(value) {
              globalThis.sweepRequestedFonts.add(value);
              return fontDescriptor.set.call(this, value);
            },
          });
          const imageDescriptor = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src');
          Object.defineProperty(HTMLImageElement.prototype, 'src', {
            ...imageDescriptor, set(value) {
              const image = this;
              const loading = new Promise(resolve => {
                image.addEventListener('load', () => resolve(), {once: true});
                image.addEventListener('error', () => { globalThis.sweepImageErrors.push('Canvas 그림 decode 실패'); resolve(); }, {once: true});
              });
              globalThis.sweepImages.add(loading);
              loading.finally(() => globalThis.sweepImages.delete(loading));
              return imageDescriptor.set.call(this, value);
            },
          });
          const {prepareNativePuaFonts, prepareObservedFontFallbacks, prepareSweepLayoutFonts} = await import('/font-registration.mjs');
          const loadBytes = async record => {
            const response = await fetch(record.url);
            if (!response.ok) throw Error('공급 글꼴을 읽을 수 없습니다.');
            return response.arrayBuffer();
          };
          const observedFonts = await prepareObservedFontFallbacks(doc, fonts, observedFontFallbacks, loadBytes);
          const nativePuaFonts = await prepareNativePuaFonts(doc, fonts, loadBytes);
          const hftOtfFonts = await prepareSweepLayoutFonts(doc, fonts, loadBytes);
          // Studio와 같은 Canvas 측정 세션을 페이지 수 조회 전에 적용한다.
          const {CanvasMetricSession} = await import('/canvas-metric-session.js');
          const metricSession = new CanvasMetricSession();
          await metricSession.prepare(doc, {document: 1, fonts: 1}, 'canvas2d', () => true,
            () => document.fonts.ready, () => document.createElement('canvas').getContext('2d'));
          if (metricSession.lastError) throw Error(`Canvas 글꼴 폭 준비 실패: ${metricSession.lastError}`);
          const screenCanvasMetricsActive = doc.canvasMetricsActive();
          // 화면의 보충 폭은 유지하되 인쇄 쪽수·위치에는 Native/SVG와 같은
          // portable 메트릭을 쓴다. 작업자 문서는 인쇄 전용이므로 복원할 화면이 없다.
          doc.selectCanvasMetrics(false);
          const canvasMetricsActive = doc.canvasMetricsActive();
          return {wasmReceipt, pageCount: doc.pageCount(), version: module.version(), nativePuaFonts, hftOtfFonts, observedFonts, fontEnvironment, screenCanvasMetricsActive, canvasMetricsActive};
        }, {verifyWasm: Boolean(checkConsumption), compat: settings.compat, printPngRgb555: settings.printPngRgb555 === true,
            printBmpFullColor: settings.printBmpFullColor === true,
            printJpegFullColor: settings.printJpegFullColor === true,
            printPngFullColor: settings.printPngFullColor === true,
            environmentJson, printJobJson, fonts, observedFontFallbacks, linkedImages, sourcePassword});
        const signature = JSON.stringify(info.fontEnvironment);
        if (environmentSignature !== undefined && environmentSignature !== signature) throw Error('WASM 작업자의 실제 글꼴 환경이 다릅니다.');
        environmentSignature = signature;
        fontEnvironment = info.fontEnvironment;
        if (!Number.isInteger(info.pageCount) || info.pageCount < 1) throw Error('WASM 전체 쪽수가 올바르지 않습니다.');
        if (pageCount !== undefined && pageCount !== info.pageCount) throw Error('WASM 작업자 간 전체 쪽수가 다릅니다.');
        pageCount = info.pageCount;
        const requested = wanted || Array.from({length: pageCount}, (_, i) => i + 1);
        if (requested.some(p => p > pageCount)) throw Error('요청 쪽이 WASM 전체 쪽수를 벗어납니다.');
        if (checkConsumption) checkConsumption([info.wasmReceipt]);
        const pages = requested.filter((_, i) => i % workerCount === index);
        if (!pages.length) return;
        // Canvas2D는 레이어의 내장 font blob을 자동 FontFace로 등록하지 않는다.
        // 같은 WASM 문서의 metadata/key API로 선택 face를 공급하며 SVG는 만들지 않는다.
        const embedded = await page.evaluate(({pages}) => {
          const doc = globalThis.sweepDocument, faces = new Map();
          for (const page of pages) {
            const tree = JSON.parse(doc.canvasMetricsActive()
              ? doc.getCanvasPageLayerTree(page - 1, 'print', true)
              : doc.getPageLayerTreeWithProfile(page - 1, 'print', true, true));
            for (const face of tree.fontResources?.faces || []) {
              const blob = tree.fontResources.blobs.find(blob => blob.id === face.blobKey);
              if (!blob || blob.source !== 'embedded') continue;
              if (!blob.dataRef?.id) throw Error('내장 글꼴의 바이트 key가 없습니다.');
              const key = `${blob.dataRef.id}|${face.faceIndex}`;
              if (faces.has(key)) continue;
              const bytes = doc.getSourceFontBytes(blob.dataRef.id);
              let data = '';
              for (let offset = 0; offset < bytes.length; offset += 16384) {
                data += String.fromCharCode(...bytes.subarray(offset, offset + 16384));
              }
              faces.set(key, {bytes: btoa(data), faceIndex: face.faceIndex,
                             families: face.familyNames.map(name => name.value)});
            }
          }
          return [...faces.values()];
        }, {pages});
        const workerFonts = [...fonts];
        if (embedded.length) {
          const folder = join(output, `embedded-fonts-${index}`);
          mkdirSync(join(folder, 'source-fonts'), {recursive: true});
          const requests = embedded.map(face => {
            const bytes = Buffer.from(face.bytes, 'base64'), digest = sha(bytes);
            const path = join(folder, 'source-fonts', `${digest}.${bytes.subarray(0,4).toString() === 'ttcf' ? 'ttc' : 'ttf'}`);
            writeFileSync(path, bytes);
            return {path, faceIndex: face.faceIndex, families: face.families};
          });
          const requestPath = join(folder, 'requests.json');
          writeFileSync(requestPath, JSON.stringify(requests));
          execFileSync(settings.pythonExecutable, [join(root, 'scripts/visual_sweep_png.py'),
                       '--font-requests', requestPath, '--out', folder], {stdio: 'pipe'});
          const supplied = JSON.parse(readFileSync(join(folder, 'font-catalog.json'), 'utf8')).faces;
          for (const [faceIndex, face] of supplied.entries()) {
            face.url = `/embedded-font/${index}/${faceIndex}`;
            fontByUrl.set(face.url, face);
          }
          workerFonts.unshift(...supplied);
        }
        supplySweepSymbolFont(workerFonts, fontByUrl);
        // 같은 문서의 필요한 face를 한 번만 공급한다. 데이터는 SVG/base64로 복제하지 않는다.
        const fontInfo = await page.evaluate(async ({pages, fonts, scale}) => {
          const {createPageTextFonts, installCanvasFont, selectSweepPaintFontFaces, collectSweepPaintFontRequests, orderSweepFontPrograms, selectSweepPaintFontPrograms} = await import('/font-registration.mjs');
          const doc = globalThis.sweepDocument, canvas = document.getElementById('page');
          const descriptors = new Map();
          for (const number of pages) {
            globalThis.sweepRequestedFonts = new Set();
            doc.renderPageToCanvasFilteredWithProfile(number - 1, canvas, scale, 'all', 'print');
            descriptors.set(number, globalThis.sweepRequestedFonts);
          }
          globalThis.sweepRequestedFonts = new Set();
          const textFonts = typeof doc.clearTextFontFamily === 'function' ? createPageTextFonts(doc) : null;
          const pageFamilies = new Map(pages.map(number => [number, new Set()]));
          const bytesCache = new Map();
          const loadRequestedFont = async record => {
            if (!bytesCache.has(record.sha256)) {
              const response = await fetch(record.url);
              if (!response.ok) throw Error('요청한 글꼴의 실제 프로그램을 읽을 수 없습니다.');
              bytesCache.set(record.sha256, await response.arrayBuffer());
            }
            return bytesCache.get(record.sha256);
          };
          const perPagePaintFonts = typeof doc.getPagePaintFontRequests === 'function'
            && typeof doc.clearMetafileFonts === 'function';
          const pageFaces = new Map(), metafileFaces = new Set(), paintJobs = [];
          for (const range of perPagePaintFonts ? pages.map(number => [number]) : [pages]) {
            const paint = collectSweepPaintFontRequests(doc, range);
            // 이전 WASM의 SVG text 그룹에도 실제로 그릴 글자가 있어야 한다.
            const metafiles = paint.metafile.filter(request => typeof request.text === 'string' && request.text.length > 0);
            const faces = await selectSweepPaintFontFaces(doc, fonts, metafiles, paint.effects, loadRequestedFont);
            for (const number of range) pageFaces.set(number, faces);
            for (const key of faces) metafileFaces.add(key);
            for (const request of [...metafiles, ...paint.effects]) {
              for (const family of request.families) {
                for (const number of range) pageFamilies.get(number).add(family.toLowerCase());
              }
            }
          }
          const requested = new Set(), intrinsicRequested = new Set(), ttfRequested = new Set();
          const available = new Set(fonts.flatMap(record => record.families.map(name => name.toLowerCase())));
          for (const [number, values] of descriptors) for (const value of values) {
            const style = document.createElement('span').style; style.font = value;
            const chain = (style.fontFamily.match(/"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|[^,]+/g) || [])
              .map(family => family.trim().replace(/^['"]|['"]$/g, '').toLowerCase());
            // 첫 face에 없는 문자의 fallback도 같은 실제 family 사다리로 공급한다.
            for (const family of chain) {
              pageFamilies.get(number).add(family);
              if (family.startsWith('__rhwp_intrinsic__')) intrinsicRequested.add(family.slice('__rhwp_intrinsic__'.length));
              if (family.startsWith('__rhwp_ttf__')) {
                const original = family.slice('__rhwp_ttf__'.length);
                pageFamilies.get(number).add(original);
                ttfRequested.add(original);
              }
            }
          }
          for (const families of pageFamilies.values()) {
            for (const family of families) if (available.has(family)) requested.add(family);
          }
          const supplied = new Set(), loaded = [], familyFaces = new Map(), clearedSplitFamilies = new Set();
          for (const record of fonts) for (const family of record.families) {
            const key = `${family.toLowerCase()}|${record.weight}|${record.style}`;
            const group = familyFaces.get(key) ?? [];
            if (!group.some(candidate => candidate.sha256 === record.sha256)) group.push(record);
            familyFaces.set(key, group);
          }
          for (const record of fonts) for (const family of record.families) {
            const familyKey = family.toLowerCase();
            const key = `${familyKey}|${record.weight}|${record.style}`;
            const group = familyFaces.get(key) ?? [];
            if (requested.has(familyKey) && !clearedSplitFamilies.has(familyKey)
                && group.length > 1 && group.some(candidate => candidate.openTypeCff)) {
              doc.clearTextFontFamily?.(family);
              clearedSplitFamilies.add(familyKey);
            }
          }
          const jobs = [], seenFamilies = new Set();
          for (const record of fonts) for (const family of record.families) {
            const key = `${family.toLowerCase()}|${record.weight}|${record.style}`;
            if (!requested.has(family.toLowerCase()) || seenFamilies.has(key)) continue;
            seenFamilies.add(key);
            const group = familyFaces.get(key) ?? [];
            const ordered = orderSweepFontPrograms(group);
            // CSS는 나중에 등록한 face를 먼저 검색하므로 후보 순서의 역순으로 적재한다.
            for (const candidate of [...ordered].reverse()) jobs.push({family, key, record: candidate, ordered});
          }
          const preparedPrograms = new Map();
          for (const {family, key, record, ordered} of jobs) {
            if (supplied.has(`${key}|${record.sha256}`)) continue;
            let bytes = bytesCache.get(record.sha256);
            if (!bytes) {
              const response = await fetch(record.url);
              if (!response.ok) throw Error(`공급 글꼴을 읽을 수 없습니다: ${record.url}`);
              bytes = await response.arrayBuffer(); bytesCache.set(record.sha256, bytes);
            }
            const paintSelected = metafileFaces.has(key) && selectSweepPaintFontPrograms(ordered).includes(record);
            let textProgramSha256 = null;
            let font;
            try {
              font = await installCanvasFont(family, bytes, {weight: String(record.weight), style: record.style}, doc,
                !perPagePaintFonts && paintSelected,
                intrinsicRequested.has(family.toLowerCase()), async program => {
                  preparedPrograms.set(`${key}|${record.sha256}`, new Uint8Array(program));
                  const digest = await crypto.subtle.digest('SHA-256', program);
                  textProgramSha256 = [...new Uint8Array(digest)]
                    .map(byte => byte.toString(16).padStart(2, '0')).join('');
                }, ordered[0] === record, ordered.length < 2, undefined, textFonts);
              if (font.family !== family) throw Error(`Canvas 글꼴의 등록 이름이 다릅니다: ${family} → ${font.family}`);
            }
            catch (error) { throw Error(`선택한 Canvas 글꼴을 적재할 수 없습니다: ${family}, ${record.source}, ${error}`); }
            supplied.add(`${family.toLowerCase()}|${record.weight}|${record.style}|${record.sha256}`);
            if (perPagePaintFonts && paintSelected) paintJobs.push({family, key, bytes});
            loaded.push({family, registeredFamily: font.family, sourceSha256: record.sourceSha256, sha256: record.sha256, textProgramSha256, faceIndex: record.faceIndex, weight: record.weight, style: record.style, repairs: record.repairs, sourceKind: record.sourceKind || 'external'});
          }
          // FontFace에 적재한 바이트와 순서를 인쇄용 분할 CFF 윤곽에도 적용한다.
          const outlinedFamilies = new Set();
          for (const {family, key, ordered} of jobs) {
            if (outlinedFamilies.has(key)) continue;
            outlinedFamilies.add(key);
            if (ordered.length < 2 || ordered[0].weight !== 400 || ordered[0].style !== 'normal'
                || !ordered.every(record => record.openTypeCff)) continue;
            const programs = ordered.map(record => preparedPrograms.get(`${key}|${record.sha256}`));
            if (programs.every(Boolean)) {
              const register = () => {
                doc.registerHftOutlineFontCandidates?.(family, programs);
                doc.registerPrintFontPrimary?.(family, programs[0], 0, true);
              };
              if (textFonts) textFonts.add(family, register);
              else register();
            }
          }
          const ttfRegistered = new Set();
          for (const record of fonts) for (const family of record.families) {
            const key = `${family.toLowerCase()}|${record.weight}|${record.style}`;
            if (!ttfRequested.has(family.toLowerCase()) || ttfRegistered.has(key) || record.openTypeCff) continue;
            ttfRegistered.add(key);
            let bytes = bytesCache.get(record.sha256);
            if (!bytes) {
              const response = await fetch(record.url);
              if (!response.ok) throw Error(`원본 TTF를 읽을 수 없습니다: ${record.url}`);
              bytes = await response.arrayBuffer(); bytesCache.set(record.sha256, bytes);
            }
            const alias = `__rhwp_ttf__${family}`;
            const font = await installCanvasFont(alias, bytes,
              {weight: String(record.weight), style: record.style}, doc,
              false, false, null, false, false, true, textFonts);
            loaded.push({family, registeredFamily: font.family, sourceSha256: record.sourceSha256,
              sha256: record.sha256, faceIndex: record.faceIndex, weight: record.weight,
              style: record.style, repairs: record.repairs, sourceKind: record.sourceKind || 'external'});
          }
          await document.fonts.ready;
          // 캐시에 적재되기만 하고 아직 paint되지 않은 그림은 준비 뒤 다시 재생한다.
          await Promise.all([...globalThis.sweepImages]);
          if (globalThis.sweepImageErrors.length) throw Error(globalThis.sweepImageErrors.join('; '));
          if (textFonts) globalThis.sweepTextPlan = textFonts.plan(pageFamilies);
          if (perPagePaintFonts) globalThis.sweepPagePaintFonts = {pageFaces, paintJobs, active: ''};
          return {requested: [...requested], loaded, captureOrder: globalThis.sweepTextPlan?.pages ?? pages};
        }, {pages, fonts: workerFonts, scale: settings.scale});
        const glyph = process.env.RHWP_REVIEW_FONT_GLYPH;
        if (glyph) {
          if (wanted?.length !== 1) throw Error('Choose exactly one page for the font probe');
          await startFontProbe(page, glyph);
        }
        for (const number of fontInfo.captureOrder) {
          const captureCanvasContext = await createPrintCaptureCanvas(page);
          const result = await page.evaluate(async ({number, scale}) => {
            const doc = globalThis.sweepDocument, canvas = document.getElementById('page');
            globalThis.sweepTextPlan?.select(number);
            const paintFonts = globalThis.sweepPagePaintFonts;
            if (paintFonts) {
              const faces = paintFonts.pageFaces.get(number);
              const active = [...faces].sort().join('\n');
              if (active !== paintFonts.active) {
                doc.clearMetafileFonts();
                for (const {family, key, bytes} of paintFonts.paintJobs) {
                  if (faces.has(key)) doc.registerMetafileFont(family, new Uint8Array(bytes), 0);
                }
                paintFonts.active = active;
              }
            }
            for (let attempt = 0; attempt < 3; attempt++) {
              doc.renderPageToCanvasFilteredWithProfile(number - 1, canvas, scale, 'all', 'print');
              if (!globalThis.sweepImages.size) break;
              await Promise.all([...globalThis.sweepImages]);
              if (globalThis.sweepImageErrors.length) throw Error(globalThis.sweepImageErrors.join('; '));
              if (attempt === 2) throw Error('Canvas 그림 캐시가 안정되지 않아 PNG 캡처를 중단합니다.');
            }
            await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
            return {width: canvas.width, height: canvas.height,
                    tree: doc.getPageRenderTree(number - 1)};
          }, {number, scale: settings.scale});
          result.png = await page.evaluate(encodeCanvasOnWhitePaper, 'page');
          const tree = JSON.parse(result.tree);
          if (!tree.type || !tree.bbox || !(result.width > 0 && result.height > 0)) throw Error(`p${number} Canvas 산출물 손상`);
          const bytes = Buffer.from(result.png, 'base64');
          if (!bytes.subarray(0, 8).equals(Buffer.from([137,80,78,71,13,10,26,10]))) throw Error(`p${number} PNG signature 손상`);
          const suffix = String(number).padStart(3, '0');
          const pngSha256 = sha(bytes);
          // Replay into separate canvases after the measured PNG and tree have been captured.
          if (ink?.pages[number]) {
            const trace = await readInkProbe(page, {number, scale: settings.scale, targets: ink.pages[number]},
              ink.programs, workerFonts, fontInfo.loaded);
            writeFileSync(join(output, `ink-${suffix}.json`), JSON.stringify({...trace, pngSha256}, null, 2));
          }
          writeFileSync(join(output, 'rhwp_png', `rhwp_${suffix}.png`), bytes);
          writeFileSync(join(output, 'render_tree', `render_tree_${suffix}.json`), result.tree);
          pageRecords.push({page: number, pngSha256, width: result.width, height: result.height,
                            canvasContext: captureCanvasContext});
          console.log(`Canvas PNG p${suffix}: worker ${index + 1}`);
        }
        workers.push({index, pages, fonts: fontInfo,
          ...(glyph ? {fontProbe: await readFontProbe(page, glyph)} : {}), nativePuaFonts: info.nativePuaFonts, hftOtfFonts: info.hftOtfFonts,
          observedFonts: info.observedFonts, fontEnvironment: info.fontEnvironment,
          screenCanvasMetricsActive: info.screenCanvasMetricsActive, canvasMetricsActive: info.canvasMetricsActive,
          canvasContext, browser: await browser.version()});
        await page.evaluate(() => {
          globalThis.sweepDocument.free();
          delete globalThis.sweepDocument;
          delete globalThis.sweepPagePaintFonts;
          delete globalThis.sweepTextPlan;
        });
        return {workers, pageRecords};
      } finally {
        if (browser) {
          // 종료에 실패하면 활성 프로필을 지우지 않고 바깥 finally가 다시 닫게 둔다.
          await browser.close(); browsers.delete(browser);
        }
        try {
          rmSync(userDataDir, {recursive: true, force: true, maxRetries: 5, retryDelay: 100});
        } catch (error) {
          if (process.platform !== 'win32' || error.code !== 'EPERM') throw error;
          // Windows can keep the scratch profile locked after Chrome has closed.
          console.warn(`Chrome profile cleanup deferred: ${userDataDir}`);
        }
      }
    }
    const completed = await runSweepWorkers(workerCount, worker);
    const workers = completed.flatMap(result => result.workers);
    const pageRecords = completed.flatMap(result => result.pageRecords);
    const expected = wanted || Array.from({length: pageCount}, (_, i) => i + 1);
    if (pageRecords.length !== expected.length || new Set(pageRecords.map(p => p.page)).size !== expected.length) throw Error('WASM PNG 쪽 누락·중복');
    writeFileSync(join(output, 'wasm-export-complete.json'), JSON.stringify({
      pageCount, layoutGeneration: settings.compat, comparisonProfile: 'print', rasterBackend: 'wasm-canvas2d', protocolTimeoutMs: protocolTimeout,
      printPngRgb555: settings.printPngRgb555 === true,
      printBmpFullColor: settings.printBmpFullColor === true,
      printJpegFullColor: settings.printJpegFullColor === true,
      printPngFullColor: settings.printPngFullColor === true,
      pngBackground: 'opaque-white-print-paper',
      captureCanvasPolicy: 'fresh-per-page-after-font-and-image-preparation',
      fontEnvironment,
      pages: pageRecords.sort((a,b) => a.page-b.page), workers,
    }, null, 2));
  } finally {
    await Promise.allSettled([...browsers].map(browser => browser.close()));
    await new Promise(resolve => server.close(resolve));
  }
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  // main이 모든 쪽의 hash 기록과 browser/server 종료를 마친 뒤에만 성공한다.
  // 종료된 Chrome의 pipe handle이 Node를 붙잡아 완료된 캡처가 대기하지 않게 한다.
  main().then(() => process.exit(0), error => {
    console.error(error.stack || error);
    process.exit(1);
  });
}

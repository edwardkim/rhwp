/**
 * #11307 R1 — PDF 가져오기 분리 모듈(pkg-pdf) 실기 검증.
 *
 * 본편 번들(pkg)은 파서 표면 없이 배포되고, Worker 가 pkg-pdf 를 lazy 로드해
 * PDF→HWPX 변환 후 본편 PdfEditorReopen 으로 편집 문서를 연다.
 *
 * 전제: vite dev 서버(7700), CHROME_CDP, 저장소 pkg/·pkg-pdf/ 최신 빌드.
 */
import { readFileSync } from 'node:fs';
import { launchBrowser, loadApp, closeBrowser, createPage, closePage } from './helpers.mjs';

// fs.allow 밖 경로라 fetch 대신 테스트 러너가 바이트를 직접 주입한다.
const PDF_PATH = process.env.RHWP_E2E_PDF
  ?? new URL('../../pdf/lseg-06-multisize-2022.pdf', import.meta.url).pathname;
const PDF_BASE64 = readFileSync(PDF_PATH).toString('base64');

const browser = await launchBrowser();
const page = await createPage(browser);
// 다른 작업트리나 Vite의 캐시 키를 가정하지 않고 이 탭에서 실제로 읽은 모듈을 검사한다.
const modules = new Map();
page.on('response', response => {
  const url = new URL(response.url());
  for (const source of ['/pkg/rhwp.js', '/rhwp-shared/pdf/import-session.js']) {
    if (url.pathname.endsWith(source) && response.ok()) modules.set(source, url.href);
  }
});
const fallbackWarnings = [];
page.on('console', m => {
  if (m.text().includes('[pdf-worker] split module unavailable')) fallbackWarnings.push(m.text());
});
let failed = 0;
const check = (name, ok, detail = '') => {
  console.log(`${ok ? '✔' : '✖'} ${name}${detail ? ` — ${detail}` : ''}`);
  if (!ok) failed += 1;
};

try {
  await loadApp(page);

  // 1) 본편 번들에 파서 표면이 없고, capability 는 분리 구성으로 성립한다.
  const surface = await page.evaluate(() => {
    const wasm = window.__wasm;
    return {
      hasCapability: wasm.hasPdfImportCapability(),
      policyAvailable: (() => {
        try { return wasm.getPdfImportPolicy({})?.backend?.inputBytes > 0; } catch { return false; }
      })(),
    };
  });
  check('본편 정책 조회 가용', surface.policyAvailable === true, JSON.stringify(surface));
  check('capability(분리 구성) 성립', surface.hasCapability === true, JSON.stringify(surface));

  // 2) PDF 열기 전에는 분리 모듈이 네트워크에 없다.
  const before = await page.evaluate(() =>
    performance.getEntriesByType('resource').filter(e => e.name.includes('rhwp_pdf_wasm')).length);
  check('열기 전 pkg-pdf 미로드(lazy)', before === 0, `entries=${before}`);

  // 3) 실제 PDF 를 제품 경로(pdf-open → Worker → pkg-pdf → PdfEditorReopen)로 연다.
  const result = await page.evaluate(async (pdfBase64) => {
    const { preparePdfForEditor } = await import('/src/core/pdf-open.ts');
    const bytes = Uint8Array.from(atob(pdfBase64), c => c.charCodeAt(0));
    const wasm = window.__wasm;
    const policy = wasm.getPdfImportPolicy({});
    const prepared = await preparePdfForEditor(
      { byteLength: bytes.byteLength, read: async () => bytes },
      {},
      policy,
      { signal: new AbortController().signal, timeoutMs: 180000 },
    );
    const info = await wasm.loadImportedPdf(prepared, 'e2e-split.pdf');
    return {
      preparedPages: prepared.pageCount,
      loadedPages: info?.pageCount ?? null,
      editableBytes: prepared.editable.byteLength,
    };
  }, PDF_BASE64);
  check('PDF 변환·편집 문서 열기', result.loadedPages != null && result.loadedPages > 0,
    JSON.stringify(result));
  check('쪽수 일치(재열기 검사 통과)', result.preparedPages === result.loadedPages,
    `prepared=${result.preparedPages} loaded=${result.loadedPages}`);

  // 4) 변환이 분리 모듈을 거쳤다 — 본편 번들에는 파서 표면이 없으므로(1·아래 확인)
  //    폴백이었다면 ③이 PDF_IMPORT_DISABLED 로 실패했고, 폴백 시도는 경고를 남긴다.
  //    (Worker 내부 fetch 는 페이지 performance 타임라인에 잡히지 않는다.)
  const noDirect = await page.evaluate(async url => {
    const mod = await import(url);
    return { hasRequest: 'PdfImportRequest' in mod, supports: mod.HwpDocument.supportsPdfImport() };
  }, modules.get('/pkg/rhwp.js'));
  check('본편 번들 파서 표면 부재', noDirect.hasRequest === false && noDirect.supports === false,
    JSON.stringify(noDirect));
  check('폴백 경고 없음(분리 모듈 경유)', fallbackWarnings.length === 0,
    JSON.stringify(fallbackWarnings.slice(0, 1)));

  // 5) 분리 모듈의 미리보기 미지원은 비치명 오류다 — 세션이 죽지 않고
  //    같은 세션의 후속 요청(export)이 계속 성립해야 한다(#11348 리뷰 보정).
  const renderContract = await page.evaluate(async (pdfBase64, url) => {
    const { PdfImportSession } = await import(url);
    const session = new PdfImportSession();
    try {
      const bytes = Uint8Array.from(atob(pdfBase64), c => c.charCodeAt(0));
      await session.importPdf(bytes, {}, { signal: new AbortController().signal, timeoutMs: 180000 });
      let renderError = null;
      try { await session.renderPageSvg(0); } catch (e) {
        renderError = { code: e?.code ?? null, message: String(e).slice(0, 80) };
      }
      const exported = await session.exportDocument('hwpx', { timeoutMs: 60000 });
      return { renderError, exportAlive: exported?.byteLength > 0 };
    } finally { session.dispose(); }
  }, PDF_BASE64, modules.get('/rhwp-shared/pdf/import-session.js'));
  check('미리보기 미지원은 비치명(PDF_RENDER_UNSUPPORTED)',
    renderContract.renderError?.code === 'PDF_RENDER_UNSUPPORTED',
    JSON.stringify(renderContract.renderError));
  check('render 실패 후 세션 생존(export 성공)', renderContract.exportAlive === true,
    String(renderContract.exportAlive));

  // 6) 편집 가능 상태 — 본문 텍스트 조회.
  const text = await page.evaluate(() => {
    const wasm = window.__wasm;
    try { return String(wasm.getParagraphText?.(0, 0) ?? '').slice(0, 40); } catch { return null; }
  });
  check('열린 문서 본문 접근', text !== null, JSON.stringify(text));
} finally {
  await closePage(page);
  await closeBrowser(browser);
}

console.log(`=== 결과: ${failed === 0 ? 'PASS' : `FAIL(${failed})`} ===`);
process.exit(failed === 0 ? 0 : 1);

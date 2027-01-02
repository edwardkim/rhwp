import assert from 'node:assert/strict';
import { once } from 'node:events';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const requireChrome = createRequire(path.join(ROOT, 'rhwp-chrome/package.json'));
const FONT_FILES = readdirSync(path.join(ROOT, 'assets/fonts'))
  .filter((file) => file.endsWith('.woff2'))
  .sort();

for (const browser of ['chrome', 'firefox']) {
  const sourceDir = path.join(ROOT, `rhwp-${browser}`);
  const distDir = path.join(sourceDir, 'dist');

  test(`${browser} packages one rhwp engine shared by the viewer and workers`, () => {
    const files = readdirSync(distDir, { recursive: true }).map(file => file.split(path.sep).join('/'));
    const wasm = files.filter(file => file.endsWith('.wasm'));
    const canvasKit = wasm.filter(file => /^assets\/canvaskit-[^/]+\.wasm$/.test(file));
    assert.equal(canvasKit.length, 1, 'keep the separate CanvasKit renderer');
    assert.deepEqual(wasm.filter(file => !canvasKit.includes(file)), ['wasm/rhwp_bg.wasm']);
    assert.ok(readFileSync(path.join(distDir, 'wasm/rhwp_bg.wasm'))
      .equals(readFileSync(path.join(ROOT, 'pkg/rhwp_bg.wasm'))), 'package the supplied engine unchanged');

    const scripts = files.filter(file => file.startsWith('assets/') && file.endsWith('.js'));
    const consumers = scripts.filter(file => {
      const js = readFileSync(path.join(distDir, file), 'utf8');
      assert.ok(!/pkg-pdf\/|rhwp_pdf_wasm/.test(js), `unexpected split PDF reference in ${file}`);
      return js.includes('/wasm/rhwp_bg.wasm');
    });
    assert.ok(consumers.some(file => file.startsWith('assets/import-worker-')), 'PDF worker');
    assert.ok(consumers.some(file => file.startsWith('assets/viewport-document.worker-')), 'viewport worker');
    assert.ok(consumers.some(file => file.startsWith('assets/main-')), 'viewer');
  });

  test(`${browser} packaged bindings can prepare PDF imports without pkg-pdf`, async () => {
    const bindings = await loadBindings(distDir);
    assert.equal(bindings.HwpDocument.supportsPdfImport(), true);
    const request = bindings.PdfImportRequest.prepare({});
    try {
      assert.ok(JSON.parse(request.getTransferLimits()).outputBytes > 0);
    } finally {
      request.free();
    }
  });

  test(`${browser} bundled PDF worker imports a page and exports a readable HWPX`, async (t) => {
    const workers = readdirSync(path.join(distDir, 'assets')).filter(file => /^import-worker-.*\.js$/.test(file));
    assert.equal(workers.length, 1);
    const workerUrl = `/assets/${workers[0]}`;
    // Keep the bundle's directory structure. A relative WASM URL would resolve under /assets/.
    const resources = new Map([
      ['/', ['text/html', '<!doctype html><title>PDF worker</title>']],
      ['/session.js', ['text/javascript', readFileSync(path.join(ROOT, 'rhwp-shared/pdf/import-session.js'))]],
      [workerUrl, ['text/javascript', readFileSync(path.join(distDir, workerUrl))]],
      ['/wasm/rhwp_bg.wasm', ['application/wasm', readFileSync(path.join(distDir, 'wasm/rhwp_bg.wasm'))]],
    ]);
    const requests = [];
    const server = createServer((req, res) => {
      if (req.url !== '/favicon.ico') requests.push(req.url);
      const resource = resources.get(req.url);
      if (!resource) return res.writeHead(404).end();
      res.writeHead(200, {
        'Content-Type': resource[0],
        'Content-Security-Policy': "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'",
      });
      res.end(resource[1]);
    }).listen(0, '127.0.0.1');
    t.after(() => server.close());
    await once(server, 'listening');

    const chrome = await requireChrome('puppeteer').default.launch({
      headless: true,
      pipe: true,
      executablePath: process.env.CHROME_PATH || process.env.PUPPETEER_EXECUTABLE_PATH,
    });
    t.after(() => chrome.close());
    const page = await chrome.newPage();
    await page.goto(`http://127.0.0.1:${server.address().port}/`);
    const pdf = readFileSync(path.join(ROOT, 'pdf/lseg-06-multisize-2022.pdf'));
    const result = await page.evaluate(async (url, bytes) => {
      const { PdfImportSession } = await import('/session.js');
      const session = new PdfImportSession({ workerFactory: () => new Worker(url, { type: 'module' }) });
      try {
        const { pageCount } = await session.importPdf(Uint8Array.from(bytes));
        const hwpx = await session.exportDocument('hwpx');
        return { pageCount, hwpx: Array.from(hwpx) };
      } finally {
        session.dispose();
      }
    }, workerUrl, Array.from(pdf));
    assert.deepEqual(requests, [...resources.keys()]);
    assert.equal(result.pageCount, 1);
    assert.deepEqual(result.hwpx.slice(0, 4), [0x50, 0x4b, 0x03, 0x04]);
    const { HwpDocument } = await loadBindings(distDir);
    const reopened = new HwpDocument(Uint8Array.from(result.hwpx));
    try {
      assert.equal(reopened.pageCount(), 1);
    } finally {
      reopened.free();
    }
  });

  test(`${browser} extension dist contract`, () => {
    const sourceManifest = readJson(path.join(sourceDir, 'manifest.json'));
    const distManifest = readJson(path.join(distDir, 'manifest.json'));

    assert.deepEqual(distManifest, sourceManifest);
    assert.match(sourceManifest.content_security_policy.extension_pages, /'wasm-unsafe-eval'/);
    assert.deepEqual(
      sourceManifest.web_accessible_resources[0].resources,
      ['wasm/*', 'fonts/*', 'icons/*', 'dev-tools-inject.js'],
    );

    const viteConfig = readFileSync(path.join(sourceDir, 'vite.config.ts'), 'utf8');
    assert.match(viteConfig, /publicDir:\s*false/);

    const viewerHtml = readFileSync(path.join(distDir, 'viewer.html'), 'utf8');
    const inlineScripts = findInlineScriptTags(viewerHtml);
    assert.equal(inlineScripts.length, 0, 'viewer.html must not contain inline scripts');
    assertInlineScriptDetectorRejectsMalformedEndTags();

    assert.match(viewerHtml, /<script\s+src="(?:\.\/|\/)?locale-init\.js"><\/script>/);
    assert.equal(
      readFileSync(path.join(distDir, 'locale-init.js'), 'utf8'),
      readFileSync(path.join(ROOT, 'rhwp-studio/public/locale-init.js'), 'utf8'),
      'locale bootstrap must be copied unchanged into each extension',
    );

    assert.deepEqual(
      readdirSync(path.join(distDir, 'fonts')).filter((file) => file.endsWith('.woff2')).sort(),
      FONT_FILES,
    );
    for (const file of ['rhwp.js', 'rhwp.d.ts', 'rhwp_bg.wasm', 'rhwp_bg.wasm.d.ts']) {
      assert.ok(statSync(path.join(distDir, 'wasm', file)).size > 0, `${file} must be copied`);
    }

    if (browser === 'chrome') {
      const optionsHtml = readFileSync(path.join(distDir, 'options.html'), 'utf8');
      assert.equal(findInlineScriptTags(optionsHtml).length, 0, 'options.html must not contain inline scripts');
      assert.match(optionsHtml, /<script\s+type="module"\s+src="options\.js"><\/script>/);
      for (const file of ['settings-store.js', 'extension-lifecycle.js']) {
        assert.ok(statSync(path.join(distDir, 'sw', file)).size > 0, `${file} must be copied`);
      }
    }
  });
}

test('safari manifest keeps the stricter WAR surface', () => {
  const manifest = readJson(path.join(ROOT, 'rhwp-safari/src/manifest.json'));
  assert.deepEqual(
    manifest.web_accessible_resources[0].resources,
    ['wasm/*', 'fonts/*', 'icons/*'],
  );
  assert.doesNotMatch(JSON.stringify(manifest.web_accessible_resources), /dev-tools-inject\.js/);
});

async function loadBindings(distDir) {
  const bindings = await import(pathToFileURL(path.join(distDir, 'wasm/rhwp.js')));
  bindings.initSync({ module: readFileSync(path.join(distDir, 'wasm/rhwp_bg.wasm')) });
  return bindings;
}

function readJson(file) {
  return JSON.parse(readFileSync(file, 'utf8'));
}

function findInlineScriptTags(html) {
  return [...html.matchAll(/<script\b([^>]*)>/gi)]
    .filter((match) => !/(?:^|[\t\n\f\r ])src[\t\n\f\r ]*=/i.test(match[1]));
}

function assertInlineScriptDetectorRejectsMalformedEndTags() {
  for (const html of [
    '<script>alert(1)</script >',
    '<script>alert(1)</script foo="bar">',
    '<script data-src="/ignored.js">alert(1)</script>',
  ]) {
    assert.equal(findInlineScriptTags(html).length, 1, `inline script must be detected: ${html}`);
  }
  assert.equal(findInlineScriptTags('<script src="/app.js"></script>').length, 0);
}

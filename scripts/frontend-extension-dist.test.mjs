import assert from 'node:assert/strict';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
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
    const bindings = await import(pathToFileURL(path.join(distDir, 'wasm/rhwp.js')));
    bindings.initSync({ module: readFileSync(path.join(distDir, 'wasm/rhwp_bg.wasm')) });
    assert.equal(bindings.HwpDocument.supportsPdfImport(), true);
    const request = bindings.PdfImportRequest.prepare({});
    try {
      assert.ok(JSON.parse(request.getTransferLimits()).outputBytes > 0);
    } finally {
      request.free();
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

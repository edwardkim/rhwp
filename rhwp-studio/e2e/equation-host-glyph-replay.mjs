// 관계형·고정형. eq-01.hwp 수식의 화면·인쇄·복원 및 SVG의 연산자 보존을 검사한다.
// 2026-12-27 KST 한컴 2020 인쇄 대비 96 DPI, 색상 경계 보정 전 2px 실루엣 일치율.
// 전 1쪽 최저 Native PNG 100.00%, Native SVG 99.93%, fresh WASM SVG 99.93%.
// HYHWPEQ 1.13 공급 시 Studio 인쇄 미리보기와 PDF는 모두 99.86%다.
// tests/fixtures/fonts/last-resort 글꼴은 문자표 범위와 글꼴 요청 경로만 검증한다.
// 주석 갱신 2026-12-27T00:57:18+09:00. 직전 변경 2026-12-04T15:03:07+09:00 30d8d926a69f7ead0382af0989a25d3be41b5c9d.
// 근거 mydocs/report/assets/issue7688-equation-print/visual.tsv, mydocs/report/task_m100_7688_report.md
// Run against the Studio Vite server. Set RHWP_EQUATION_TEST_FONT to the local
// HYHWPEQ.TTF 1.13 to additionally exercise the supplied-font route.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { closeBrowser, createPage, launchBrowser, loadApp, loadHwpFile } from './helpers.mjs';

const fontPath = process.env.RHWP_EQUATION_TEST_FONT;
const font = fontPath ? readFileSync(fontPath) : null;
if (font) {
  assert.equal(createHash('sha256').update(font).digest('hex'),
    'a3a3cd992a89ac38e7707b58143ebdb1da9511d3c462f019cda7f92c30467807',
    'Expected HYHWPEQ.TTF 1.13 from the protected font supply manifest');
}

async function installEquationProvider(page, bytes) {
  await page.evaluate(async encoded => {
    window.equationFaceReads = 0;
    await window.rhwpStudio.fonts.setProvider({
      getSnapshot: async () => ({ revision: '1', faces: encoded ? [{
        id: 'equation', family: 'HyhwpEQ', fullName: 'HyhwpEQ', postscriptName: 'HyhwpEQ', style: 'Regular',
        weight: 400, slant: 'normal',
      }] : [] }),
      subscribe: () => () => {},
      readFace: async id => {
        if (id !== 'equation' || !encoded) throw Error('Unexpected host face request');
        window.equationFaceReads++;
        return { bytes: Uint8Array.from(atob(encoded), c => c.charCodeAt(0)).buffer };
      },
    });
  }, bytes?.toString('base64') ?? null);
}

// #7688. Public fixture tests the coverage/face routing only. The actual shapes
// are checked separately with the original local program and Hancom Print.
async function checkPortablePrint(browser, bytes) {
  const page = await createPage(browser);
  try {
    await loadApp(page, '?renderer=canvas2d');
    await installEquationProvider(page, bytes);
    await loadHwpFile(page, 'eq-01.hwp');
    const result = await page.evaluate(() => {
      const bridge = window.__wasm;
      const paint = profile => {
        const canvas = document.createElement('canvas');
        const ctx = canvas.getContext('2d');
        const privateGlyphs = [];
        let painted = '';
        const draw = ctx.fillText.bind(ctx);
        ctx.fillText = (text, ...args) => {
          painted += text;
          if (/[\ue000-\uf8ff]/u.test(text)) privateGlyphs.push({ text, font: ctx.font });
          draw(text, ...args);
        };
        bridge.renderPageToCanvasFiltered(0, canvas, 1, 'all', profile);
        return { privateGlyphs, painted };
      };
      const screen = paint('screen');
      const print = paint('print');
      const svg = ['screen', 'print'].map(profile => {
        const source = bridge.renderPageSvgWithProfile(0, profile);
        const doc = new DOMParser().parseFromString(source, 'image/svg+xml');
        if (doc.querySelector('parsererror')) throw Error('Invalid SVG');
        return {
          text: [...doc.querySelectorAll('text')].map(e => e.textContent).join(''),
          hostAlias: source.includes('__rhwp_host_face_'),
        };
      });
      return { screen, print, svg, restored: paint('screen') };
    });
    const { privateGlyphs, painted } = result.screen;
    const operators = ['=', '80%', '70%', '+', '-'];
    if (bytes) {
      assert.ok(privateGlyphs.some(call => call.text === '\ue047'), 'the prepared face supplies the equals sign');
      assert.ok(privateGlyphs.some(call => call.text === '\ue042'), 'the prepared face supplies the percent sign');
      assert.ok(privateGlyphs.every(call => /__rhwp_host_face_/.test(call.font)));
    } else {
      assert.deepEqual(privateGlyphs, [], 'without a source face the canvas must not paint private codes');
      for (const token of operators) assert.ok(painted.includes(token), token);
    }
    assert.deepEqual(result.restored, result.screen, 'portable output must restore the screen');
    assert.deepEqual(result.print.privateGlyphs, privateGlyphs, 'Canvas2D print must resolve the same equation faces');
    if (!bytes) for (const token of operators) assert.ok(result.print.painted.includes(token), token);
    for (const { text, hostAlias } of result.svg) {
      assert.equal(hostAlias, false);
      assert.doesNotMatch(text, /[\ue000-\uf8ff]/u, 'external SVG cannot use a screen-only face');
      for (const token of operators) assert.ok(text.includes(token), token);
    }
  } finally {
    await page.close();
  }
}

const browser = await launchBrowser();
try {
  await checkPortablePrint(browser, null);
  await checkPortablePrint(browser, readFileSync(
    new URL('../../tests/fixtures/fonts/last-resort/LastResortHE-Regular.ttf', import.meta.url)));
  if (font) await checkPortablePrint(browser, font);
  for (const supplied of font ? [false, true] : [false]) {
    const page = await createPage(browser);
    try {
      await loadApp(page, '?renderer=canvaskit&canvaskitMode=default&canvaskitSurface=software');
      await installEquationProvider(page, supplied ? font : null);
      await loadHwpFile(page, 'eq-01.hwp');
      if (!supplied) {
        const state = await page.evaluate(() => ({
          actual: window.__renderBackend, selection: window.__canvasView.getRendererSessionDiagnostics(),
          reads: window.equationFaceReads,
        }));
        assert.equal(state.actual, 'canvas2d');
        assert.equal(state.selection.selectionReason, 'canvaskitResourcePreparationFailed');
        assert.match(state.selection.selectionError, /HyhwpEQ/);
        assert.equal(state.reads, 0);
        console.log(JSON.stringify({ supplied, actual: state.actual, reason: state.selection.selectionError }));
        continue;
      }
      const result = await page.evaluate(() => {
        const wasm = window.__wasm;
        const renderer = window.__canvasView.pageRenderer.canvaskitRenderer;
        if (window.__renderBackend !== 'canvaskit' || !renderer) {
          throw Error(window.__canvasView.getRendererSessionDiagnostics().selectionError
            || 'Expected CanvasKit after supplying the equation font');
        }
        const tree = structuredClone(wasm.getPageLayerTreeObject(0, 'screen'));
        let equations = 0;
        const nodes = [tree.root];
        while (nodes.length) {
          const node = nodes.pop();
          if (node.children) nodes.push(...node.children);
          if (node.child) nodes.push(node.child);
          for (const op of node.ops ?? []) {
            if (op.type !== 'equation') continue;
            // Exercise direct glyph replay even when a usable SVG is available.
            delete op.svgContent;
            delete op.svgResourceId;
            equations++;
          }
        }
        const canvas = document.createElement('canvas');
        canvas.width = Math.ceil(tree.pageWidth);
        canvas.height = Math.ceil(tree.pageHeight);
        renderer.renderPage(tree, canvas, 1, wasm.getPageInfo(0),
          key => wasm.getSourceFontBytes(key), wasm.documentGeneration, key => wasm.getSourceImageBytes(key));
        return { equations, reads: window.equationFaceReads, ...renderer.getEquationReplayDiagnostics() };
      });
      console.log(JSON.stringify({ supplied, ...result }));
      assert.equal(result.equations, 3);
      assert.equal(result.svgReplays, 0);
      assert.equal(result.routes.length, result.equations);
      assert.equal(result.failedReplays, 0);
      assert.equal(result.layoutReplays, result.equations);
      assert.ok(result.reads > 0);
    } finally {
      await page.close();
    }
  }
} finally {
  await closeBrowser(browser);
}

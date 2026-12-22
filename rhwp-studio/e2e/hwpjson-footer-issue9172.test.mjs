import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createNewDocument, runTest } from './helpers.mjs';

const output = new URL('../../output/e2e/issue9172-footer/', import.meta.url);

// The three raw CF_HTML captures came from Hancom Office 2020 desktop,
// with the original footer apply-page modes and the data-hwpjson comment intact.
function clipboardHtml(apply) {
  const bytes = readFileSync(new URL(`../../tests/fixtures/issue_9172/footer-${apply}-clipboard-2020.html`, import.meta.url));
  const header = bytes.subarray(0, 105).toString('ascii');
  const start = Number(header.match(/StartHTML:(\d+)/)[1]);
  const end = Number(header.match(/EndHTML:(\d+)/)[1]);
  return bytes.subarray(start, end).toString('utf8');
}

runTest('Issue 9172: Hancom clipboard preserves all footer page modes', async ({ page }) => {
  mkdirSync(output, { recursive: true });
  for (let apply = 0; apply < 3; apply++) {
    await createNewDocument(page);
    await page.evaluate(() => document.querySelector('.modal-overlay .dialog-btn-primary')?.click());
    const actual = await page.evaluate(({ apply, html }) => {
      const wasm = window.__wasm;
      const input = window.__inputHandler;
      input.focus();
      const proto = Object.getPrototypeOf(wasm.doc);
      const paste = proto.pasteHwpJson;
      let modelCalls = 0;
      proto.pasteHwpJson = function (...args) {
        modelCalls++;
        return paste.apply(this, args);
      };
      try {
        const data = new DataTransfer();
        data.setData('text/plain', `BODY-9172-${apply}`);
        data.setData('text/html', html);
        input.textarea.dispatchEvent(new ClipboardEvent('paste', {
          clipboardData: data, bubbles: true, cancelable: true,
        }));
      } finally {
        proto.pasteHwpJson = paste;
      }
      const footer = () => JSON.parse(wasm.getHeaderFooter(0, false, apply));
      const original = footer();
      const body = Array.from({ length: wasm.getParagraphCount(0) }, (_, para) =>
        wasm.getTextRange(0, para, 0, wasm.getParagraphLength(0, para))).join('\n');
      const outputs = [['hwp', wasm.exportHwp()], ['hwpx', wasm.exportHwpx()]];
      const reopened = [];
      for (const [ext, bytes] of outputs) {
        wasm.loadDocument(bytes, `footer-${apply}.${ext}`);
        reopened.push(footer());
        const saved = ext === 'hwp' ? wasm.exportHwp() : wasm.exportHwpx();
        wasm.loadDocument(saved, `footer-${apply}-resaved.${ext}`);
        reopened.push(footer());
      }
      return { modelCalls, original, body, reopened, outputs: outputs.map(([ext, bytes]) => [ext, Array.from(bytes)]) };
    }, { apply, html: clipboardHtml(apply) });
    assert.equal(actual.modelCalls, 1, `apply=${apply} document model path`);
    assert.equal(actual.original.exists, true);
    assert.equal(actual.original.applyTo, apply);
    assert.equal(actual.original.text, `FOOTER-9172-${apply}`);
    assert.ok(actual.body.includes(`BODY-9172-${apply}`));
    for (const footer of actual.reopened) assert.deepEqual(footer, actual.original);
    for (const [ext, bytes] of actual.outputs) {
      writeFileSync(new URL(`footer-${apply}-pasted.${ext}`, output), Buffer.from(bytes));
    }
    console.log(`  PASS: apply=${apply} model paste, HWP/HWPX two saves and reopens`);
  }
});

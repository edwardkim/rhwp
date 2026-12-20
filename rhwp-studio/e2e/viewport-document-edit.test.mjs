// Exercise the Studio open, click, IME, undo and download paths while tail pagination is paused.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { measureTyping } from './viewport-document-paint-timing.mjs';
import { createPage, loadApp, runTest } from './helpers.mjs';

const text = '가나다라마바사';
const documents = [
  { id: 'handbook', name: '2025 행정업무운영 편람(최종).hwpx', page: 1, section: 0, paragraph: 2, offset: 0 },
  { id: 'control', name: 'hwp3-sample14-hwp5.hwpx', page: 0, section: 0, paragraph: 0, offset: 6, verifyPrint: true },
];

async function checkDocument(page, client, fixture) {
  const { name, section, paragraph, offset } = fixture;
  const source = await readFile(new URL('../../samples/' + name, import.meta.url));
  await loadApp(page, '?layout=viewport&renderBackend=canvas2d&background=paused');
  const original = await page.evaluate(({ file, base64 }) => {
    const { section, paragraph, offset } = file;
    const bytes = Uint8Array.from(atob(base64), c => c.charCodeAt(0));
    const doc = window.__wasm;
    doc.loadDocument(bytes, file.name);
    const caret = doc.getCursorRect(section, paragraph, offset);
    return {
      caret, pages: doc.pageCount, paragraph: doc.getTextRange(section, paragraph, 0, doc.getParagraphLength(section, paragraph)),
      last: doc.renderPageSvg(doc.pageCount - 1),
    };
  }, { file: fixture, base64: source.toString('base64') });
  assert.equal(original.caret.pageIndex, fixture.page);
  // Use the same file-open event as the local viewer. Save both actual downloadable blobs
  // in the test page so this can run against a remote CDP browser as well as headless.
  await page.evaluate(async ({ name, base64 }) => {
    const trigger = HTMLAnchorElement.prototype.click;
    window.viewportDownloads = new Map();
    HTMLAnchorElement.prototype.click = function () {
      if (this.download && this.href.startsWith('blob:')) {
        window.viewportDownloads.set(this.download, fetch(this.href).then(r => r.arrayBuffer()));
      } else {
        trigger.call(this);
      }
    };
    const bytes = Uint8Array.from(atob(base64), c => c.charCodeAt(0));
    const requestId = crypto.randomUUID();
    await new Promise((resolve, reject) => {
      const off = window.__eventBus.on('open-document-bytes:done', result => {
        if (result.requestId !== requestId) return;
        off();
        if (result.ok) resolve();
        else reject(new Error(result.error));
      });
      window.__eventBus.emit('open-document-bytes', { bytes, fileName: name, requestId, skipUnsavedGuard: true });
    });
  }, { name, base64: source.toString('base64') });

  const surface = '.viewport-document-page[data-page-index="' + fixture.page + '"]';
  await page.$eval(surface, el => el.scrollIntoView({block: 'start'}));
  await page.waitForSelector(surface + ' canvas');
  const anchor = await page.$eval(surface, (el, caret) => {
    const r = el.getBoundingClientRect();
    return { x: r.left + caret.x + 0.2, y: r.top + caret.y + caret.height / 2 };
  }, original.caret);
  await page.mouse.click(anchor.x, anchor.y);
  await page.waitForSelector(surface + ' .viewport-document-caret:not([hidden])');
  if (process.argv.includes('--measure')) {
    const mode = process.argv.includes('--plain') ? 'plain' : 'ime';
    const samples = await measureTyping(page, client, surface, anchor, mode);
    console.log(JSON.stringify({ file: name, browser: await page.browser().version(), samples }));
    return;
  }
  if (fixture.verifyPrint) {
    // Confirm a paragraph split asks for the full editor, and paste plus input-device undo
    // leave the original paragraph/caret intact before the IME/save comparison below.
    await page.keyboard.press('Enter');
    assert.match(await page.$eval('.viewport-document-dialog [role=alert]', el => el.textContent), /전체 편집기/);
    await page.evaluate(() => {
      const clipboardData = new DataTransfer();
      clipboardData.setData('text/plain', '붙여넣기');
      document.activeElement.dispatchEvent(new ClipboardEvent('paste', {clipboardData, bubbles:true, cancelable:true}));
    });
    await page.waitForFunction(sel => Number(document.querySelector(sel)?.dataset.revision) > 0, {}, surface);
    const pasted = await page.$eval(surface, el => el.dataset.revision);
    await page.evaluate(() => {
      document.activeElement.dispatchEvent(new InputEvent('beforeinput', {
        inputType:'historyUndo', bubbles:true, cancelable:true,
      }));
    });
    await page.waitForFunction((sel, revision) => document.querySelector(sel)?.dataset.revision !== revision,
      {}, surface, pasted);
  }
  if (process.argv.includes('--burst')) {
    // Send the IME stream without waiting for a frame between events. Immediately save
    // the document and reopen that download to catch a lost or reordered trailing edit.
    for (const [index, syllable] of Array.from(text).entries()) {
      for (const preedit of ['ㄱㄴㄷㄹㅁㅂㅅ'[index], syllable]) {
        await client.send('Input.imeSetComposition', { text: preedit, selectionStart: 1, selectionEnd: 1 });
      }
      await client.send('Input.insertText', { text: syllable });
    }
    await page.evaluate(() => {
      [...document.querySelectorAll('.viewport-document-dialog button')].find(b => b.textContent === 'HWPX 내려받기').click();
    });
    const fileName = name.replace(/\.hwpx?$/i, '.hwpx');
    await page.waitForFunction(n => window.viewportDownloads.has(n), {}, fileName);
    const saved = await page.evaluate(async ({fileName, section, paragraph}) => {
      const bytes = await window.viewportDownloads.get(fileName);
      window.viewportDownloads.delete(fileName);
      const doc = window.__wasm;
      doc.loadDocument(new Uint8Array(bytes), fileName);
      return doc.getTextRange(section, paragraph, 0, doc.getParagraphLength(section, paragraph));
    }, {fileName, section, paragraph});
    const expected = Array.from(original.paragraph);
    expected.splice(offset, 0, text);
    assert.equal(saved, expected.join(''));
    console.log('  ' + name + ' · 연속 조합 직후 저장한 HWPX에서 일곱 글자와 원래 문단을 확인');
  } else {
    for (const syllable of text) {
      await client.send('Input.imeSetComposition', { text: syllable, selectionStart: 1, selectionEnd: 1 });
      await page.waitForSelector(surface + ' .viewport-document-preedit:not([hidden])');
      await client.send('Input.insertText', { text: syllable });
      await page.waitForSelector(surface + ' .viewport-document-preedit:not([hidden])', {hidden:true});
    }
  }
  await page.mouse.click(anchor.x, anchor.y);
  const deleteAt = await page.evaluate(() => Date.now());
  const previousRevision = await page.$eval(surface, el => el.dataset.revision);
  await page.keyboard.press('Delete');
  await page.waitForFunction((selector, previous) => document.querySelector(selector)?.dataset.revision !== previous,
    {}, surface, previousRevision);
  const expected = Array.from(original.paragraph);
  expected.splice(offset, 0, text);
  // Recover the actual idle snapshot without completing the worker's tail. Reopening a copy
  // in the regular editor also proves which character Delete removed before undo restores it.
  await page.waitForFunction(async (fileName, since) => {
    const { listAutosaveDrafts } = await import('/src/recovery/autosave-store.ts');
    const drafts = await listAutosaveDrafts();
    return drafts.some(draft => draft.fileName === fileName && draft.savedAt >= since && draft.dirtyReason === 'viewport-edit');
  }, { polling: 500, timeout: 60000 }, name, deleteAt);
  const recovered = await page.evaluate(async ({ name, section, paragraph }) => {
    const { listAutosaveDrafts } = await import('/src/recovery/autosave-store.ts');
    const draft = (await listAutosaveDrafts()).find(item => item.fileName === name && item.dirtyReason === 'viewport-edit');
    const doc = window.__wasm;
    doc.loadDocument(draft.data, name);
    return { text: doc.getTextRange(section, paragraph, 0, doc.getParagraphLength(section, paragraph)),
      pages: doc.pageCount, last: doc.renderPageSvg(doc.pageCount - 1) };
  }, { name, section, paragraph });
  const deleted = Array.from(original.paragraph);
  deleted.splice(offset, 0, Array.from(text).slice(1).join(''));
  assert.equal(recovered.text, deleted.join(''));
  assert.equal(recovered.pages, original.pages);
  assert.ok(recovered.last === original.last);
  console.log('  ' + name + ' · Delete 후 자동 저장 복구본 확인');
  await page.keyboard.down('Control');
  try { await page.keyboard.press('z'); }
  finally { await page.keyboard.up('Control'); }

  for (const format of ['hwp', 'hwpx']) {
    const fileName = name.replace(/\.hwpx?$/i, '.' + format);
    await page.evaluate(format => {
      const button = Array.from(document.querySelectorAll('.viewport-document-dialog button'))
        .find(b => b.textContent === format.toUpperCase() + ' 내려받기');
      button.click();
    }, format);
    await page.waitForFunction(n => window.viewportDownloads.has(n), {}, fileName);
    const saved = await page.evaluate(async ({ fileName, section, paragraph }) => {
      const data = await window.viewportDownloads.get(fileName);
      const doc = window.__wasm;
      doc.loadDocument(new Uint8Array(data), fileName);
      return {
        pages: doc.pageCount, paragraph: doc.getTextRange(section, paragraph, 0, doc.getParagraphLength(section, paragraph)),
        last: doc.renderPageSvg(doc.pageCount - 1),
        progress: document.querySelector('.viewport-document-dialog output').textContent,
      };
    }, { fileName, section, paragraph });
    assert.equal(saved.paragraph, expected.join(''));
    assert.equal(saved.pages, original.pages);
    assert.ok(saved.last === original.last, 'the final page and its objects survive partial-layout saving');
    assert.match(saved.progress, /^[123]쪽까지 조판$/);
    console.log('  ' + fileName + ' · ' + saved.progress + ' 상태에서 저장 · 재열기 ' + saved.pages + '쪽');
  }
  if (fixture.verifyPrint || process.argv.includes('--large-print')) {
    await page.waitForFunction(() => [...document.querySelectorAll('.viewport-document-dialog button')]
      .some(button => button.textContent === '인쇄·PDF' && !button.closest('[inert]')));
    await page.evaluate(() => {
      const observer = new MutationObserver(records => {
        for (const frame of records.flatMap(record => [...record.addedNodes])) {
          if (frame.id !== 'rhwp-print-surface') continue;
          observer.disconnect();
          frame.addEventListener('load', () => {
            frame.contentWindow.print = () => {
              // The SVG may place each scalar in its own text element.
              window.viewportPrintPages = Array.from(frame.contentDocument.querySelectorAll('.page'),
                el => [...el.querySelectorAll('text')].map(node => node.textContent).join(''));
            };
          }, { once: true });
        }
      });
      observer.observe(document.body, {childList: true, subtree: true});
      [...document.querySelectorAll('.viewport-document-dialog button')].find(b => b.textContent === '인쇄·PDF').click();
    });
    await page.waitForFunction(() => {
      if (document.querySelector('[data-testid="pdf-print-dialog"]')) return true;
      [...document.querySelectorAll('button')].find(b => b.offsetWidth && ['대체 글꼴로 보기','그대로 보기'].includes(b.textContent.trim()))?.click();
    }, { polling: 100, timeout: 120000 });
    await page.click('.dialog-wrap:has([data-testid="pdf-print-dialog"]) .dialog-btn-primary');
    await page.waitForFunction(() => window.viewportPrintPages, { timeout: 180000 });
    const printed = await page.evaluate(() => window.viewportPrintPages);
    assert.equal(printed.length, original.pages);
    assert.ok(printed[fixture.page].includes(text), 'the print surface includes the current revision');
    console.log('  ' + name + ' · 현재 편집을 반영한 인쇄 ' + printed.length + '쪽');
  }
}

await runTest('#10041 — 뒤쪽 조판을 멈춘 상태의 실제 한글 편집과 저장', async ({ browser }) => {
  const requested = process.argv.find(arg => arg.startsWith('--document='))?.slice('--document='.length);
  const fixtures = requested === undefined ? documents : documents.filter(fixture => fixture.id === requested);
  assert.ok(fixtures.length, '지원하는 문서 선택값은 handbook, control입니다.');
  for (const fixture of fixtures) {
    const page = await createPage(browser);
    try { await checkDocument(page, await page.createCDPSession(), fixture); }
    finally { await page.close(); }
  }
}, { skipLoadApp: true });

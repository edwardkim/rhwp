// Exercise real Studio document replacement while the old editable owner still contains the only copy of an edit.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { loadApp, runTest } from './helpers.mjs';

await runTest('#10041 — 문서 교체 실패·취소 때 원래 본문과 입력 초점을 보존한다', async ({page}) => {
  const name = 'hwp3-sample14-hwp5.hwpx';
  const source = await readFile(new URL('../../samples/' + name, import.meta.url));
  const cdp = await page.createCDPSession();
  await loadApp(page, '?layout=viewport&background=paused');
  const anchor = await page.evaluate(async ({name, encoded}) => {
    const bytes = Uint8Array.from(atob(encoded), c => c.charCodeAt(0));
    const results = new Map(), held = new Map();
    const originalPost = Worker.prototype.postMessage;
    let edits = 0;
    Worker.prototype.postMessage = function (request, ...args) {
      if (request.command?.type === 'edit') edits++;
      if (request.command?.type === 'open' && request.command.fileName.startsWith('hold-')) {
        held.set(request.command.fileName, () => originalPost.call(this, request, ...args));
        return;
      }
      originalPost.call(this, request, ...args);
    };
    let download, downloadCount = 0;
    const click = HTMLAnchorElement.prototype.click;
    HTMLAnchorElement.prototype.click = function () {
      if (this.download && this.href.startsWith('blob:')) {
        download = fetch(this.href).then(r => r.arrayBuffer());
        downloadCount++;
      } else click.call(this);
    };
    const open = (fileName, data) => {
      const off = __eventBus.on('open-document-bytes:done', result => {
        if (result.requestId === fileName) { off(); results.set(fileName, result); }
      });
      __eventBus.emit('open-document-bytes', {fileName, bytes: data, requestId: fileName});
    };
    __wasm.loadDocument(bytes, name);
    const position = __wasm.getCursorRect(0, 0, 6);
    const original = __wasm.getTextRange(0, 0, 0, __wasm.getParagraphLength(0, 0));
    let nextPage;
    for (let para = 0; para < __wasm.getParagraphCount(0); para++) {
      const length = __wasm.getParagraphLength(0, para);
      if (length < 3) continue;
      const point = __wasm.getCursorRect(0, para, 2);
      if (point.pageIndex !== 1) continue;
      const hit = __wasm.hitTest(1, point.x + 0.2, point.y + point.height / 2);
      if (hit.paragraphIndex === para && hit.charOffset === 2 && hit.parentParaIndex === undefined) {
        nextPage = {point, para, original: __wasm.getTextRange(0, para, 0, length)};
        break;
      }
    }
    const otherPosition = __wasm.getCursorRect(0, 0, 2);
    window.replacement = {open, bytes, results, held, edits: () => edits, download: () => download, downloadCount: () => downloadCount};
    open(name, bytes);
    return {position, otherPosition, original, nextPage};
  }, {name, encoded: source.toString('base64')});
  const result = async name => {
    await page.waitForFunction(name => replacement.results.has(name), {}, name);
    return page.evaluate(name => replacement.results.get(name), name);
  };
  const start = (name, valid) => page.evaluate(([name, valid]) => {
    replacement.open(name, valid ? replacement.bytes.slice() : Uint8Array.of(0x00));
  }, [name, valid]);
  const held = name => page.waitForFunction(name => replacement.held.has(name), {}, name);
  const release = name => page.evaluate(name => replacement.held.get(name)(), name);
  const restored = () => page.evaluate(() => {
    const dialog = document.querySelector('.viewport-document-dialog');
    return dialog === replacement.first && dialog.open && !dialog.inert &&
      document.activeElement === dialog.querySelector('.viewport-document-input');
  });

  assert.equal((await result(name)).ok, true);
  const onPage = pos => page.evaluate(({x, y, height}) => {
    replacement.first = document.querySelector('.viewport-document-dialog');
    const rect = replacement.first.querySelector('[data-page-index="0"]').getBoundingClientRect();
    return {x: rect.left + x + 0.2, y: rect.top + y + height / 2};
  }, pos);
  const point = await onPage(anchor.position);
  await page.mouse.click(point.x, point.y);
  await page.waitForSelector('.viewport-document-caret:not([hidden])');
  const firstBroken = 'hold-superseded.hwpx', secondBroken = 'hold-invalid.hwpx';
  await start(firstBroken, false);
  await held(firstBroken);
  await start(secondBroken, false);
  await held(secondBroken);
  assert.equal((await result(firstBroken)).ok, false);
  assert.equal(await page.evaluate(() => replacement.first.inert), true);
  await cdp.send('Input.insertText', {text: '중간입력'});
  await release(secondBroken);
  assert.equal((await result(secondBroken)).ok, false);
  assert.equal(await restored(), true, 'the same owner and caret must receive the next key after failure');
  assert.equal(await page.evaluate(() => replacement.edits()), 0);

  // A native IME composition belongs to the caret where it began. A click in
  // the same canvas keeps the textarea as the keyboard target.
  const endEvent = await page.evaluateHandle(() => {
    const events = [];
    document.activeElement.addEventListener('compositionend', event => events.push(event.data), {once: true});
    return events;
  });
  const preedit = text => cdp.send('Input.imeSetComposition',
    {text, selectionStart: Array.from(text).length, selectionEnd: Array.from(text).length});
  await preedit('한');
  await page.waitForSelector('.viewport-document-preedit:not([hidden])');
  const other = await onPage(anchor.otherPosition);
  await page.mouse.click(other.x, other.y);
  assert.deepEqual(await endEvent.jsonValue(), ['한'], 'the old native composition ended at the mouse click');
  await endEvent.dispose();
  await preedit('ㄷ');
  await preedit('');
  await preedit('다');
  await cdp.send('Input.insertText', {text: '다'});
  async function savedParagraph() {
    const previous = await page.evaluate(() => {
      const n = replacement.downloadCount();
      [...replacement.first.querySelectorAll('button')].find(b => b.textContent === 'HWPX 내려받기').click();
      return n;
    });
    await page.waitForFunction(n => replacement.downloadCount() > n && !replacement.first.querySelector('header').inert, {}, previous);
    const text = await page.evaluate(async () => {
      __wasm.loadDocument(new Uint8Array(await replacement.download()), 'click-saved.hwpx');
      return __wasm.getTextRange(0, 0, 0, __wasm.getParagraphLength(0, 0));
    });
    await page.focus('.viewport-document-input');
    return text;
  }
  async function undo() {
    await page.keyboard.down('Control');
    try { await page.keyboard.press('z'); } finally { await page.keyboard.up('Control'); }
  }
  const withFirst = anchor.original.slice(0, 6) + '한' + anchor.original.slice(6);
  assert.equal(await savedParagraph(), withFirst.slice(0, 2) + '다' + withFirst.slice(2));
  await undo();
  assert.equal(await savedParagraph(), withFirst);
  await undo();
  assert.equal(await savedParagraph(), anchor.original, 'cancelled preedit did not add an undo entry');
  await page.mouse.click(point.x, point.y);
  await cdp.send('Input.imeSetComposition', {text: '복', selectionStart: 1, selectionEnd: 1});
  await page.waitForSelector('.viewport-document-preedit:not([hidden])');
  await start('cancelled.hwpx', true);
  await page.waitForSelector('.dialog-footer .dialog-btn');
  await page.evaluate(() => Array.from(document.querySelectorAll('.dialog-footer .dialog-btn'))
    .find(button => button.textContent.trim() === '취소').click());
  assert.equal((await result('cancelled.hwpx')).ok, false);
  assert.equal(await restored(), true, 'cancelling the discard prompt must restore text input focus');
  await cdp.send('Input.insertText', {text: '구성공'});
  assert.ok(anchor.nextPage, 'independently locate an editable body anchor on physical page two');
  const second = '[data-page-index="1"]';
  await page.$eval(second, el => el.scrollIntoView({block: 'start'}));
  await page.waitForSelector(second + ' canvas');
  const nextPoint = await page.$eval(second, (el, pos) => {
    const bounds = el.getBoundingClientRect();
    return {x: bounds.left + pos.x + 0.2, y: bounds.top + pos.y + pos.height / 2};
  }, anchor.nextPage.point);
  await page.mouse.click(nextPoint.x, nextPoint.y);
  await page.waitForSelector(second + ' .viewport-document-caret:not([hidden])');
  await cdp.send('Input.insertText', {text: '둘째쪽'});
  const priorDownloads = await page.evaluate(() => replacement.downloadCount());
  await page.keyboard.down('Control');
  try { await page.keyboard.press('s'); } finally { await page.keyboard.up('Control'); }
  await page.waitForFunction(n => replacement.downloadCount() > n, {}, priorDownloads);
  const saved = await page.evaluate(async para => {
    const bytes = new Uint8Array(await replacement.download());
    __wasm.loadDocument(bytes, 'saved.hwpx');
    return [0, para].map(index => __wasm.getTextRange(0, index, 0, __wasm.getParagraphLength(0, index)));
  }, anchor.nextPage.para);
  assert.deepEqual(saved, [
    anchor.original.slice(0, 6) + '복구성공' + anchor.original.slice(6),
    anchor.nextPage.original.slice(0, 2) + '둘째쪽' + anchor.nextPage.original.slice(2),
  ]);
  await page.waitForFunction(() => !document.querySelector('.viewport-document-view').inert);
  const next = 'hold-success.hwpx';
  await start(next, true);
  await held(next);
  const edits = await page.evaluate(() => replacement.edits());
  await cdp.send('Input.insertText', {text: '중간입력'});
  await release(next);
  assert.equal((await result(next)).ok, true);
  assert.equal(await page.evaluate(() => replacement.edits()), edits);
  assert.equal(await page.evaluate(() => replacement.first.isConnected), false);
}, {skipLoadApp: true});

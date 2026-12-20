// Run against Studio's Vite development server with the freshly built pkg/ WASM.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { createPage, launchBrowser, closeBrowser, loadApp } from '../../../rhwp-studio/e2e/helpers.mjs';

const fixture = fileURLToPath(new URL('../../../samples/2025 행정업무운영 편람(최종).hwpx', import.meta.url));
const phrase = '가나다라마바사아자차';
const suffix = '뒤글자';
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');

async function readEditor(page) {
  return page.evaluate(() => ({
    text: window.__wasm.getTextRange(0, 2, 0, 200),
    pages: window.__wasm.pageCount,
    offset: window.__inputHandler.cursor.getPosition().charOffset,
    composing: window.__inputHandler.isComposing,
  }));
}

async function check(page, label, text, composing = false) {
  const state = await readEditor(page);
  assert.equal(state.text, text, label);
  assert.equal(state.composing, composing, label);
  assert.equal(state.pages, 383, label);
  console.log(label, state);
}

async function openPageTwo(page) {
  const generation = await page.evaluate(() => {
    window.setInterval(() => {
      const button = [...document.querySelectorAll('button')].find(el =>
        el.getClientRects().length && ['그대로 보기', '대체 글꼴로 보기'].includes(el.textContent.trim()));
      button?.click();
    }, 100);
    return window.__wasm.documentGeneration;
  });
  await (await page.$('#file-input')).uploadFile(fixture);
  await page.waitForFunction(gen =>
    window.__wasm.documentGeneration > gen && window.__wasm.pageCount === 383
    && !document.querySelector('#file-input').value && document.querySelector('#scroll-container').scrollHeight > 300000,
  {timeout: 90000}, generation);
  const box = await page.evaluate(() => {
    const rect = window.__wasm.getCursorRect(0, 2, 0);
    if (rect.pageIndex !== 1) throw Error('expected physical page 2');
    const box = window.__inputHandler.formBboxToOverlayRect(
      {x: rect.x, y: rect.y, w: 1, h: rect.height}, rect.pageIndex);
    document.querySelector('#scroll-container').scrollTop = box.top - 220;
    return {top: box.top, left: box.left, height: box.height};
  });
  await twoFrames(page);
  const point = await page.$eval('#scroll-content', (el, box) => {
    const screen = el.getBoundingClientRect();
    return {x: screen.left + box.left + 0.2, y: screen.top + box.top + box.height / 2};
  }, box);
  await page.mouse.click(point.x, point.y);
  const hit = await page.evaluate(() => window.__inputHandler.cursor.getPosition());
  assert.deepEqual([hit.sectionIndex, hit.paragraphIndex, hit.cursorRect.pageIndex], [0, 2, 1]);
  return point;
}

function twoFrames(page) {
  return page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
}

async function historyKey(page, key) {
  await page.keyboard.down('Control');
  try { await page.keyboard.press(key); }
  finally { await page.keyboard.up('Control'); }
}

async function saveViaMenu(page, format) {
  await page.click('#menu-bar .menu-item[data-menu="file"] .menu-title');
  await page.click(`.md-item[data-cmd="file:save-as-${format}"]`);
  await page.waitForSelector('.modal-overlay .dialog-body input[type="text"]', {visible: true});
  await page.$eval('.modal-overlay .dialog-btn-primary', button => button.click());
  await page.waitForFunction(f => window.savedBlobs[f]?.size > 0, {timeout: 90000}, format);
  const receipt = await page.evaluate(async f => {
    const blob = window.savedBlobs[f];
    const digest = await crypto.subtle.digest('SHA-256', await blob.arrayBuffer());
    return {format: f, bytes: blob.size, sha256: [...new Uint8Array(digest)].map(n => n.toString(16).padStart(2, '0')).join('')};
  }, format);
  console.log('saved', receipt);
}

async function reopenSaved(page, format) {
  const generation = await page.evaluate(f => {
    const generation = window.__wasm.documentGeneration;
    const input = document.querySelector('#file-input');
    const transfer = new DataTransfer();
    transfer.items.add(new File([window.savedBlobs[f]], `saved.${f}`));
    input.files = transfer.files;
    input.dispatchEvent(new Event('change', {bubbles: true}));
    return generation;
  }, format);
  await page.waitForFunction((gen, f) => window.__wasm.documentGeneration > gen
    && window.__wasm.getSourceFormat() === f && !document.querySelector('#file-input').value,
  {timeout: 90000}, generation, format);
  await check(page, `reopened ${format}`, phrase + suffix);
}

const browser = await launchBrowser();
try {
  const page = await createPage(browser, 1280, 900);
  await page.setBypassServiceWorker(true);
  const wasmUrls = new Set();
  page.on('response', response => {
    if (response.status() === 200 && /\.wasm(?:\?|$)/.test(response.url())) {
      wasmUrls.add(response.url());
    }
  });
  await loadApp(page, '?renderBackend=canvas2d');
  const hashes = await Promise.all([...wasmUrls].map(async url => {
    const response = await fetch(url, {cache: 'no-store'});
    assert.ok(response.ok, 'the observed WASM URL must be readable');
    return sha256(Buffer.from(await response.arrayBuffer()));
  }));
  console.log('browser / wasm', await browser.version(), hashes);
  assert.ok(hashes.length > 0, 'the browser must load a WASM artifact');
  if (process.env.EXPECTED_WASM) assert.ok(hashes.includes(process.env.EXPECTED_WASM));
  const point = await openPageTwo(page);
  const client = await page.createCDPSession();
  const update = text => client.send('Input.imeSetComposition', {text, selectionStart: text.length, selectionEnd: text.length});
  const commit = text => client.send('Input.insertText', {text});
  await page.keyboard.sendCharacter(suffix);
  await page.keyboard.press('Home');
  await check(page, 'original', suffix);
  await page.addStyleTag({content: '#scroll-content .caret {opacity:0!important}'});
  const inkHash = async () => {
    await twoFrames(page);
    return sha256(await page.screenshot({clip: {
      x: Math.floor(point.x) - 4, y: Math.floor(point.y) - 14, width: 225, height: 35,
    }}));
  };
  const startingInk = await inkHash();
  for (const text of ['ㄱ', '가', '간']) await update(text);
  await check(page, 'preedit', '간' + suffix, true);
  await update('');
  await check(page, 'cancel', suffix);
  assert.equal(await inkHash(), startingInk, 'cancel must restore the suffix pixels');
  console.log('suffix pixels after cancel', startingInk);
  await historyKey(page, 'z');
  await check(page, 'undo after cancel', '');
  await historyKey(page, 'y');
  await check(page, 'redo suffix', suffix);
  await page.keyboard.press('Home');

  // The next consonant first appears as the current syllable's temporary coda.
  const initials = 'ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊ';
  const finals = 'ㄱ ㄲ ㄳ ㄴ ㄵ ㄶ ㄷ ㄹ ㄺ ㄻ ㄼ ㄽ ㄾ ㄿ ㅀ ㅁ ㅂ ㅄ ㅅ ㅆ ㅇ ㅈ ㅊ ㅋ ㅌ ㅍ ㅎ'.split(' ');
  await update(initials[0]);
  for (let i = 0; i < phrase.length; i++) {
    await update(phrase[i]);
    if (i + 1 < phrase.length) {
      await update(String.fromCharCode(phrase.charCodeAt(i) + 1 + finals.indexOf(initials[i + 1])));
    }
    await commit(phrase[i]);
  }
  await check(page, 'ten syllables', phrase + suffix);
  await historyKey(page, 'z');
  await check(page, 'undo input', suffix);
  await historyKey(page, 'y');
  await check(page, 'redo input', phrase + suffix);
  await page.keyboard.press('Home');
  for (let i = 0; i < phrase.length; i++) {
    await page.keyboard.press('Delete');
    await check(page, `Delete ×${i + 1}`, phrase.slice(i + 1) + suffix);
  }
  await historyKey(page, 'z');
  await check(page, 'undo ten deletes', phrase + suffix);

  // Only the OS file picker is replaced. The File menu runs its normal export,
  // pagination barrier and writeBlobToHandle; its resulting Blob is reopened.
  await page.evaluate(() => {
    window.savedBlobs = {};
    window.showSaveFilePicker = async ({suggestedName}) => ({
      name: suggestedName,
      createWritable: async () => {
        let contents;
        return {
          write: async blob => { contents = blob; },
          close: async () => { window.savedBlobs[suggestedName.split('.').at(-1)] = contents; },
        };
      },
    });
  });
  for (const format of ['hwpx', 'hwp']) await saveViaMenu(page, format);
  for (const format of ['hwpx', 'hwp']) await reopenSaved(page, format);
} finally {
  await closeBrowser(browser);
}

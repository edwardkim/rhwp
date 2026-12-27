/**
 * [#10643] 화면 우선 편집기(`?layout=viewport`)의 본문과 캐럿이 접근성 트리에 도달하는지 검사한다.
 *
 * 뒤쪽 조판을 멈춘 채 실행해, 아직 조판하지 않은 쪽으로 이어지는 문단도 현재 쪽의 글만
 * 전달하는지 확인한다. 화면 읽기 프로그램의 발화는 검사하지 않는다.
 */
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { loadApp, runTest } from './helpers.mjs';

const VIEWPORT = '?layout=viewport&renderBackend=canvas2d&background=paused';
const FORM = 'issue5599_oracle/3191107_leave_request_form.hwpx';
const HANDBOOK = '2025 행정업무운영 편람(최종).hwpx';
const LONG = Array.from({ length: 600 }, (_, i) => `가${String(i).padStart(4, '0')}나다라 `).join('');
const compact = value => value.replace(/\s/g, '');

const sample = async name => (await readFile(new URL('../../samples/' + name, import.meta.url))).toString('base64');

async function open(page, base64, name) {
  await page.evaluate(async ({ base64, name }) => {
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
  }, { base64, name });
  await page.waitForSelector('.viewport-document-dialog');
}

const create = (page, text) => page.evaluate(text => {
  const doc = window.__wasm;
  doc.createNewDocument();
  doc.insertText(0, 0, 0, text);
  let binary = '';
  for (const byte of doc.exportHwpx()) binary += String.fromCharCode(byte);
  return { base64: btoa(binary), pages: doc.pageCount, caret: doc.getCursorRect(0, 0, 0) };
}, text);

const pageText = async (page, index) => {
  const selector = `.viewport-document-dialog [data-page-text="${index}"]`;
  await page.waitForSelector(selector, { timeout: 15000 });
  return page.$eval(selector, element => element.textContent);
};

const scrollTo = (page, index) => page.$eval(`.viewport-document-page[data-page-index="${index}"]`,
  element => element.scrollIntoView({ block: 'start' }));

const input = page => page.$eval('.viewport-document-input', area => ({
  focused: document.activeElement === area, value: area.value,
  start: area.selectionStart, end: area.selectionEnd,
}));

const waitInput = (page, value, caret) => page.waitForFunction((value, caret) => {
  const area = document.querySelector('.viewport-document-input');
  return area.value === value && area.selectionStart === caret && area.selectionEnd === caret;
}, { timeout: 10000 }, value, caret).catch(async () => {
  assert.fail(`입력 요소가 문서와 다르다: ${JSON.stringify(await input(page))}, 기대 ${JSON.stringify({ value, caret })}`);
});

await runTest('#10643 — 화면 우선 편집기의 본문과 캐럿을 접근성 트리에 전달한다', async ({ page }) => {
  const client = await page.createCDPSession();
  await loadApp(page, VIEWPORT);
  await open(page, await sample(FORM), 'form.hwpx');
  await pageText(page, 0);
  const { nodes } = await client.send('Accessibility.getFullAXTree');
  const names = nodes.filter(node => !node.ignored && node.role?.value === 'StaticText').map(node => compact(node.name.value));
  assert.ok(names.some(name => name.includes('제9호')), '신청서 제목이 접근성 트리에 있다');
  assert.equal(names.filter(name => name === '생년월일').length, 2, "'생년월일' 셀 글이 둘이다");
  console.log('  신청서 제목과 중첩 표의 두 셀이 접근성 트리에 있다');

  // 세 쪽에 걸친 한 문단. 한 쪽씩 조판하며 읽은 글을 이으면 원문이다.
  await loadApp(page, VIEWPORT);
  const long = await create(page, LONG);
  assert.equal(long.pages, 3);
  await open(page, long.base64, 'long.hwpx');
  const seen = [await pageText(page, 0)];
  assert.ok(seen[0].length < LONG.length, '첫 쪽은 뒤쪽 조판이 멈춰 있어도 자기 글만 전달한다');
  for (let index = 1; index < 3; index++) {
    await scrollTo(page, index);
    seen.push(await pageText(page, index));
  }
  assert.equal(seen.join(''), LONG);
  const placed = await page.evaluate(() => {
    const box = selector => document.querySelector(selector).getBoundingClientRect();
    const text = box('[data-page-text="2"]'), sheet = box('.viewport-document-page[data-page-index="2"]');
    return Math.abs(text.top - sheet.top) + Math.abs(text.left - sheet.left);
  });
  assert.ok(placed < 1, `글은 그린 쪽 위에 놓인다 (${placed})`);
  console.log('  세 쪽에 걸친 문단을 빠짐과 반복 없이 전달한다');

  await loadApp(page, VIEWPORT);
  const handbook = await sample(HANDBOOK);
  const expected = await page.evaluate(base64 => {
    const doc = window.__wasm;
    doc.loadDocument(Uint8Array.from(atob(base64), c => c.charCodeAt(0)), 'handbook.hwpx');
    return [0, 1].map(index => doc.getPageText(index).nodes.map(node => node.text).join(''));
  }, handbook);
  await open(page, handbook, HANDBOOK);
  assert.equal(await pageText(page, 0), expected[0]);
  await scrollTo(page, 1);
  assert.equal(await pageText(page, 1), expected[1]);
  console.log('  큰 문서의 쪽 글이 일반 편집기와 같다');

  await loadApp(page, VIEWPORT);
  const paragraph = '😀Hello 가나';
  const original = await create(page, paragraph);
  await open(page, original.base64, 'short.hwpx');
  const surface = '.viewport-document-page[data-page-index="0"]';
  await page.waitForSelector(surface + ' canvas');
  const anchor = await page.$eval(surface, (element, caret) => {
    const box = element.getBoundingClientRect();
    return { x: box.left + caret.x + 0.2, y: box.top + caret.y + caret.height / 2 };
  }, original.caret);
  await page.mouse.click(anchor.x, anchor.y);
  await waitInput(page, paragraph, 0);
  assert.ok((await input(page)).focused);
  await page.keyboard.press('ArrowRight');
  await waitInput(page, paragraph, 2);
  await page.keyboard.press('End');
  await waitInput(page, paragraph, 2);
  await page.keyboard.press('ArrowLeft');
  await waitInput(page, paragraph, 0);
  await client.send('Input.imeSetComposition', { text: '하', selectionStart: 1, selectionEnd: 1 });
  await client.send('Input.insertText', { text: '한' });
  await waitInput(page, '한' + paragraph, 1);
  await page.keyboard.type('a');
  await waitInput(page, '한a' + paragraph, 2);
  await page.waitForFunction(text => document.querySelector('[data-page-text="0"]')?.textContent.includes(text),
    { timeout: 10000 }, '한a' + paragraph);
  await page.keyboard.press('Backspace');
  await waitInput(page, '한' + paragraph, 1);
  await page.keyboard.down('Control');
  await page.keyboard.press('z');
  await page.keyboard.press('z');
  await page.keyboard.up('Control');
  await waitInput(page, '한' + paragraph, 1);
  console.log('  클릭·이동·조합·입력·삭제·실행 취소 뒤 입력 요소가 현재 문단과 캐럿을 전달한다');
});

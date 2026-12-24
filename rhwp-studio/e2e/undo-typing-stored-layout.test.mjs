/**
 * E2E 테스트: 입력을 실행 취소하면 파일에 저장된 줄 배치까지 돌아온다
 *
 * 글자를 넣으면 코어가 문단과 뒤 문단의 줄 배치를 새로 계산한다. 넣은 글자만 지우면 그 값이 남아
 * 쪽수와 저장 결과가 편집 전과 달라진다. 실제 키 입력·한글 조합·Ctrl+Z 로 넣고 되돌린 뒤
 * 쪽수와 exportHwp 바이트가 편집 전과 같은지 본다.
 */
import { readFile } from 'node:fs/promises';
import { runTest, setTestCase, loadApp, moveCursorTo, getPageCount, assert } from './helpers.mjs';

const ROOT = new URL('../../', import.meta.url);
/**
 * [문서, 입력할 문단, 저장 바이트 비교] — 한 글자를 넣으면 줄 배치가 달라지는 문서들.
 * s-hwpx-02.hwpx 는 문단 조각을 복원하면 뒤 문단의 줄 세로 위치가 쪽마다 0 부터 다시 매겨진다.
 * 선택 삭제의 실행 취소도 같으므로 여기서는 쪽수만 본다.
 */
const DOCUMENTS = [
  ['saved/s-hwpx-02.hwpx', 0, false],
  ['tests/fixtures/issue7910/no-auto.hwp', 5, true],
  ['tests/fixtures/kli-tail-pagination/extracted.hwp', 0, true],
  ['tests/fixtures/page_flow/issue10224/tail_spacing.hwp', 0, true],
];

const wait = ms => new Promise(resolve => setTimeout(resolve, ms));

async function openDocument(page, path) {
  const base64 = (await readFile(new URL(path, ROOT))).toString('base64');
  await page.evaluate(async (data, name) => {
    const bytes = Uint8Array.from(atob(data), ch => ch.charCodeAt(0));
    const info = window.__wasm.loadDocument(bytes, name);
    const { loadWebFonts } = await import('/src/core/font-loader.ts');
    await loadWebFonts(info.fontsUsed ?? []);
    await document.fonts.ready;
    await window.__canvasView.loadDocument();
  }, base64, path.split('/').at(-1));
  await wait(800);
}

/** 저장 결과에는 캐럿 위치도 들어가므로 늘 같은 자리에서 잰다. */
async function measure(page, para) {
  await moveCursorTo(page, 0, para, 0);
  const state = await page.evaluate(async (p) => {
    const digest = await crypto.subtle.digest('SHA-256', window.__wasm.exportHwp());
    return {
      hash: [...new Uint8Array(digest)].map(b => b.toString(16).padStart(2, '0')).join(''),
      length: window.__wasm.getParagraphLength(0, p),
      undo: window.__inputHandler.history.canUndo(),
    };
  }, para);
  return { ...state, pages: await getPageCount(page) };
}

async function shortcut(page, key, shift = false) {
  await page.keyboard.down('Control');
  if (shift) await page.keyboard.down('Shift');
  await page.keyboard.press(key);
  if (shift) await page.keyboard.up('Shift');
  await page.keyboard.up('Control');
  await wait(500);
}

function assertRestored(before, after, name, compareBytes) {
  assert(after.pages === before.pages, `${name}: 쪽수가 돌아온다 (${before.pages} → ${after.pages})`);
  assert(after.length === before.length, `${name}: 글이 돌아온다`);
  if (compareBytes) assert(after.hash === before.hash, `${name}: HWP 저장 바이트가 같다`);
}

await runTest('입력 실행 취소와 저장된 줄 배치', async ({ page }) => {
  const client = await page.createCDPSession();
  let changed = 0;
  // 편집한 문서를 두고 다음 문서로 넘어갈 때 뜨는 저장 확인을 받아들인다.
  page.on('dialog', dialog => dialog.accept());
  for (const [path, para, bytes] of DOCUMENTS) {
    setTestCase(path);
    console.log(`\n[${path}] 문단 ${para}`);
    await loadApp(page);
    await openDocument(page, path);
    const before = await measure(page, para);
    await page.evaluate(() => window.__inputHandler.focus());

    await page.keyboard.type('abc', { delay: 20 });
    await wait(500);
    const typed = await page.evaluate(p => window.__wasm.getParagraphLength(0, p), para);
    const typedPages = await getPageCount(page);
    if (typedPages !== before.pages) changed++;
    assert(typed === before.length + 3, `세 글자가 들어갔다 (${before.pages}쪽 → ${typedPages}쪽)`);
    await shortcut(page, 'KeyZ');
    while ((await page.evaluate(() => window.__inputHandler.history.canUndo()))) await shortcut(page, 'KeyZ');
    assertRestored(before, await measure(page, para), '입력 → 실행 취소', bytes);

    await shortcut(page, 'KeyZ', true);
    const redone = await page.evaluate(p => window.__wasm.getParagraphLength(0, p), para);
    assert(redone > before.length, '다시 실행으로 글이 들어갔다');
    while ((await page.evaluate(() => window.__inputHandler.history.canUndo()))) await shortcut(page, 'KeyZ');
    assertRestored(before, await measure(page, para), '다시 실행 → 실행 취소', bytes);

    for (const text of ['ㅎ', '하', '한']) {
      await client.send('Input.imeSetComposition', { text, selectionStart: 1, selectionEnd: 1 });
      await wait(100);
    }
    await client.send('Input.insertText', { text: '한' });
    await wait(500);
    const composed = await page.evaluate(p => window.__wasm.getTextRange(0, p, 0, 1), para);
    assert(composed === '한', `한글 조합이 들어갔다 (${composed})`);
    while ((await page.evaluate(() => window.__inputHandler.history.canUndo()))) await shortcut(page, 'KeyZ');
    assertRestored(before, await measure(page, para), '한글 조합 → 실행 취소', bytes);

    await client.send('Input.imeSetComposition', { text: 'ㅎ', selectionStart: 1, selectionEnd: 1 });
    await wait(200);
    await client.send('Input.imeSetComposition', { text: '', selectionStart: 0, selectionEnd: 0 });
    await wait(500);
    assertRestored(before, await measure(page, para), '한글 조합 취소', bytes);
  }

  // 빈 머리말 자리를 더블 클릭하면 이력에 남기지 않고 첫 문단에 머리말 개체를 만든다.
  // 앞서 한 입력을 되돌려도 그 머리말은 남아야 한다.
  await loadApp(page);
  await openDocument(page, 'tests/fixtures/kli-tail-pagination/extracted.hwp');
  const header = () => page.evaluate(() => JSON.parse(window.__wasm.getHeaderFooter(0, true, 0)).exists);
  assert(!(await header()), '머리말이 없는 문서다');
  await moveCursorTo(page, 0, 0, 0);
  const length = await page.evaluate(() => window.__wasm.getParagraphLength(0, 0));
  await page.evaluate(() => window.__inputHandler.focus());
  await page.keyboard.type('a');
  await wait(500);
  await page.evaluate(() => window.__wasm.createHeaderFooter(0, true, 0));
  await shortcut(page, 'KeyZ');
  assert(await page.evaluate(() => window.__wasm.getParagraphLength(0, 0)) === length, '넣은 글자를 되돌렸다');
  assert(await header(), '입력 뒤에 만든 머리말은 입력을 되돌려도 남는다');
  assert(changed > 0, `입력으로 쪽수가 바뀌는 문서가 있어야 검사가 뜻이 있다 (${changed}개)`);
}, { skipLoadApp: true });

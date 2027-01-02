/**
 * E2E 테스트: #11328 각주·미주를 넣고 닫은 뒤 이어 친 글자는 번호 뒤에 들어간다
 *
 * 커서의 charOffset 은 각주 번호도 한 칸으로 세고, insertFootnote/insertEndnote 는
 * 번호를 세지 않는 글자 자리를 받는다. 실제 명령과 키 입력으로 두 좌표의 변환을 함께 확인한다.
 */
import { runTest, createNewDocument, typeText, assert, setTestCase, screenshot } from './helpers.mjs';

const settle = (page) => page.evaluate(() => new Promise(r => setTimeout(r, 200)));

/** 본문을 번호까지 한 줄로 읽는다. 예: `ab[1]Xc` */
async function readBody(page) {
  return await page.evaluate(() => {
    const wasm = window.__wasm;
    const chars = [...wasm.getTextRange(0, 0, 0, wasm.getParagraphLength(0, 0))];
    const notes = wasm.getControlTextPositions(0, 0)
      .map((offset, controlIdx) => {
        try { return { offset, number: wasm.getFootnoteInfo(0, 0, controlIdx).number }; }
        catch { return null; }
      })
      .filter(note => note?.number !== undefined);
    let out = '';
    for (let i = 0; i <= chars.length; i++) {
      for (const note of notes) if (note.offset === i) out += `[${note.number}]`;
      out += chars[i] ?? '';
    }
    return out;
  });
}

async function startWithText(page, text) {
  await createNewDocument(page);
  await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.active = true;
    ih.focus?.();
  });
  await typeText(page, text);
}

async function press(page, key, count = 1) {
  for (let i = 0; i < count; i++) await page.keyboard.press(key);
  await settle(page);
}

/** 메뉴와 같은 명령으로 노트를 넣고 내용을 친 뒤 닫는다. */
async function insertAndCloseNote(page, kind) {
  await page.evaluate((id) => window.__inputHandler.dispatcher.dispatch(id), `insert:${kind}`);
  await settle(page);
  await typeText(page, 'note');
  await page.evaluate(() => window.__inputHandler.dispatcher.dispatch('insert:note-close'));
  await settle(page);
}

async function expectBody(page, expected, message) {
  const actual = await readBody(page);
  assert(actual === expected, `${message}: ${actual} = ${expected}`);
}

async function undo(page) {
  await page.keyboard.down('Control');
  await page.keyboard.press('KeyZ');
  await page.keyboard.up('Control');
  await settle(page);
}

runTest('#11328 각주·미주를 닫은 뒤 커서 자리', async ({ page }) => {
  for (const kind of ['footnote', 'endnote']) {
    setTestCase(`${kind}: 닫고 이어 치기`);
    await startWithText(page, 'abc');
    await press(page, 'ArrowLeft');
    await insertAndCloseNote(page, kind);
    await typeText(page, 'X');
    await expectBody(page, 'ab[1]Xc', '번호 뒤에 입력');
    await screenshot(page, `note-caret-${kind}`);
    await undo(page);
    await expectBody(page, 'ab[1]c', '입력 되돌리기');
    // 노트 안에 친 글자의 이력을 지나 노트 삽입까지 되돌린다.
    for (let i = 0; i < 5 && (await readBody(page)) !== 'abc'; i++) await undo(page);
    await expectBody(page, 'abc', '노트 삽입 되돌리기');
    await typeText(page, 'Y');
    await expectBody(page, 'abYc', '되돌린 뒤 커서는 삽입 전 자리');

    setTestCase(`${kind}: 잇달아 넣기`);
    await startWithText(page, 'abc');
    await press(page, 'ArrowLeft');
    await insertAndCloseNote(page, kind);
    await insertAndCloseNote(page, kind);
    await typeText(page, 'X');
    await expectBody(page, 'ab[1][2]Xc', '두 번호 뒤에 입력');

    setTestCase(`${kind}: 번호 뒤쪽 글자 사이에 넣기`);
    await startWithText(page, 'abcd');
    await press(page, 'ArrowLeft', 3);
    await insertAndCloseNote(page, kind);
    await typeText(page, 'X');
    await press(page, 'ArrowRight');
    await insertAndCloseNote(page, kind);
    await typeText(page, 'Y');
    await expectBody(page, 'a[1]Xb[2]Ycd', '둘째 노트가 커서 자리에 들어감');

    // 엔진은 같은 글자 자리의 기존 번호 뒤에 새 번호를 둔다. 커서는 실제로 놓인 번호를 따라간다.
    setTestCase(`${kind}: 기존 번호 바로 앞에서 넣기`);
    await startWithText(page, 'abc');
    await press(page, 'ArrowLeft');
    await insertAndCloseNote(page, kind);
    await page.evaluate(() => window.__inputHandler.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 2 }));
    await insertAndCloseNote(page, kind);
    await typeText(page, 'X');
    await expectBody(page, 'ab[1][2]Xc', '새 번호 뒤에 입력');
  }
});

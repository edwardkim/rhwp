import assert from 'node:assert/strict';
import { createNewDocument, moveCursorTo, runTest } from './helpers.mjs';

// #10435 한컴 2024 자동화(ParagraphShapeIndentAtCaret)로 잰 결과와 같은지 본다.
// 첫 줄은 제자리에 두고 나머지 줄을 커서 아래에서 시작한다. 첫 줄 들여쓰기는
// 왼쪽 여백으로 옮기고, 커서가 첫 줄 시작보다 왼쪽이면 문단을 바꾸지 않는다.
const TEXT = '1. ' + '가나다라마바사 아자차카타파하 '.repeat(6) + '끝.';
const BODY = 0xffffffff;

async function chord(page, modifier, key) {
  await page.keyboard.down(modifier);
  try { await page.keyboard.press(key); } finally { await page.keyboard.up(modifier); }
}

async function paragraph(page, shape) {
  await createNewDocument(page);
  await page.evaluate(async ({ text, shape }) => {
    const d = window.__wasm.doc;
    d.insertText(0, 0, 0, text);
    d.applyParaFormat(0, 0, JSON.stringify(shape));
    await window.__canvasView.loadDocument();
  }, { text: TEXT, shape });
}

/** 첫 두 줄의 시작 x와 커서 x (쪽 좌표, 배율 1). */
async function geometry(page) {
  return page.evaluate((body) => {
    const d = window.__wasm.doc;
    const line = i => JSON.parse(d.getCursorRectOnLine(0, 0, i, false, body, 0, 0, 0)).x;
    return { first: line(0), second: line(1), caret: window.__inputHandler.cursor.getRect().x };
  }, BODY);
}

// 현재 문서와 HWP·HWPX로 두 번씩 저장해 다시 연 문서에서 저장값과 본문을 읽는다.
async function saved(page) {
  return page.evaluate(() => {
    const live = window.__wasm.doc;
    const read = doc => {
      const { Indentation, LeftMargin } = JSON.parse(doc.getParaShapeSet(0, 0));
      return [Indentation, LeftMargin, doc.getTextRange(0, 0, 0, 200)];
    };
    const rows = [read(live)];
    for (const method of ['exportHwp', 'exportHwpx']) {
      const first = new live.constructor(live[method]());
      try {
        rows.push(read(first));
        const second = new live.constructor(first[method]());
        try { rows.push(read(second)); } finally { second.free(); }
      } finally { first.free(); }
    }
    return rows;
  });
}

async function expectSaved(page, indentation, leftMargin) {
  for (const row of await saved(page)) assert.deepEqual(row, [indentation, leftMargin, TEXT]);
}

async function shiftTabAt(page, charOffset) {
  await moveCursorTo(page, 0, 0, charOffset);
  await page.evaluate(() => window.__inputHandler.focus());
  const before = await geometry(page);
  await chord(page, 'Shift', 'Tab');
  const after = await geometry(page);
  console.log(JSON.stringify({ before, after, saved: (await saved(page))[0] }));
  return { before, after };
}

const hanging = caretDistance => -2 * Math.round(caretDistance * 75);

await runTest('Shift+Tab 내어쓰기: 들여쓴 첫 줄을 제자리에 두고 나머지 줄을 커서 아래에', async ({ page }) => {
  // 들여쓰기 10pt → 왼쪽 여백 10pt + 내어쓰기
  await paragraph(page, { marginLeft: 0, indent: 2000 });
  let { before, after } = await shiftTabAt(page, 3);
  await expectSaved(page, hanging(before.caret - before.first), 2000);
  assert.ok(Math.abs(after.first - before.first) <= 0.5, '첫 줄 시작이 그대로');
  assert.ok(Math.abs(after.second - before.caret) <= 0.5, '둘째 줄이 커서 자리에서 시작');
  await page.evaluate(() => window.__inputHandler.focus());
  await chord(page, 'Control', 'KeyZ');
  await expectSaved(page, 2000, 0);
  await chord(page, 'Control', 'KeyY');
  await expectSaved(page, hanging(before.caret - before.first), 2000);

  // 왼쪽 여백 10pt + 들여쓰기 5pt → 왼쪽 여백 15pt (한컴: 3000)
  await paragraph(page, { marginLeft: 2000, indent: 1000 });
  ({ before, after } = await shiftTabAt(page, 3));
  await expectSaved(page, hanging(before.caret - before.first), 3000);
  assert.ok(Math.abs(after.first - before.first) <= 0.5);
  assert.ok(Math.abs(after.second - before.caret) <= 0.5);

  // 커서가 첫 줄 시작: 들여쓰기만 왼쪽 여백으로 옮긴다 (한컴: 2000 / 0)
  await paragraph(page, { marginLeft: 0, indent: 2000 });
  ({ before, after } = await shiftTabAt(page, 0));
  await expectSaved(page, 0, 2000);
  assert.ok(Math.abs(after.first - before.first) <= 0.5);

  // 글자 단위(CHAR) 들여쓰기도 보이는 길이만큼 왼쪽 여백으로 옮겨 첫 줄을 둔다
  await paragraph(page, { marginLeft: 0, indent: 401 }); // 1글자 (바탕글 10pt)
  ({ before, after } = await shiftTabAt(page, 3));
  const [indentation, leftMargin] = (await saved(page))[0];
  assert.equal(indentation, hanging(before.caret - before.first));
  assert.equal(leftMargin, 2000);
  assert.ok(Math.abs(after.first - before.first) <= 0.5);
  assert.ok(Math.abs(after.second - before.caret) <= 0.5);
});

await runTest('Shift+Tab 내어쓰기: 첫 줄 시작보다 왼쪽인 커서는 문단을 바꾸지 않는다', async ({ page }) => {
  await paragraph(page, { marginLeft: 0, indent: 2000 });
  // 둘째 줄 맨 앞 (첫 줄은 10pt 들여써 있어 그보다 오른쪽에서 시작)
  const secondLineStart = await page.evaluate(() => {
    const d = window.__wasm.doc;
    for (let o = 1; o < 200; o++) {
      if (JSON.parse(d.getLineInfo(0, 0, o)).lineIndex === 1) return o;
    }
    throw new Error('둘째 줄이 없다');
  });
  await moveCursorTo(page, 0, 0, secondLineStart + 1);
  await page.evaluate(() => window.__inputHandler.focus());
  await page.keyboard.press('Home');
  const before = await geometry(page);
  assert.ok(before.caret < before.first, '커서가 첫 줄 시작보다 왼쪽');
  await chord(page, 'Shift', 'Tab');
  const after = await geometry(page);
  console.log(JSON.stringify({ before, after, saved: (await saved(page))[0] }));
  await expectSaved(page, 2000, 0);
  assert.ok(Math.abs(after.first - before.first) <= 0.5);

  // 대조: 들여쓰기가 없는 문단의 둘째 줄 커서는 그 자리로 내어쓴다 (한컴과 같음)
  await paragraph(page, { marginLeft: 0, indent: 0 });
  await moveCursorTo(page, 0, 0, secondLineStart + 1);
  await page.evaluate(() => window.__inputHandler.focus());
  const plain = await geometry(page);
  await chord(page, 'Shift', 'Tab');
  await expectSaved(page, hanging(plain.caret - plain.first), 0);
});

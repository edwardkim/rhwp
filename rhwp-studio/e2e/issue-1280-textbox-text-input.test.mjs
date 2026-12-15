/**
 * E2E 회귀: #1280 — rhwp-studio가 삽입한 글상자가 text_box 없는 Rectangle로 생성되어
 * 커서 진입·타이핑·붙여넣기가 모두 실패하던 결함.
 *
 * 핵심: 반드시 `enterTextboxPlacementMode()` + 마우스 드래그(=실제 프런트 삽입 경로)로
 * 글상자를 만든다. WASM `createShapeControl`을 직접 호출하면 프런트 버그(shapePlacementType)를
 * 우회하므로 이 회귀를 잡지 못한다.
 *
 * 검증 단계:
 *   1. enterTextboxPlacementMode() 직후 shapePlacementType === 'textbox' (정확한 회귀 가드)
 *   2. 마우스 드래그 → finishTextboxPlacement → 새 글상자 안 편집 커서 (#10353)
 *   3. 재클릭 없이 친 글자가 새 글상자에만 들어감 (수정 전엔 "글상자 없음"으로 실패)
 *   4. 이전 개체 선택이 남은 채 새 글상자를 그려도 Backspace·Delete가 이전 개체를 지우지 않음
 *   5. 같은 경우의 한글 조합 입력 뒤 Backspace도 새 글상자에만 작용
 *
 * 실행:
 *   cd rhwp-studio
 *   npx vite --host 0.0.0.0 --port 7700 &
 *   # Windows: CHROME_PATH 지정 후 headless
 *   CHROME_PATH="C:\Program Files\Google\Chrome\Application\chrome.exe" \
 *     node e2e/issue-1280-textbox-text-input.test.mjs --mode=headless
 */
import { runTest, createNewDocument, screenshot, assert } from './helpers.mjs';

runTest('#1280: 삽입한 글상자에 커서 진입·텍스트 입력', async ({ page }) => {
  await createNewDocument(page);

  // (1) 글상자 배치 모드 진입 직후 shapePlacementType 검증.
  //     수정 전: 'rectangle' (버그) → 이 단언에서 즉시 실패. 수정 후: 'textbox'.
  const placementType = await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.enterTextboxPlacementMode();
    return ih.shapePlacementType;
  });
  assert(
    placementType === 'textbox',
    `글상자 배치 모드의 shapePlacementType === 'textbox' (실제 '${placementType}') — #1280 핵심 회귀`,
  );

  // (2) 편집 영역 캔버스에서 마우스 드래그 → 실제 finishTextboxPlacement 경로 구동.
  //     [#10353] 그린 글상자는 곧바로 글상자 편집으로 들어가므로, 새 글상자는 개체 선택이
  //     아니라 편집 커서(sectionIndex·parentParaIndex·controlIndex)로 찾는다.
  const canvas = await page.$('#scroll-container canvas');
  const box = await canvas.boundingBox();
  if (!box) throw new Error('캔버스 boundingBox가 null입니다');
  const first = await drawTextbox(page, box, 120, 300);
  await screenshot(page, 'issue-1280-01-textbox-created');
  assert(first.editing && !first.selected, `그린 글상자 안에서 바로 편집 (${JSON.stringify(first)})`);

  // (3) 재클릭 없이 친 글자가 새 글상자에만 들어간다 — 글상자에 text_box가 있다는 증거이기도
  //     하다(#1280 수정 전엔 "텍스트 박스가 없습니다"로 실패).
  await page.keyboard.type('ABC');
  await settle(page);
  assert((await boxText(page, first)).includes('ABC'), `친 글자가 새 글상자에 들어감 (readBack="${await boxText(page, first)}")`);
  assert(!(await bodyText(page)).includes('ABC'), `친 글자가 본문에는 들어가지 않음 (body="${await bodyText(page)}")`);
  await screenshot(page, 'issue-1280-02-text-inserted');

  // (4) [#10353 리뷰] 이전 개체 선택이 남은 채 새 글상자를 그리면 Backspace·Delete가 이전
  //     개체를 지우던 결함. Esc로 첫 글상자를 개체 선택 → 둘째를 그림 → Backspace, Delete.
  await page.keyboard.press('Escape');
  await settle(page);
  assert(await page.evaluate(() => window.__inputHandler.cursor.isInPictureObjectSelection()), 'Esc로 첫 글상자가 개체 선택됨');
  const second = await drawTextbox(page, box, 340, 440);
  assert(second.editing && !second.selected, `둘째 글상자 안에서 바로 편집, 이전 개체 선택 해제 (${JSON.stringify(second)})`);
  for (const key of ['Backspace', 'Delete']) {
    await page.keyboard.press(key);
    await settle(page);
    const texts = await textboxTexts(page);
    assert(texts.length === 2 && texts.includes('ABC'), `${key} 뒤에도 두 글상자와 첫째의 ABC 유지 (${JSON.stringify(texts)})`);
  }

  // (5) 같은 경우에 한글 조합 입력 뒤 Backspace: 첫째는 ABC, 새 글상자는 '가나'.
  await page.keyboard.press('Escape');
  await settle(page);
  const third = await drawTextbox(page, box, 460, 560);
  assert(third.editing && !third.selected, `셋째 글상자 안에서 바로 편집 (${JSON.stringify(third)})`);
  const cdp = await page.createCDPSession();
  try {
    for (const syllable of ['가', '나', '다']) {
      await cdp.send('Input.imeSetComposition', { text: syllable, selectionStart: 1, selectionEnd: 1 });
      await cdp.send('Input.insertText', { text: syllable });
    }
  } finally {
    await cdp.detach();
  }
  await page.keyboard.press('Backspace');
  await settle(page);
  const texts = await textboxTexts(page);
  assert(texts.length === 3 && texts.includes('ABC') && texts.includes('가나'), `조합 입력·Backspace 뒤 첫째 ABC, 새 글상자 '가나' (${JSON.stringify(texts)})`);
  await screenshot(page, 'issue-1280-03-consecutive-textboxes');
});

const settle = (page) => page.evaluate(() => new Promise((r) => setTimeout(r, 300)));

/** 배치 모드 + 마우스 드래그로 글상자를 그리고, 그 뒤 편집 커서·개체 선택 상태를 돌려준다. */
async function drawTextbox(page, box, top, bottom) {
  await page.evaluate(() => window.__inputHandler.enterTextboxPlacementMode());
  const x1 = box.x + 150;
  const x2 = box.x + 420;
  await page.mouse.move(x1, box.y + top);
  await page.mouse.down();
  await page.mouse.move((x1 + x2) / 2, box.y + (top + bottom) / 2);
  await page.mouse.move(x2, box.y + bottom);
  await page.mouse.up();
  await page.evaluate(() => new Promise((r) => setTimeout(r, 400)));
  return page.evaluate(() => {
    const ih = window.__inputHandler;
    const pos = ih.cursor.getPosition();
    return {
      editing: pos.isTextBox === true,
      selected: ih.cursor.isInPictureObjectSelection(),
      sec: pos.sectionIndex,
      para: pos.parentParaIndex,
      ctrl: pos.controlIndex,
    };
  });
}

/** 글상자 하나의 첫 문단 글자(글상자=단일 셀 경로). */
const boxText = (page, { sec, para, ctrl }) => page.evaluate(
  ({ sec, para, ctrl }) => {
    const path = JSON.stringify([{ controlIndex: ctrl, cellIndex: 0, cellParaIndex: 0 }]);
    return window.__wasm.getTextInCellByPath(sec, para, path, 0, 50);
  },
  { sec, para, ctrl },
);

/** 본문 첫 문단의 글자. */
const bodyText = (page) => page.evaluate(() => window.__wasm.getTextRange(0, 0, 0, window.__wasm.getParagraphLength(0, 0)));

/** 쪽에 놓인 글상자(shape)마다의 글자 — 컨트롤 순서가 바뀌어도 글자로 견준다. */
const textboxTexts = (page) => page.evaluate(() => {
  const seen = new Map();
  for (let p = 0; p < window.__wasm.pageCount; p++) {
    let layout;
    try { layout = window.__wasm.getPageControlLayout(p); } catch { continue; }
    for (const c of layout.controls || []) {
      if (c.type !== 'shape') continue;
      const key = `${c.secIdx}:${c.paraIdx}:${c.controlIdx}`;
      if (seen.has(key)) continue;
      const path = JSON.stringify([{ controlIndex: c.controlIdx, cellIndex: 0, cellParaIndex: 0 }]);
      let text = null;
      try { text = window.__wasm.getTextInCellByPath(c.secIdx, c.paraIdx, path, 0, 50); } catch { /* 글상자 아님 */ }
      seen.set(key, text);
    }
  }
  return [...seen.values()].filter((t) => t !== null);
});

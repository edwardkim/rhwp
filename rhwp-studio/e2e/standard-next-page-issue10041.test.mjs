// 관계형 회귀 — 실제 보고서에서 입력과 Backspace 뒤 보이는 두 쪽과 캐럿이 현재 본문을 따라 갱신된다.
// 원본과 Chrome의 쪽별 픽셀 대조는 mydocs/report/task_m100_10041_report.md에 기록한다.
import assert from 'node:assert/strict';
import { loadApp, openSampleInStandardEditor, runTest } from './helpers.mjs';

const sample = 'issue9833/agri_vocational_education_report.hwp';
const target = { sectionIndex: 3, paragraphIndex: 44, charOffset: 128 };
const first = 21;
const next = first + 1;

await runTest('#10041 — 농업직업교육 보고서 쪽 경계의 입력과 Backspace', async ({ page }) => {
  await page.setViewport({ width: 1440, height: 970 });
  await page.setBypassServiceWorker(true);
  await loadApp(page, '?layout=standard&renderBackend=canvas2d');
  await openSampleInStandardEditor(page, sample);
  await page.evaluate(({ first, target }) => {
    const view = window.__canvasView;
    const caret = window.__wasm.getCursorRect(target.sectionIndex, target.paragraphIndex, target.charOffset);
    if (caret.pageIndex !== first) throw new Error('재현 위치가 보고서의 물리 22쪽에 없습니다.');
    view.viewportManager.setScrollTop(view.virtualScroll.getPageOffset(first) + caret.y - 210);
  }, { first, target });
  await page.waitForFunction((first, next) => [first, next].every(index =>
    window.__canvasView.canvasPool.getCanvas(index)?.dataset.rhwpRenderedZoom), { timeout: 30000 }, first, next);

  const point = await page.evaluate(({ first, next, target }) => {
    const view = window.__canvasView;
    const wasm = window.__wasm;
    const canvas = view.canvasPool.getCanvas(first);
    const bounds = canvas.getBoundingClientRect();
    const nextBounds = view.canvasPool.getCanvas(next).getBoundingClientRect();
    const zoom = bounds.width / wasm.getPageInfo(first).width;
    const caret = wasm.getCursorRect(target.sectionIndex, target.paragraphIndex, target.charOffset);
    const viewport = document.querySelector('#scroll-container').getBoundingClientRect();
    if (bounds.top + caret.y * zoom < viewport.top || nextBounds.top + 255 * zoom > viewport.bottom) {
      throw new Error('앞 쪽 끝과 다음 쪽 첫 본문이 한 화면에 보여야 합니다.');
    }
    return { x: bounds.left + caret.x * zoom + 0.2, y: bounds.top + (caret.y + caret.height / 2) * zoom };
  }, { first, next, target });
  await page.mouse.click(point.x, point.y);
  const position = await page.evaluate(() => window.__inputHandler.cursor.getPosition());
  assert.equal(position.sectionIndex, target.sectionIndex);
  assert.equal(position.paragraphIndex, target.paragraphIndex);
  assert.equal(position.charOffset, target.charOffset);
  // 쪽을 이동하면서 처음 사용하는 글꼴도 준비된 상태에서 픽셀을 비교한다.
  await page.waitForFunction(() => document.fonts.status === 'loaded' && !window.__canvasView.rendererSelectionPending,
    { timeout: 30000 });

  await page.evaluate(({ first, next, target }) => {
    const { doc } = window.__wasm;
    const runs = index => JSON.parse(doc.getPageTextLayout(index)).runs.filter(run =>
      run.secIdx === target.sectionIndex && run.paraIdx === target.paragraphIndex && run.parentParaIdx === undefined);
    window.agriPageBoundary = {
      text: () => ({ tail: runs(first).at(-1)?.text, head: runs(next)[0]?.text }),
      pixels: () => {
        const source = window.__canvasView.canvasPool.getCanvas(next);
        if (!source?.dataset.rhwpRenderedZoom) return null;
        const pageInfo = window.__wasm.getPageInfo(next);
        const scaleX = source.width / pageInfo.width;
        const scaleY = source.height / pageInfo.height;
        const crop = document.createElement('canvas');
        crop.width = 520;
        crop.height = 85;
        crop.getContext('2d').drawImage(source, 145 * scaleX, 170 * scaleY, 520 * scaleX, 85 * scaleY,
          0, 0, crop.width, crop.height);
        return crop.toDataURL();
      },
    };
  }, { first, next, target });
  const original = await page.evaluate(() => ({
    ...window.agriPageBoundary.text(), pixels: window.agriPageBoundary.pixels(),
  }));
  assert.match(original.tail, /목적으로 함\. 이$/);
  assert.match(original.head, /^를 위해 농고부터/);
  assert.ok(original.pixels);

  async function assertCaret(pageIndex, charOffset) {
    const placement = await page.evaluate(({ pageIndex, target, first, next }) => {
      const { __wasm: wasm, __canvasView: view, __inputHandler: input } = window;
      const position = input.cursor.getPosition();
      const expected = wasm.getCursorRect(target.sectionIndex, target.paragraphIndex, position.charOffset);
      const canvas = view.canvasPool.getCanvas(pageIndex).getBoundingClientRect();
      const zoom = view.viewportManager.getZoom();
      const composition = document.querySelector('#scroll-content .caret-composition');
      const composing = composition.style.display === 'block';
      const marker = (composing ? composition : document.querySelector('#scroll-content .caret')).getBoundingClientRect();
      const viewport = document.querySelector('#scroll-container').getBoundingClientRect();
      return {
        position,
        page: input.cursor.getRect()?.pageIndex,
        layoutPage: expected.pageIndex,
        visible: marker.height > 0 && marker.top >= viewport.top && marker.bottom <= viewport.bottom
          && [first, next].every(index => view.currentVisiblePages.includes(index)),
        dx: (composing ? marker.right : marker.left) - (canvas.left + expected.x * zoom),
        dy: marker.top - (canvas.top + expected.y * zoom),
      };
    }, { pageIndex, target, first, next });
    assert.equal(placement.position.sectionIndex, target.sectionIndex);
    assert.equal(placement.position.paragraphIndex, target.paragraphIndex);
    assert.equal(placement.position.charOffset, charOffset);
    assert.equal(placement.layoutPage, pageIndex);
    assert.equal(placement.page, pageIndex, '캐럿의 쪽이 현재 조판 결과를 따라야 합니다.');
    assert.ok(placement.visible && Math.abs(placement.dx) <= 2 && Math.abs(placement.dy) <= 2,
      `표시된 캐럿이 현재 입력 위치에 있어야 합니다 (${JSON.stringify(placement)})`);
  }

  await assertCaret(first, target.charOffset);
  const client = await page.createCDPSession();
  const waitForNextLine = (phase, text, previousPixels) => page.waitForFunction((expected, pixels) => {
    const actual = window.agriPageBoundary.pixels();
    return actual && actual !== pixels && window.agriPageBoundary.text().head?.startsWith(expected);
  }, { timeout: 5000 }, text, previousPixels).catch(async cause => {
    const current = await page.evaluate(pixels => ({
      ...window.agriPageBoundary.text(), changed: window.agriPageBoundary.pixels() !== pixels,
    }), previousPixels);
    throw new Error(`${phase} 뒤 물리 23쪽의 첫 줄이 갱신되지 않았습니다 (${JSON.stringify(current)})`, { cause });
  });
  try {
    const ime = process.argv.includes('--ime');
    if (ime) {
      await client.send('Input.imeSetComposition', { text: '가', selectionStart: 1, selectionEnd: 1 });
      await waitForNextLine('첫 글자 조합', '이를 위해', original.pixels);
      await assertCaret(first, target.charOffset + 1);
    }
    await client.send('Input.insertText', { text: '가' });
    await waitForNextLine('첫 글자 확정', '이를 위해', original.pixels);
    assert.match(await page.evaluate(() => window.agriPageBoundary.text().tail), /목적으로 함\. 가$/);
    await assertCaret(first, target.charOffset + 1);
    const firstEditPixels = await page.evaluate(() => window.agriPageBoundary.pixels());

    if (ime) {
      await client.send('Input.imeSetComposition', { text: '나', selectionStart: 1, selectionEnd: 1 });
      await waitForNextLine('둘째 글자 조합', '나이를 위해', firstEditPixels);
      await assertCaret(next, target.charOffset + 2);
    }
    await client.send('Input.insertText', { text: '나' });
    await waitForNextLine('둘째 글자 확정', '나이를 위해', firstEditPixels);
    await assertCaret(next, target.charOffset + 2);
    const secondEditPixels = await page.evaluate(() => window.agriPageBoundary.pixels());

    await page.keyboard.press('Backspace');
    await waitForNextLine('첫 Backspace', '이를 위해', secondEditPixels);
    await assertCaret(first, target.charOffset + 1);
    await page.keyboard.press('Backspace');
    await page.waitForFunction(({ head, pixels }) =>
      window.agriPageBoundary.pixels() === pixels && window.agriPageBoundary.text().head === head,
    { timeout: 5000 }, original).catch(cause => {
      throw new Error('Backspace 뒤 물리 23쪽의 화면이 원래 본문으로 돌아오지 않았습니다.', { cause });
    });
    assert.equal(await page.evaluate(() => window.agriPageBoundary.text().tail), original.tail);
    await assertCaret(first, target.charOffset);
  } finally {
    await client.detach();
  }
}, { skipLoadApp: true, isolatedContext: true });

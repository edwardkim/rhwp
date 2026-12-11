// 관계형 회귀 — 실제 보고서의 다음 쪽은 한 글자 입력과 Backspace 뒤 본문을 따라 갱신된다.
// 원본과 Chrome의 쪽별 픽셀 대조는 mydocs/report/task_m100_10041_report.md에 기록한다.
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { loadApp, runTest } from './helpers.mjs';

const filename = 'agri_vocational_education_report.hwp';
const source = fileURLToPath(new URL('../../samples/issue9833/' + filename, import.meta.url));
const target = { sectionIndex: 3, paragraphIndex: 44, charOffset: 128 };
const first = 21;
const next = first + 1;

await runTest('#10041 — 농업직업교육 보고서 쪽 경계의 입력과 Backspace', async ({ page }) => {
  await page.setViewport({ width: 1440, height: 970 });
  await loadApp(page, '?layout=standard&renderBackend=canvas2d');
  await page.evaluate(() => {
    window.agriViewLoaded = false;
    window.__eventBus.on('document-view-loaded', () => { window.agriViewLoaded = true; });
    window.agriFontPrompt = setInterval(() => {
      const proceed = [...document.querySelectorAll('button')].find(button =>
        button.offsetWidth && ['대체 글꼴로 보기', '그대로 보기'].includes(button.textContent.trim()));
      proceed?.click();
    }, 100);
  });
  await (await page.$('#file-input')).uploadFile(source);
  await page.waitForFunction(name => window.agriViewLoaded && window.__wasm.fileName === name, { timeout: 90000 }, filename);
  await page.evaluate(({ first, target }) => {
    clearInterval(window.agriFontPrompt);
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
    if (nextBounds.top + 255 * zoom > innerHeight) throw new Error('다음 쪽 첫 본문이 화면에 보여야 합니다.');
    return { x: bounds.left + caret.x * zoom + 0.2, y: bounds.top + (caret.y + caret.height / 2) * zoom };
  }, { first, next, target });
  await page.mouse.click(point.x, point.y);
  const position = await page.evaluate(() => window.__inputHandler.cursor.getPosition());
  assert.equal(position.sectionIndex, target.sectionIndex);
  assert.equal(position.paragraphIndex, target.paragraphIndex);
  assert.equal(position.charOffset, target.charOffset);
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

  const client = await page.createCDPSession();
  const waitForForward = phase => page.waitForFunction(pixels => {
    const actual = window.agriPageBoundary.pixels();
    return actual && actual !== pixels && window.agriPageBoundary.text().head?.startsWith('이를 위해');
  }, { timeout: 5000 }, original.pixels).catch(async cause => {
    const current = await page.evaluate(pixels => ({
      ...window.agriPageBoundary.text(), changed: window.agriPageBoundary.pixels() !== pixels,
    }), original.pixels);
    throw new Error(`${phase} 뒤 물리 23쪽에 이월된 글자가 표시되지 않았습니다 (${JSON.stringify(current)})`, { cause });
  });
  try {
    if (process.argv.includes('--ime')) {
      await client.send('Input.imeSetComposition', { text: '가', selectionStart: 1, selectionEnd: 1 });
      await waitForForward('조합');
    }
    await client.send('Input.insertText', { text: '가' });
    await waitForForward('확정');
    assert.match(await page.evaluate(() => window.agriPageBoundary.text().tail), /목적으로 함\. 가$/);

    await page.keyboard.press('Backspace');
    await page.waitForFunction(({ head, pixels }) =>
      window.agriPageBoundary.pixels() === pixels && window.agriPageBoundary.text().head === head,
    { timeout: 5000 }, original).catch(cause => {
      throw new Error('Backspace 뒤 물리 23쪽의 화면이 원래 본문으로 돌아오지 않았습니다.', { cause });
    });
    assert.equal(await page.evaluate(() => window.agriPageBoundary.text().tail), original.tail);
  } finally {
    await client.detach();
  }
}, { skipLoadApp: true });

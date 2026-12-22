import assert from 'node:assert/strict';
import { runTest, loadHwpFile } from './helpers.mjs';

await runTest('Issue #8263: picture preview does not mutate, drop commits once', async ({ page }) => {
  await loadHwpFile(page, '143E433F503322BD33.hwp');
  const result = await page.evaluate(async () => {
    const wasm = window.__wasm;
    const ih = window.__inputHandler;
    const frame = () => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const target = wasm.getPageControlLayout(0).controls.find(c => c.wrap === 'square');
    if (!target) throw new Error('Square picture missing');
    ih.cursor.enterPictureObjectSelectionDirect(0, target.paraIdx, target.controlIdx, 'image');
    ih.renderPictureObjectSelection();
    await frame();
    const ref = ih.cursor.getSelectedPictureRef();
    const offsets = source => {
      const p = source.getPictureProperties(ref.sec, ref.ppi, ref.ci);
      return [p.horzOffset, p.vertOffset];
    };
    const before = offsets(wasm);
    const calls = { properties: 0, changes: 0, connectors: 0 };
    const set = wasm.setPictureProperties.bind(wasm);
    const emit = ih.eventBus.emit.bind(ih.eventBus);
    const connect = wasm.updateConnectorsInSection.bind(wasm);
    wasm.setPictureProperties = (...args) => { calls.properties++; return set(...args); };
    ih.eventBus.emit = (name, ...args) => { if (name === 'document-changed') calls.changes++; return emit(name, ...args); };
    wasm.updateConnectorsInSection = (...args) => { calls.connectors++; return connect(...args); };
    const mouse = (type, x, y) => {
      const e = new MouseEvent(type, { button: 0, clientX: x, clientY: y, bubbles: true });
      Object.defineProperty(e, 'target', { value: ih.container, configurable: true });
      return e;
    };
    const point = b => {
      const rect = ih.container.querySelector('#scroll-content').getBoundingClientRect();
      return { x: rect.left + b.x + b.w / 2, y: rect.top + b.y + b.h / 2 };
    };
    const { x, y } = point(target);
    ih.onClickBound(mouse('mousedown', x, y));
    const previews = [];
    for (let dy = 12; dy <= 72; dy += 12) {
      ih.onMouseMoveBound(mouse('mousemove', x, y + dy));
      await frame();
      previews.push({ offsets: offsets(wasm), calls: { ...calls }, dragging: ih.isPictureMoveDragging });
    }
    // The mouseup is 6px beyond the last mousemove, including when no RAF ran for that point.
    ih.onMouseUpBound(mouse('mouseup', x, y + 78));
    await frame();
    const after = offsets(wasm);
    const dropCalls = { ...calls };
    ih.performUndo(); await frame(); const undone = offsets(wasm);
    ih.performRedo(); await frame(); const redone = offsets(wasm);
    const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
    const saves = [];
    for (const format of ['hwp', 'hwpx']) {
      let bytes = format === 'hwp' ? wasm.exportHwp() : wasm.exportHwpx();
      for (let cycle = 1; cycle <= 2; cycle++) {
        const opened = new WasmBridge();
        try {
          opened.loadDocument(bytes, `move.${format}`);
          saves.push({ format, cycle, offsets: offsets(opened) });
          bytes = format === 'hwp' ? opened.exportHwp() : opened.exportHwpx();
        } finally { opened.releaseDocument(); }
      }
    }
    return { before, previews, after, dropCalls, undone, redone, saves };
  });
  console.log(JSON.stringify(result));
  assert(result.previews.every(p => p.dragging));
  for (const preview of result.previews) {
    assert.deepEqual(preview.offsets, result.before);
    assert.deepEqual(preview.calls, { properties: 0, changes: 0, connectors: 0 });
  }
  assert.deepEqual(result.after, [result.before[0], result.before[1] + 78 * 75]);
  assert.deepEqual(result.dropCalls, { properties: 1, changes: 1, connectors: 1 });
  assert.deepEqual(result.undone, result.before);
  assert.deepEqual(result.redone, result.after);
  for (const saved of result.saves) assert.deepEqual(saved.offsets, result.after, `${saved.format} roundtrip ${saved.cycle}`);

  const beginDrag = () => page.evaluate(async () => {
    const wasm = window.__wasm;
    const ih = window.__inputHandler;
    const target = wasm.getPageControlLayout(0).controls.find(c => c.wrap === 'square');
    ih.cursor.enterPictureObjectSelectionDirect(0, target.paraIdx, target.controlIdx, 'image');
    ih.renderPictureObjectSelection();
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const rect = ih.container.querySelector('#scroll-content').getBoundingClientRect();
    const x = rect.left + target.x + target.w / 2;
    const y = rect.top + target.y + target.h / 2;
    const mouse = (type, yPos) => {
      const e = new MouseEvent(type, { button: 0, clientX: x, clientY: yPos, bubbles: true });
      Object.defineProperty(e, 'target', { value: ih.container, configurable: true });
      return e;
    };
    ih.onClickBound(mouse('mousedown', y));
    ih.onMouseMoveBound(mouse('mousemove', y + 24));
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    return { dragging: ih.isPictureMoveDragging, x, y: y + 24, para: target.paraIdx, control: target.controlIdx };
  });
  const release = pending => page.evaluate(({ x, y, para, control }) => {
    const ih = window.__inputHandler;
    const event = new MouseEvent('mouseup', { button: 0, clientX: x, clientY: y, bubbles: true });
    Object.defineProperty(event, 'target', { value: ih.container, configurable: true });
    ih.onMouseUpBound(event);
    const p = window.__wasm.getPictureProperties(0, para, control);
    return { dragging: ih.isPictureMoveDragging, state: ih.pictureMoveState, offsets: [p.horzOffset, p.vertOffset] };
  }, pending);

  const pending = await beginDrag();
  assert(pending.dragging);
  await page.keyboard.press('Escape');
  const canceled = await release(pending);
  assert.equal(canceled.dragging, false);
  assert.equal(canceled.state, null);
  assert.deepEqual(canceled.offsets, result.after);
  console.log(JSON.stringify({ canceled }));

  // 조합 종료보다 mouseup이 빠른 순서를 합성한다. 재전달된 Escape가 그림 선택까지 풀면 안 된다.
  const composing = await beginDrag();
  assert(composing.dragging);
  const immediate = await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.textarea.dispatchEvent(new KeyboardEvent('keydown', {
      key: 'Process', code: 'Escape', keyCode: 229, isComposing: true, bubbles: true, cancelable: true,
    }));
    return { dragging: ih.isPictureMoveDragging, pending: ih._pendingNavAfterIME };
  });
  const released = await release(composing);
  assert.deepEqual(released.offsets, result.after);
  assert.deepEqual(immediate, { dragging: false, pending: null });
  await page.keyboard.press('Escape');
  assert(await page.evaluate(() => window.__inputHandler.cursor.isInPictureObjectSelection()));
  await page.keyboard.press('Escape');
  assert.equal(await page.evaluate(() => window.__inputHandler.cursor.isInPictureObjectSelection()), false);
});

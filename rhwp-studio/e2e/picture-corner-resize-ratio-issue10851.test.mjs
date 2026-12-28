/**
 * E2E 테스트 (Issue #10851): 그림의 모서리 조절점을 끌면 가로·세로 비율이 유지된다.
 *
 * 한컴 도움말: 모서리 점은 비례 조절, 테두리 가운데 점은 그 방향으로만 조절.
 * 실제 마우스 입력으로 끌고, 확정된 개체 속성(HWPUNIT)으로 판정한다.
 */
import { runTest, createNewDocument, setTestCase, assert } from './helpers.mjs';

const W = 18000;
const H = 9000;
const X = 15000;
const Y = 15000;

await runTest('그림 모서리 조절점의 비율 유지 (#10851)', async ({ page }) => {
  await createNewDocument(page);
  const ref = await page.evaluate(async ({ W, H, X, Y }) => {
    const canvas = document.createElement('canvas');
    canvas.width = 400;
    canvas.height = 200;
    canvas.getContext('2d').fillRect(0, 0, 400, 200);
    const blob = await new Promise((resolve) => canvas.toBlob(resolve, 'image/png'));
    const bytes = new Uint8Array(await blob.arrayBuffer());
    const { paraIdx, controlIdx } = window.__wasm.insertPicture(0, 0, 0, '[]', bytes, W, H, 400, 200, 'png');
    window.__wasm.setPictureProperties(0, paraIdx, controlIdx, {
      treatAsChar: false, textWrap: 'InFrontOfText',
      horzRelTo: 'Paper', vertRelTo: 'Paper', horzOffset: X, vertOffset: Y,
    });
    return { paraIdx, controlIdx };
  }, { W, H, X, Y });

  const props = () => page.evaluate(({ paraIdx, controlIdx }) => {
    const p = window.__wasm.getPictureProperties(0, paraIdx, controlIdx);
    return { w: p.width, h: p.height, x: p.horzOffset, y: p.vertOffset };
  }, ref);

  /** 그림을 처음 상태로 되돌려 선택하고 조절점의 화면 좌표를 돌려준다. */
  const selectAndFindHandle = (dir, height) => page.evaluate(async ({ ref, dir, W, H, X, Y }) => {
    const { paraIdx, controlIdx } = ref;
    const ih = window.__inputHandler;
    window.__wasm.setPictureProperties(0, paraIdx, controlIdx, {
      width: W, height: H, horzOffset: X, vertOffset: Y,
    });
    window.__eventBus.emit('document-changed');
    await new Promise((resolve) => setTimeout(resolve, 150));
    ih.cursor.enterPictureObjectSelectionDirect(0, paraIdx, controlIdx, 'image');
    ih.renderPictureObjectSelection();
    const handle = ih.pictureObjectRenderer.handles.find((h) => h.dir === dir);
    const rect = ih.container.querySelector('#scroll-content').getBoundingClientRect();
    return { x: rect.left + handle.cx, y: rect.top + handle.cy, zoom: ih.viewportManager.getZoom() };
  }, { ref, dir, W, H: height, X, Y });

  /** dx·dy 는 100% 배율 기준 px. 끄는 도중과 놓은 뒤의 속성을 함께 돌려준다. */
  const drag = async (dir, dx, dy, { key, height = H } = {}) => {
    const h = await selectAndFindHandle(dir, height);
    const before = await props();
    await page.mouse.move(h.x, h.y);
    if (key) await page.keyboard.down(key);
    await page.mouse.down();
    await page.mouse.move(h.x + dx * h.zoom, h.y + dy * h.zoom, { steps: 6 });
    const nextFrame = () => page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
    // 편집기는 한 프레임의 첫 이동만 쓰므로, 끝점은 다음 프레임에 한 번 더 보낸다.
    await nextFrame();
    await page.mouse.move(h.x + dx * h.zoom + 1, h.y + dy * h.zoom);
    await nextFrame();
    await page.mouse.move(h.x + dx * h.zoom, h.y + dy * h.zoom);
    await nextFrame();
    const live = await props();
    await page.mouse.up();
    if (key) await page.keyboard.up(key);
    return { before, live, after: await props() };
  };

  const near = (a, b, tolerance = 150) => Math.abs(a - b) <= tolerance;
  const keepsRatio = (p) => Math.abs(p.w / p.h - W / H) < 0.03;
  const show = (r) => `${r.before.w}×${r.before.h} → ${r.after.w}×${r.after.h} @${r.after.x},${r.after.y}`;

  for (const [dir, sx, sy] of [['se', -1, 0], ['ne', -1, 0], ['sw', 1, 0], ['nw', 1, 0], ['se', 0, 1], ['nw', 0, -1]]) {
    setTestCase(`모서리 ${dir} 끌기 (${sx}, ${sy})`);
    const r = await drag(dir, sx * 80, sy * 80);
    assert(!near(r.after.w, W) && keepsRatio(r.after), `비율 유지: ${show(r)}`);
    assert(near(r.live.w, r.after.w, 2) && near(r.live.h, r.after.h, 2), '끄는 도중과 놓은 뒤의 크기가 같음');
    const fixedX = dir.includes('e') ? near(r.after.x, X) : near(r.after.x + r.after.w, X + W);
    const fixedY = dir.includes('s') ? near(r.after.y, Y) : near(r.after.y + r.after.h, Y + H);
    assert(fixedX && fixedY, `마주 보는 모서리 고정: ${show(r)}`);
  }

  for (const key of ['Shift', 'Control', 'Alt', 'Meta']) {
    setTestCase(`${key} 를 누르고 모서리 끌기`);
    const r = await drag('se', -80, 0, { key });
    assert(!near(r.after.w, W) && keepsRatio(r.after), `${key} 비율 유지: ${show(r)}`);
    // macOS의 Ctrl+클릭은 문맥 메뉴도 열어 다음 조절점을 가린다.
    if (await page.$('.context-menu')) await page.keyboard.press('Escape');
  }

  setTestCase('가운데 조절점은 한 방향만');
  const e = await drag('e', -60, 40);
  assert(near(e.after.w, W - 60 * 75) && near(e.after.h, H), `e 는 너비만: ${show(e)}`);
  const s = await drag('s', -60, 40);
  assert(near(s.after.w, W) && near(s.after.h, H + 40 * 75), `s 는 높이만: ${show(s)}`);

  setTestCase('마주 보는 모서리를 넘겨 끌기');
  const crossed = await drag('se', -360, -180);
  assert(near(crossed.after.w, W / 2) && keepsRatio(crossed.after), `비율을 유지한 채 넘어감: ${show(crossed)}`);
  assert(near(crossed.after.x + crossed.after.w, X) && near(crossed.after.y + crossed.after.h, Y),
    `마주 보는 모서리 고정: ${show(crossed)}`);

  setTestCase('마주 보는 모서리까지 줄이기');
  const tiny = await drag('se', -240, -120);
  assert(tiny.after.w === 566 && tiny.after.h === 283, `최소 크기에서도 비율 유지: ${show(tiny)}`);
  // 240×53px는 대각선 길이의 반올림 오차로 배율이 아주 작은 음수가 될 수 있다.
  const onPivot = await drag('se', -240, -53, { height: 53 * 75 });
  assert(onPivot.after.h === 283 && near(onPivot.after.x, X, 2) && near(onPivot.after.y, Y, 2),
    `정확히 닿았을 때는 원래 방향 유지: ${show(onPivot)}`);

  setTestCase('마주 보는 모서리를 조금 넘겨 최소 크기로 줄이기');
  const nearCrossed = await drag('se', -244, -122);
  assert(nearCrossed.after.w === 566 && nearCrossed.after.h === 283, `최소 크기와 비율 유지: ${show(nearCrossed)}`);
  for (const p of [nearCrossed.live, nearCrossed.after]) {
    assert(near(p.x + p.w, X, 2) && near(p.y + p.h, Y, 2),
      `넘어간 쪽에서 마주 보는 모서리 고정: ${JSON.stringify(p)}`);
  }

  setTestCase('최소 크기보다 얇은 그림도 모서리로 줄어듦');
  const thin = await drag('se', -120, 0, { height: 150 });
  assert(near(thin.after.w, W / 2, 400), `구분선처럼 얇은 그림의 너비: ${show(thin)}`);

  setTestCase('실행 취소');
  const u = await drag('se', -80, 0);
  assert(!near(u.after.w, W), `되돌릴 끌기가 실제로 적용됨: ${show(u)}`);
  await page.evaluate(() => window.__inputHandler.handleUndo());
  const undone = await props();
  assert(JSON.stringify(undone) === JSON.stringify(u.before), `끌기 전으로 복원: ${JSON.stringify(undone)}`);
});

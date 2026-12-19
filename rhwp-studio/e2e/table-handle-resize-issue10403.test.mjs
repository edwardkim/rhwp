// 관계형: 표 개체 손잡이를 실제 포인터로 끈 뒤 표·칸 크기의 늘고 줄어듦과 Undo 복원만 검사한다.
// 주석 갱신: 2026-12-18T21:02:16+09:00 (새 파일).
// 시각 측정 없음: 화면 좌표·px 영역을 고정하지 않는다. 엔진 크기 값은 tests/cases/issue_10403_table_handle_scale.rs 가 한/글 2022 실측으로 검사한다.
/** #10403: 표 개체 선택 → 오른쪽 아래 손잡이 끌기 → scaleTableByPath → Undo, Esc 취소. */
import { runTest, screenshot } from './helpers.mjs';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const fixture = path.join(root, 'tests/fixtures/issue_10403/table_handle_A.hwpx');
const settle = page => page.evaluate(() => new Promise(resolve =>
  requestAnimationFrame(() => requestAnimationFrame(resolve))));

runTest('#10403 표 손잡이 끌기 크기 조절', async ({ page }) => {
  const bytes = Array.from(readFileSync(fixture));
  const ppi = await page.evaluate(async bytes => {
    window.__wasm.loadDocument(new Uint8Array(bytes), 'table_handle_A.hwpx');
    await window.__canvasView.loadDocument();
    for (let p = 0; p < 10; p++) {
      try {
        if (window.__wasm.getTableCellBboxes(0, p, 0, 0).length > 0) return p;
      } catch { /* 표가 없는 문단 */ }
    }
    return -1;
  }, bytes);
  assert.ok(ppi >= 0, '견본의 표 문단');
  await settle(page);

  const snapshot = () => page.evaluate(ppi => {
    const props = window.__wasm.getTableProperties(0, ppi, 0);
    const cells = window.__wasm.getTableCellBboxes(0, ppi, 0, 0);
    return { width: props.tableWidth, height: props.tableHeight, cells: cells.map(c => ({ w: c.w, h: c.h })) };
  }, ppi);
  const point = (x, y) => page.evaluate(({ x, y }) => {
    const ih = window.__inputHandler;
    const sc = ih.container.querySelector('#scroll-content');
    const rect = sc.getBoundingClientRect();
    const zoom = ih.viewportManager.getZoom();
    return {
      x: rect.left + ih.virtualScroll.getPageLeftResolved(0, sc.clientWidth) + x * zoom,
      y: rect.top + ih.virtualScroll.getPageOffset(0) + y * zoom,
    };
  }, { x, y });
  const selectTable = async () => {
    const cells = await page.evaluate(ppi => window.__wasm.getTableCellBboxes(0, ppi, 0, 0), ppi);
    const right = Math.max(...cells.map(c => c.x + c.w));
    const first = cells[0];
    const edge = await point(right - 0.2, first.y + first.h / 2);
    await page.mouse.click(edge.x, edge.y);
    await settle(page);
    const ref = await page.evaluate(() => window.__inputHandler.cursor.getSelectedTableRef());
    assert.equal(ref?.ppi, ppi, '외곽선 클릭으로 표 개체 선택');
  };
  const seHandle = async () => {
    const center = await page.evaluate(() => {
      const el = [...document.querySelectorAll('.table-size-handle')]
        .find(h => h.style.borderRadius === '50%');
      if (!el) return null;
      const r = el.getBoundingClientRect();
      return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
    });
    assert.ok(center, '오른쪽 아래 크기 손잡이 표시');
    return center;
  };
  const undo = async () => {
    await page.keyboard.down('Control');
    await page.keyboard.press('z');
    await page.keyboard.up('Control');
    await settle(page);
  };

  const before = await snapshot();

  // 1) 끌어서 키우기: 표 너비·높이와 모든 칸이 함께 커진다.
  await selectTable();
  let h = await seHandle();
  await page.mouse.move(h.x, h.y);
  await page.mouse.down();
  await page.mouse.move(h.x + 60, h.y + 30, { steps: 12 });
  await page.mouse.up();
  await settle(page);
  const grown = await snapshot();
  assert.ok(grown.width > before.width, `표 너비 증가: ${before.width} → ${grown.width}`);
  assert.ok(grown.height > before.height, `표 높이 증가: ${before.height} → ${grown.height}`);
  grown.cells.forEach((c, i) => {
    assert.ok(c.w > before.cells[i].w, `칸 ${i} 너비 증가`);
    assert.ok(c.h > before.cells[i].h, `칸 ${i} 높이 증가`);
  });
  await screenshot(page, 'issue-10403-se-grow');
  const reselected = await page.evaluate(() => window.__inputHandler.cursor.getSelectedTableRef());
  assert.equal(reselected?.ppi, ppi, '끌기 뒤에도 표 개체 선택 유지');

  // 2) Undo 한 번으로 처음 크기로 돌아간다.
  await page.keyboard.press('Escape');
  await undo();
  assert.deepEqual(await snapshot(), before, 'Undo 로 표·칸 크기 복원');

  // 3) 끄는 도중 Esc 는 문서를 바꾸지 않는다.
  await selectTable();
  h = await seHandle();
  await page.mouse.move(h.x, h.y);
  await page.mouse.down();
  await page.mouse.move(h.x + 60, h.y + 30, { steps: 12 });
  await page.keyboard.press('Escape');
  await page.mouse.up();
  await settle(page);
  assert.deepEqual(await snapshot(), before, 'Esc 취소 뒤 크기 그대로');
});

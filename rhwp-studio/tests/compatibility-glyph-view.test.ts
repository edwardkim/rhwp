// 관계형 검사. 옛한글의 글리프 선택 전후에 뒤 기호의 표시 위치와 전진을 비교한다.
// 주석 갱신 2026-12-21T20:27:51+09:00 (신규 파일).
// 2026-12-21 측정. scripts/visual_sweep.py --silhouette-only, 96 DPI, 색상 경계 보정 전 2px 실루엣.
// samples/issue7153/symbol-styles.hwpx 1쪽과 전체 1쪽 최저 Native 100.00%, fresh WASM 100.00%.
// 한컴 2020 출력 pdf/issue7153/symbol-styles-2020.pdf 및 mydocs/report/assets/issue7153/README.md.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import CanvasKitInit from 'canvaskit-wasm';
import { createServer } from 'vite';
import test from 'node:test';
import { compatibilityGlyphView } from '../src/view/canvaskit/compatibility-glyph-view.ts';

test('옛한글을 한 글리프로 그려도 뒤 기호의 표시 인덱스와 전진은 유지된다', () => {
  const text = Array.from('ᄒᆞᆫ··');
  const positions = [0, 0, 0, 16, 21, 26];
  const candidates = [{ glyph: '\uf53a', start: 0, end: 3 }];
  for (const coverage of ['absent', 'empty', 'visible']) {
    const view = compatibilityGlyphView(text, positions, candidates, {
      getGlyphIDs: () => new Uint16Array([coverage === 'absent' ? 0 : 1]),
      getGlyphBounds: () => new Float32Array([0, 0, coverage === 'empty' ? 0 : 14, 14]),
    });
    assert.ok(view);
    assert.deepEqual(view.displayIndices, coverage === 'visible' ? [0, 3, 4] : [0, 1, 2, 3, 4]);
    assert.deepEqual(view.points.slice(-2), ['·', '·']);
    assert.deepEqual(view.positions.slice(-3), positions.slice(-3));
    assert.deepEqual(view.sourceIndices, coverage === 'visible' ? [0] : []);
  }
});

test('CanvasKit은 같은 표시 문자로 바뀐 이웃 기호도 원문 순서대로 각각 그린다', async t => {
  const vite = await createServer({ root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true } });
  t.after(() => vite.close());
  const { CanvasKitLayerRenderer } = await vite.ssrLoadModule('/src/view/canvaskit-renderer.ts');
  const directory = dirname(createRequire(import.meta.url).resolve('canvaskit-wasm'));
  const kit = await CanvasKitInit({ locateFile: name => join(directory, name) });
  const bytes = readFileSync(new URL('../../assets/fonts/D2Coding-Regular.woff2', import.meta.url));
  const face = kit.Typeface.MakeFreeTypeFaceFromData(Uint8Array.from(bytes).buffer);
  assert.ok(face);
  const view = new CanvasKitLayerRenderer(kit, 'default', 'software', face, null);
  t.after(() => view.dispose());
  const surface = kit.MakeSurface(80, 40);
  assert.ok(surface);
  t.after(() => surface.dispose());
  const canvas = surface.getCanvas();
  const paths: Array<{ center: boolean; corner: boolean; left: number }> = [];
  const draw = canvas.drawPath.bind(canvas);
  t.mock.method(canvas, 'drawPath', (path, paint) => {
    const [left, top, right, bottom] = path.getBounds();
    paths.push({ left, center: path.contains((left + right) / 2, (top + bottom) / 2),
      corner: path.contains(left + (right - left) / 10, top + (bottom - top) / 10) });
    draw(path, paint);
  });
  // 두 원문은 모두 가운뎃점으로 투영된다. 마지막 일반 가운뎃점은 글꼴이 그린다.
  view.renderTextRun(canvas, {
    type: 'textRun', text: '\uf09e\uf0a0·', displayText: '···',
    bbox: { x: 0, y: 0, width: 60, height: 32 }, displayPositions: [0, 20, 40, 60],
    symbolInk: [[0, 'ellipse', 10, -10, 6, 6, 0], [1, 'rectangle', 10, -10, 6, 6, 0]],
  });
  assert.deepEqual([...view.unsupportedOps], []);
  assert.deepEqual(paths.map(p => [p.center, p.corner]), [[true, false], [true, true]]);
  assert.ok(paths[0].left < paths[1].left);
});

test('합성 굵기는 같은 글리프에 0.02em 외곽선만 추가한다 (#10759)', async t => {
  const vite = await createServer({ root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true } });
  t.after(() => vite.close());
  const { CanvasKitLayerRenderer } = await vite.ssrLoadModule('/src/view/canvaskit-renderer.ts');
  const directory = dirname(createRequire(import.meta.url).resolve('canvaskit-wasm'));
  const kit = await CanvasKitInit({ locateFile: name => join(directory, name) });
  const bytes = readFileSync(new URL('../../assets/fonts/D2Coding-Regular.woff2', import.meta.url));
  const face = kit.Typeface.MakeFreeTypeFaceFromData(Uint8Array.from(bytes).buffer);
  assert.ok(face);
  const view = new CanvasKitLayerRenderer(kit, 'default', 'software', face, null);
  t.after(() => view.dispose());
  const surface = kit.MakeSurface(160, 80);
  assert.ok(surface);
  t.after(() => surface.dispose());
  const canvas = surface.getCanvas();
  const draws: Array<{ x: number; y: number; width: number }> = [];
  const draw = canvas.drawTextBlob.bind(canvas);
  t.mock.method(canvas, 'drawTextBlob', (blob, x, y, paint) => {
    draws.push({ x, y, width: paint.getStrokeWidth() });
    draw(blob, x, y, paint);
  });
  for (const bold of [false, true, false]) {
    draws.length = 0;
    view.renderTextRun(canvas, {
      type: 'textRun', text: '가나다', bbox: { x: 0, y: 0, width: 120, height: 50 },
      baseline: 40, positions: [0, 40, 80, 120], style: { fontSize: 40, bold, color: '#000000' },
    });
    assert.equal(draws.length, bold ? 2 : 1);
    if (bold) {
      assert.deepEqual([draws[0].x, draws[0].y], [draws[1].x, draws[1].y]);
      assert.ok(Math.abs(draws[1].width - 0.8) < 0.001);
    }
    assert.deepEqual([...view.unsupportedOps], []);
  }
});

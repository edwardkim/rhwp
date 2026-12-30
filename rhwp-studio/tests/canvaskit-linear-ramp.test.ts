// 관계형 검사. 레이어 생산자가 보낸 물리 축과 중심의 양방향 스톱을 실제 셰이더 호출에서 확인한다.
// 주석 갱신: 2026-12-31T03:06:52+09:00.
import assert from 'node:assert/strict';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

test('CanvasKit 선형 채우기는 공통 물리 축과 중복 중심을 유지하고 구형 레이어도 읽는다', async () => {
  const vite = await createServer({ root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true } });
  try {
    const { CanvasKitLayerRenderer } = await vite.ssrLoadModule('/src/view/canvaskit-renderer.ts');
    const renderer = Object.create(CanvasKitLayerRenderer.prototype);
    renderer.canvasKit = { Shader: { MakeLinearGradient: (...args: unknown[]) => args },
      TileMode: { Clamp: 0 } };
    const source = { gradientType: 1, angle: 0, colors: ['#ff0000', '#0000ff'], positions: [0, 1] };
    const bounds = { x: 8, y: 8, width: 80, height: 24 };
    const linearRamp = { axis: [48, 32, 48, 8],
      colors: ['#0000ff', '#ff0000', '#ff0000', '#0000ff'], positions: [0, 0.5, 0.5, 1] };
    const red = [1, 0, 0, 1], blue = [0, 0, 1, 1];
    assert.deepEqual(renderer.makeShapeGradientShader({ ...source, linearRamp }, bounds),
      [[48, 32], [48, 8], [blue, red, red, blue], [0, 0.5, 0.5, 1], 0]);
    assert.deepEqual(renderer.makeShapeGradientShader(source, bounds),
      [[8, 8], [8, 32], [red, blue], [0, 1], 0]);
  } finally {
    await vite.close();
  }
});

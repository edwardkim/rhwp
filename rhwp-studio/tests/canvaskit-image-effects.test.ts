import assert from 'node:assert/strict';
import test from 'node:test';
import CanvasKitInit from 'canvaskit-wasm';
import type { LayerImageOp } from '../src/core/types.ts';
import { canvasKitImageEffectKey, makeCanvasKitEffectImage } from '../src/view/canvaskit/image-effects.ts';
import { usesInlinePngTone } from '../src/view/inline-png-tone.ts';

const png: LayerImageOp = {
  type: 'image', mime: 'image/png', bbox: { x: 0, y: 0, width: 6, height: 1 },
  effect: 'grayScale', brightness: 70, contrast: -50,
};

test('#10825 CanvasKit applies the Hancom tone once to body PNGs, preserving source alpha', async () => {
  const kit = await CanvasKitInit();
  const info = {
    width: 6, height: 1, colorType: kit.ColorType.RGBA_8888,
    alphaType: kit.AlphaType.Unpremul, colorSpace: kit.ColorSpace.SRGB,
  };
  // Six bars from gray_picture_opacity, with a translucent black control.
  const pixels = Uint8Array.of(
    255, 255, 255, 255, 125, 125, 125, 255, 0, 0, 0, 173,
    230, 60, 50, 255, 40, 110, 200, 255, 60, 170, 80, 255,
  );
  const image = kit.MakeImage(info, pixels, 24);
  assert.ok(image);
  try {
    for (const [effect, brightness, contrast, expected] of [
      ['grayScale', 70, -50, [255, 255, 197, 252, 247, 255]],
      ['realPic', 70, -50, [255, 255, 255, 255, 255, 255, 197, 197, 197, 255, 227, 222, 217, 252, 255, 227, 255, 237]],
      ['grayScale', -4, -25, [214, 116, 22, 104, 97, 117]],
      ['grayScale', 10, 10, [255, 151, 12, 133, 122, 152]],
      ['grayScale', 0, 0, [255, 125, 0, 109, 99, 126]],
    ] as const) {
      const result = makeCanvasKitEffectImage(kit, image, { ...png, effect, brightness, contrast });
      assert.ok(result);
      try {
        const actual = result.readPixels(0, 0, info);
        assert.ok(actual instanceof Uint8Array);
        assert.deepEqual([...actual].filter((_, i) => i % 4 === 3), [255, 255, 173, 255, 255, 255]);
        const rgb = expected.length === 6 ? expected.flatMap(v => [v, v, v]) : [...expected];
        assert.deepEqual([...actual].filter((_, i) => i % 4 !== 3), rgb, `${effect} ${brightness}/${contrast}`);
      } finally { result.delete(); }
    }
  } finally { image.delete(); }
});

test('#10825 background fills, JPEGs and baked or reversed watermarks retain their prior effect path', () => {
  assert.ok(usesInlinePngTone(png));
  assert.ok(usesInlinePngTone({ ...png, effect: 'realPic' }));
  const bodyKey = canvasKitImageEffectKey(png);
  for (const other of [
    { fillMode: 'fitToSize' }, { mime: 'image/jpeg' }, { bakedWatermark: true },
    { brightness: -50, contrast: 70 }, { effect: 'realPic', brightness: 0, contrast: 0 },
    { effect: 'blackWhite' }, { effect: 'pattern8x8' }, { brightness: NaN },
  ]) {
    const op = { ...png, ...other };
    assert.equal(usesInlinePngTone(op), false);
    assert.notEqual(canvasKitImageEffectKey(op), bodyKey);
  }
  assert.equal(canvasKitImageEffectKey({ ...png, bakedWatermark: true }), '');
});

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { blake3 } from '@noble/hashes/blake3.js';
import { bytesToHex } from '@noble/hashes/utils.js';
import CanvasKitInit from 'canvaskit-wasm/bin/full/canvaskit.js';
import {
  canvasKitCanvasSupportsGlyphRunReplay,
  CanvasKitGlyphRunFontCache,
  drawCanvasKitGlyphRun,
} from '../src/view/canvaskit/glyph-run-fonts.ts';
import { selectLayerTextVariantsForLeaf } from '../src/view/canvaskit/text-variant-selection.ts';

const studioRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const repoRoot = path.resolve(studioRoot, '..');
const fontPath = path.join(repoRoot, 'ttfs/opensource/RHWPOldHangul-Regular.otf');
const verticalFontPath = path.join(repoRoot, 'ttfs/opensource/NotoSansKR-Regular.ttf');
const canvasKitBundle = path.join(studioRoot, 'node_modules/canvaskit-wasm/bin/full');
const CanvasKit = await CanvasKitInit({
  locateFile: file => path.join(canvasKitBundle, file),
});

const fontBytes = fs.readFileSync(fontPath);
const digest = bytesToHex(blake3(fontBytes));
const blobKey = `font:blake3:${fontBytes.byteLength}:${digest}`;
const faceKey = `${blobKey}:face:0`;
const fontResources = {
  blobs: [{
    id: blobKey,
    source: 'embedded',
    portability: 'portableBlob',
    digest: { algorithm: 'blake3', value: digest },
    dataRef: { kind: 'fontBlob', id: blobKey },
  }],
  faces: [{ id: faceKey, blobKey, faceIndex: 0 }],
};
const resources = {
  tableId: 1,
  fontBlobs: [fontBytes.toString('base64')],
  fontBlobKeys: [blobKey],
};

function portableFontFixture(bytes) {
  const fontDigest = bytesToHex(blake3(bytes));
  const fontBlobKey = `font:blake3:${bytes.byteLength}:${fontDigest}`;
  const fontFaceKey = `${fontBlobKey}:face:0`;
  return {
    faceKey: fontFaceKey,
    fontResources: {
      blobs: [{
        id: fontBlobKey,
        source: 'embedded',
        portability: 'portableBlob',
        digest: { algorithm: 'blake3', value: fontDigest },
        dataRef: { kind: 'fontBlob', id: fontBlobKey },
      }],
      faces: [{ id: fontFaceKey, blobKey: fontBlobKey, faceIndex: 0 }],
    },
    resources: {
      tableId: 1,
      fontBlobs: [bytes.toString('base64')],
      fontBlobKeys: [fontBlobKey],
    },
  };
}

const ratio = 0.8;
const drawScale = Math.sqrt(ratio);
const modelFontSize = 40;
const drawFontSize = modelFontSize * drawScale;
const pagePositions = [0, 7.728 * 4, 15.456 * 4, 15.456 * 4];
const pageAdvances = [7.728 * 4, 7.728 * 4, 0, 0];
const localPositions = [0, 8.640166665059187 * 4, 17.280333330118374 * 4, 17.280333330118374 * 4];
const localAdvances = [8.640166665059187 * 4, 8.640166665059187 * 4, 0, 0];
const glyphIds = [614, 1230, 1497, 2085];
const equivalenceGroup = 'issue-4969-q2-d4-common-shaping';
const fallback = {
  type: 'textRun',
  bbox: { x: 12, y: 12, width: 15.456 * 4, height: 52 },
  text: 'ᄒᆞᆫ글',
  variant: {
    equivalenceGroup,
    variantId: 'textRun',
    variantKind: 'textRun',
    isDefaultFallback: true,
  },
};
const glyphRun = {
  type: 'glyphRun',
  bbox: fallback.bbox,
  source: {
    id: 0,
    utf8Range: { start: 0, end: 12 },
    utf16Range: { start: 0, end: 4 },
  },
  variant: {
    equivalenceGroup,
    variantId: 'glyphRun',
    variantKind: 'glyphRun',
    isDefaultFallback: false,
    requires: ['fontResources', 'text.glyphRun'],
    quality: 'exact',
  },
  paintStyle: {
    fontFamily: 'Source Han Serif K',
    fontSize: drawFontSize,
    ratio: 1,
    color: '#000000',
  },
  shapeKey: {
    fontInstance: {
      faceKey,
      sizePx: drawFontSize,
      syntheticBold: false,
      syntheticItalic: false,
    },
    direction: 'ltr',
    writingMode: 'horizontal-tb',
    shapingEngine: 'rustybuzz-q2-v1',
    fallbackPolicy: 'none',
  },
  placement: {
    runToPage: { a: drawScale, b: 0, c: 0, d: 1, e: 12, f: 52 },
    baselineY: 0,
  },
  glyphIds,
  positions: localPositions.map(x => ({ x, y: 0 })),
  advances: localAdvances.map(dx => ({ dx, dy: 0 })),
  clusters: [
    {
      sourceRangeUtf8: { start: 0, end: 9 },
      sourceRangeUtf16: { start: 0, end: 3 },
      textRangeUtf8: { start: 0, end: 9 },
      glyphRange: { start: 0, end: 1 },
    },
    {
      sourceRangeUtf8: { start: 9, end: 12 },
      sourceRangeUtf16: { start: 3, end: 4 },
      textRangeUtf8: { start: 9, end: 12 },
      glyphRange: { start: 1, end: 4 },
    },
  ],
  direction: 'ltr',
  bidiLevel: 0,
  writingMode: 'horizontal-tb',
  orientation: 'horizontal',
  diagnostics: {
    quality: 'exact',
    replayEligibility: 'portable',
    strictVisualEligible: true,
    maxOriginDeltaPx: 0,
    maxAdvanceDeltaPx: 0,
    maxResidualAfterAdjustmentPx: 0,
    clusterMismatchCount: 0,
    missingGlyphCount: 0,
    usedFallbackFontCount: 0,
    reason: 'q2CommonShapingCondensedDrawProjectionV1',
  },
};

function alphaBounds(pixels, width, height) {
  let left = width;
  let top = height;
  let right = -1;
  let bottom = -1;
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      if (pixels[(y * width + x) * 4 + 3] === 0) continue;
      left = Math.min(left, x);
      top = Math.min(top, y);
      right = Math.max(right, x);
      bottom = Math.max(bottom, y);
    }
  }
  assert.ok(right >= left && bottom >= top, 'GlyphRun은 실제 ink pixel을 만들어야 한다');
  return { left, top, right, bottom, width: right - left + 1, height: bottom - top + 1 };
}

function rasterize(run, font) {
  const width = 128;
  const height = 80;
  const surface = CanvasKit.MakeSurface(width, height);
  assert.ok(surface, 'CanvasKit software surface를 만들 수 있어야 한다');
  const paint = new CanvasKit.Paint();
  let snapshot = null;
  try {
    const canvas = surface.getCanvas();
    canvas.clear(CanvasKit.TRANSPARENT);
    paint.setColor(CanvasKit.BLACK);
    paint.setStyle(CanvasKit.PaintStyle.Fill);
    assert.equal(drawCanvasKitGlyphRun(canvas, run, font, paint), true);
    surface.flush();
    snapshot = surface.makeImageSnapshot();
    const pixels = snapshot.readPixels(0, 0, {
      width,
      height,
      colorType: CanvasKit.ColorType.RGBA_8888,
      alphaType: CanvasKit.AlphaType.Unpremul,
      colorSpace: CanvasKit.ColorSpace.SRGB,
    });
    assert.ok(pixels, 'CanvasKit GlyphRun pixel을 읽을 수 있어야 한다');
    return alphaBounds(pixels, width, height);
  } finally {
    snapshot?.delete();
    paint.delete();
    surface.delete();
  }
}

function readSurfacePixels(surface, width, height) {
  surface.flush();
  const snapshot = surface.makeImageSnapshot();
  try {
    const pixels = snapshot.readPixels(0, 0, {
      width,
      height,
      colorType: CanvasKit.ColorType.RGBA_8888,
      alphaType: CanvasKit.AlphaType.Unpremul,
      colorSpace: CanvasKit.ColorSpace.SRGB,
    });
    assert.ok(pixels, 'CanvasKit performance receipt pixel을 읽을 수 있어야 한다');
    return Uint8Array.from(pixels);
  } finally {
    snapshot.delete();
  }
}

function measureCanvasKitPrimitive(draw, warmups = 20, iterations = 64) {
  for (let index = 0; index < warmups; index += 1) draw();
  const started = process.hrtime.bigint();
  for (let index = 0; index < iterations; index += 1) draw();
  return Number(process.hrtime.bigint() - started);
}

function verticalFixture(faceKey, text, glyphId, sourceId) {
  // Match build_vertical_leaf_glyph_run: one scalar, page-space origin and identity placement.
  const equivalenceGroup = `text-${sourceId}`;
  const source = {
    id: sourceId,
    utf8Range: { start: 0, end: Buffer.byteLength(text) },
    utf16Range: { start: 0, end: text.length },
  };
  const verticalFallback = {
    type: 'textRun',
    bbox: { x: 32, y: 8, width: 40, height: 48 },
    text,
    source,
    variant: {
      equivalenceGroup,
      variantId: 'textRun',
      variantKind: 'textRun',
      partIndex: 0,
      partCount: 1,
      isDefaultFallback: true,
    },
  };
  const verticalGlyphRun = {
    type: 'glyphRun',
    bbox: verticalFallback.bbox,
    source,
    variant: {
      equivalenceGroup,
      variantId: 'verticalGlyphRun',
      variantKind: 'glyphRun',
      partIndex: 0,
      partCount: 1,
      isDefaultFallback: false,
      requires: ['fontResources', 'text.glyphRun', 'text.glyphRun.verticalUpright'],
      quality: 'exact',
      anchorOpId: equivalenceGroup,
    },
    paintStyle: {
      fontFamily: 'Noto Sans KR',
      fontSize: 40,
      color: '#000000',
    },
    shapeKey: {
      fontInstance: {
        faceKey,
        sizePx: 40,
        syntheticBold: false,
        syntheticItalic: false,
      },
      direction: 'ltr',
      writingMode: 'vertical-rl',
      shapingEngine: 'rustybuzz-q4-vertical-v1',
      fallbackPolicy: 'none',
    },
    placement: {
      runToPage: { a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 },
      baselineY: 0,
    },
    glyphIds: [glyphId],
    positions: [{ x: 32, y: 48 }],
    advances: [{ dx: 0, dy: 40 }],
    clusters: [{
      sourceRangeUtf8: { ...source.utf8Range },
      sourceRangeUtf16: { ...source.utf16Range },
      textRangeUtf8: { ...source.utf8Range },
      glyphRange: { start: 0, end: 1 },
      flags: ['fallbackBoundary'],
    }],
    direction: 'ltr',
    bidiLevel: 0,
    writingMode: 'vertical-rl',
    orientation: 'vertical-upright',
    diagnostics: {
      quality: 'exact',
      replayEligibility: 'portable',
      strictVisualEligible: true,
      maxOriginDeltaPx: 0,
      maxAdvanceDeltaPx: 0,
      maxResidualAfterAdjustmentPx: 0,
      clusterMismatchCount: 0,
      missingGlyphCount: 0,
      usedFallbackFontCount: 0,
      reason: 'boundedVerticalHwp5TableCellV1',
    },
  };
  return { verticalFallback, verticalGlyphRun };
}

const cache = new CanvasKitGlyphRunFontCache(CanvasKit);
try {
  cache.registerResources(fontResources, resources);
  const status = cache.replayStatus(glyphRun, fontResources);
  assert.equal(status.replayable, true, 'D4 common GlyphRun은 strict CanvasKit replay 대상이어야 한다');
  const cacheBeforeVariableProbe = cache.diagnostics();
  const variableGlyphRun = {
    ...glyphRun,
    shapeKey: {
      ...glyphRun.shapeKey,
      fontInstance: {
        ...glyphRun.shapeKey.fontInstance,
        variations: [
          { tag: 'opsz', value: 900 },
          { tag: 'wght', value: 900 },
        ],
      },
    },
  };
  const variableStatus = cache.replayStatus(variableGlyphRun, fontResources);
  assert.equal(variableStatus.replayable, false);
  assert.equal(variableStatus.reason, 'variationUnsupported');
  assert.equal(variableStatus.report.variationSupported, false);
  assert.deepEqual(
    cache.diagnostics(),
    cacheBeforeVariableProbe,
    'canonical vector가 cache key에 없는 동안 variable probe는 typeface/font cache를 열지 않아야 한다',
  );
  const selected = selectLayerTextVariantsForLeaf(
    [fallback, glyphRun],
    () => false,
    op => cache.replayStatus(op, fontResources).replayable,
  );
  assert.deepEqual([...selected], [glyphRun], 'strict CanvasKit은 TextRun 대신 common GlyphRun을 선택해야 한다');
  assert.deepEqual(
    [...selectLayerTextVariantsForLeaf([fallback, glyphRun], () => false, () => false)],
    [fallback],
    'Canvas2D·legacy·미지원 backend는 TextRun fallback을 유지해야 한다',
  );

  assert.deepEqual(glyphRun.glyphIds, glyphIds);
  assert.deepEqual(glyphRun.clusters.map(cluster => cluster.glyphRange), [
    { start: 0, end: 1 },
    { start: 1, end: 4 },
  ]);
  for (const [index, position] of glyphRun.positions.entries()) {
    assert.ok(Math.abs(position.x * drawScale - pagePositions[index]) <= 1e-9);
    assert.ok(Math.abs(glyphRun.advances[index].dx * drawScale - pageAdvances[index]) <= 1e-9);
  }
  assert.ok(Math.abs(
    glyphRun.advances.reduce((total, advance) => total + advance.dx, 0) * drawScale
      - fallback.bbox.width,
  ) <= 1e-9, 'affine advance와 layout bbox 폭은 같아야 한다');

  const font = cache.font(glyphRun, fontResources);
  assert.ok(font, 'exact Source Han face에서 replay Font를 만들어야 한다');
  const currentInk = rasterize(glyphRun, font);

  // #5821 이전 계약: glyph는 원래 font size로 두고 x만 ratio만큼 축소했다.
  // page advance는 같지만 세로 ink가 더 커지는 잘못을 실제 CanvasKit pixel로 대조한다.
  const oldContract = {
    ...glyphRun,
    paintStyle: { ...glyphRun.paintStyle, fontSize: modelFontSize },
    shapeKey: {
      ...glyphRun.shapeKey,
      fontInstance: { ...glyphRun.shapeKey.fontInstance, sizePx: modelFontSize },
    },
    placement: {
      ...glyphRun.placement,
      runToPage: { ...glyphRun.placement.runToPage, a: ratio },
    },
    positions: pagePositions.map(x => ({ x: x / ratio, y: 0 })),
    advances: pageAdvances.map(dx => ({ dx: dx / ratio, dy: 0 })),
  };
  const oldFont = cache.font(oldContract, fontResources);
  assert.ok(oldFont, 'historical comparison Font를 만들어야 한다');
  const oldInk = rasterize(oldContract, oldFont);
  assert.ok(
    currentInk.height < oldInk.height,
    `현재 √ratio glyph 높이 ${currentInk.height}px는 이전 계약 ${oldInk.height}px보다 작아야 한다`,
  );
  assert.ok(
    Math.abs(currentInk.width - oldInk.width) <= 2,
    `같은 page advance의 ink 폭 차이는 2px 이하여야 한다: ${currentInk.width}/${oldInk.width}`,
  );

  for (const rejected of [
    { ...glyphRun, diagnostics: { ...glyphRun.diagnostics, strictVisualEligible: false } },
    { ...glyphRun, placement: { ...glyphRun.placement, runToPage: { ...glyphRun.placement.runToPage, a: Number.NaN } } },
  ]) {
    const rejectedSelection = selectLayerTextVariantsForLeaf(
      [fallback, rejected],
      () => false,
      op => cache.replayStatus(op, fontResources).replayable,
    );
    assert.deepEqual([...rejectedSelection], [fallback]);
  }

  console.log(JSON.stringify({
    status: 'pass',
    selector: 'commonGlyphRun',
    pageAdvancePx: fallback.bbox.width,
    drawFontSize,
    drawScale,
    currentInk,
    oldContractInk: oldInk,
    fontCache: cache.diagnostics(),
  }));
} finally {
  cache.clear();
}

const verticalFontBytes = fs.readFileSync(verticalFontPath);
const verticalResources = portableFontFixture(verticalFontBytes);
const verticalCache = new CanvasKitGlyphRunFontCache(CanvasKit);
try {
  verticalCache.registerResources(
    verticalResources.fontResources,
    verticalResources.resources,
  );
  const verticalFixtures = [
    {
      ...verticalFixture(verticalResources.faceKey, '한', 11232, 0),
      expectedInk: { left: 33, top: 15, right: 67, bottom: 50, width: 35, height: 36 },
    },
    {
      ...verticalFixture(verticalResources.faceKey, '글', 1156, 1),
      expectedInk: { left: 34, top: 16, right: 66, bottom: 50, width: 33, height: 35 },
    },
  ];
  const [{ verticalFallback, verticalGlyphRun }] = verticalFixtures;
  const surface = CanvasKit.MakeSurface(128, 80);
  assert.ok(surface, 'bounded vertical capability probe surface를 만들 수 있어야 한다');
  try {
    const canvas = surface.getCanvas();
    assert.equal(canvasKitCanvasSupportsGlyphRunReplay(canvas), true);
    for (const fixture of verticalFixtures) {
      const status = verticalCache.replayStatus(
        fixture.verticalGlyphRun,
        verticalResources.fontResources,
      );
      assert.equal(status.replayable, true, 'exact bounded vertical tuple은 replay 가능해야 한다');
      const selected = selectLayerTextVariantsForLeaf(
        [fixture.verticalFallback, fixture.verticalGlyphRun],
        () => false,
        op => canvasKitCanvasSupportsGlyphRunReplay(canvas)
          && verticalCache.replayStatus(op, verticalResources.fontResources).replayable,
      );
      assert.deepEqual([...selected], [fixture.verticalGlyphRun]);
    }

    for (const [label, mutate, reason = 'boundedVerticalGlyphRunTupleMismatch'] of [
      ['unknown producer', run => { run.diagnostics.reason = 'untrustedVerticalCandidate'; }],
      ['HWPX', run => { run.diagnostics.reason = 'boundedVerticalHwpxTableCellV1'; }],
      ['unknown variant', run => { run.variant.variantId = 'untrustedVerticalGlyphRun'; }],
      ['missing requirement', run => { run.variant.requires.pop(); }],
      ['unknown shaper', run => { run.shapeKey.shapingEngine = 'unproven'; }],
      ['sideways', run => { run.orientation = 'vertical-sideways'; }],
      ['mixed', run => { run.orientation = 'mixedPerGlyph'; }],
      ['vertical-lr', run => { run.writingMode = run.shapeKey.writingMode = 'vertical-lr'; }],
      ['horizontal spoof', run => {
        run.writingMode = run.shapeKey.writingMode = 'horizontal-tb';
        run.orientation = 'horizontal';
      }],
      ['transform', run => {
        run.glyphTransforms = [{ xx: 1, xy: 0, yx: 0, yy: 1, tx: 0, ty: 0 }];
      }],
      ['direction', run => { run.direction = 'rtl'; }],
      ['shape direction', run => { run.shapeKey.direction = 'rtl'; }],
      ['missing level', run => { delete run.bidiLevel; }],
      ['nonzero level', run => { run.bidiLevel = 1; }],
      ['synthetic bold', run => { run.shapeKey.fontInstance.syntheticBold = true; }],
      ['synthetic italic', run => { run.shapeKey.fontInstance.syntheticItalic = true; }],
      ['variation', run => {
        run.shapeKey.fontInstance.variations = [{ tag: 'wght', value: 700 }];
      }],
      ['adjusted', run => { run.diagnostics.quality = 'positionAdjusted'; }],
      ['missing advance', run => { delete run.advances; }],
      ['empty advance', run => { run.advances = []; }],
      ['two glyphs', run => {
        run.glyphIds.push(run.glyphIds[0]);
        run.positions.push(run.positions[0]);
        run.advances.push(run.advances[0]);
      }],
      ['missing cluster', run => { run.clusters = []; }],
      ['extra cluster', run => { run.clusters.push(run.clusters[0]); }],
      ['null cluster', run => { run.clusters[0] = null; }],
      ['missing source', run => { delete run.source; }],
      ['wrong source id', run => { run.source.id++; }],
      ['invalid source id', run => {
        run.source.id = -1;
        run.variant.anchorOpId = run.variant.equivalenceGroup = 'text--1';
      }],
      ['wrong group', run => {
        run.variant.anchorOpId = run.variant.equivalenceGroup = 'unrelated';
      }],
      ['missing anchor', run => { delete run.variant.anchorOpId; }],
      ['UTF-8 offset', run => {
        run.source.utf8Range.start = run.clusters[0].sourceRangeUtf8.start =
          run.clusters[0].textRangeUtf8.start = 1;
      }],
      ['UTF-16 offset', run => {
        run.source.utf16Range.start = run.clusters[0].sourceRangeUtf16.start = 1;
      }],
      ['invalid scalar lengths', run => {
        run.source.utf16Range.end = run.clusters[0].sourceRangeUtf16.end = 2;
      }],
      ['UTF-8 source', run => { run.clusters[0].sourceRangeUtf8.end--; }],
      ['UTF-16 source', run => { delete run.clusters[0].sourceRangeUtf16; }],
      ['UTF-8 text', run => { run.clusters[0].textRangeUtf8.start++; }],
      ['glyph range', run => { run.clusters[0].glyphRange.end++; }],
      ['missing flag', run => { delete run.clusters[0].flags; }],
      ['wrong flag', run => { run.clusters[0].flags = ['ligature']; }],
      ['extra flag', run => { run.clusters[0].flags.push('ligature'); }],
      ['translation', run => { run.placement.runToPage.e = 15; }],
      ['scale', run => { run.placement.runToPage.d = 2; }],
      ['baseline', run => { run.placement.baselineY = 1; }],
      ['different font sizes', run => { run.paintStyle.fontSize++; }],
      ['missing paint size', run => { delete run.paintStyle.fontSize; }],
      ['origin delta', run => { run.diagnostics.maxOriginDeltaPx = 0.1; }],
      ['advance delta', run => { run.diagnostics.maxAdvanceDeltaPx = 0.1; }],
      ['residual', run => { run.diagnostics.maxResidualAfterAdjustmentPx = 0.1; }],
      ['malformed variations', run => { run.shapeKey.fontInstance.variations = null; }],
      ['invalid position', run => { run.positions[0].y = NaN; }, 'positionNotFinite'],
      ['invalid advance', run => { run.advances[0].dy = Infinity; }, 'advanceNotFinite'],
      ['shadow', run => { run.paintStyle.shadowType = 1; }, 'unsupportedPaintEffect'],
    ]) {
      const malformed = structuredClone(verticalGlyphRun);
      mutate(malformed);
      const malformedStatus = verticalCache.replayStatus(
        malformed,
        verticalResources.fontResources,
      );
      assert.equal(malformedStatus.replayable, false, label);
      assert.equal(malformedStatus.reason, reason, label);
      assert.deepEqual(
        [...selectLayerTextVariantsForLeaf(
          [verticalFallback, malformed],
          () => false,
          op => canvasKitCanvasSupportsGlyphRunReplay(canvas)
            && verticalCache.replayStatus(op, verticalResources.fontResources).replayable,
        )],
        [verticalFallback],
        label,
      );
    }

    // Exercise only the source proof here. The pixel controls below use actual Noto glyph IDs.
    for (const text of ['A', 'é', '한', '𠀀']) {
      const { verticalFallback: fallback, verticalGlyphRun: run } =
        verticalFixture(verticalResources.faceKey, text, 11232, 2);
      let checks = 0;
      const select = (fallbackOp, report) => [...selectLayerTextVariantsForLeaf(
        [fallbackOp, run],
        () => false,
        op => {
          checks++;
          return verticalCache.replayStatus(op, verticalResources.fontResources);
        },
        report,
      )];
      assert.deepEqual(select(fallback), [run], text);
      // A single scalar can still be detached from the glyph's original source span.
      const replacement = text === 'A' ? 'é' : 'A';
      const rebound = verticalFixture(verticalResources.faceKey, replacement, 11232, 2).verticalFallback;
      for (const stale of [
        { ...fallback, text: replacement },
        rebound,
        { ...fallback, source: { ...fallback.source, utf16Range: { start: 1, end: 2 } } },
        { ...fallback, source: { ...fallback.source, stableSourceKey: 'different' } },
      ]) {
        const before = checks;
        const reports = [];
        assert.deepEqual(select(stale, report => reports.push(report)), [stale], text);
        assert.equal(checks, before, 'reject stale source spans before a cached glyph is consulted');
        assert.deepEqual(reports[0].rejectedVariants[0].reasons, ['boundedVerticalGlyphRunTupleMismatch']);
        assert.deepEqual(select(fallback), [run], 'the original binding is still replayable');
      }
      if (text === '𠀀') {
        // Two BMP scalars can have exactly the same UTF-8/UTF-16 lengths as one supplementary scalar.
        for (const change of [
          { text: 'éé' }, { text: '' }, { text: '\ud800' }, { source: undefined },
          { source: { ...fallback.source, id: 3 } },
        ]) {
          const invalid = { ...fallback, ...change };
          const reports = [];
          const before = checks;
          assert.deepEqual(select(invalid, report => reports.push(report)), [invalid]);
          assert.equal(checks, before, 'reject the source before consulting the glyph cache');
          assert.deepEqual(reports[0].rejectedVariants[0].reasons, ['boundedVerticalGlyphRunTupleMismatch']);
          assert.deepEqual(select(fallback), [run], 'fallback rejection must not poison the cached glyph');
        }
      }
    }

    const missingCapabilityCanvas = {};
    assert.equal(canvasKitCanvasSupportsGlyphRunReplay(missingCapabilityCanvas), false);
    assert.deepEqual(
      [...selectLayerTextVariantsForLeaf(
        [verticalFallback, verticalGlyphRun],
        () => false,
        op => canvasKitCanvasSupportsGlyphRunReplay(missingCapabilityCanvas)
          && verticalCache.replayStatus(op, verticalResources.fontResources).replayable,
      )],
      [verticalFallback],
      'drawGlyphs 부재는 선택 전에 TextRun fallback을 보존해야 한다',
    );
    assert.equal(
      drawCanvasKitGlyphRun(missingCapabilityCanvas, verticalGlyphRun, {}, {}),
      false,
      'draw helper도 drawGlyphs 기능 부재를 재검사해야 한다',
    );
    const unverifiedCache = new CanvasKitGlyphRunFontCache(CanvasKit);
    try {
      const unverifiedStatus = unverifiedCache.replayStatus(
        verticalGlyphRun,
        verticalResources.fontResources,
      );
      assert.equal(unverifiedStatus.replayable, false);
      assert.equal(unverifiedStatus.reason, 'fontBlobNotVerified');
      assert.deepEqual(
        [...selectLayerTextVariantsForLeaf(
          [verticalFallback, verticalGlyphRun],
          () => false,
          op => canvasKitCanvasSupportsGlyphRunReplay(canvas)
            && unverifiedCache.replayStatus(op, verticalResources.fontResources).replayable,
        )],
        [verticalFallback],
        'font verification 실패는 TextRun fallback을 보존해야 한다',
      );
    } finally {
      unverifiedCache.clear();
    }
    const unsupportedFaceKey = `${verticalResources.fontResources.blobs[0].id}:face:1`;
    const unsupportedFaceResources = {
      blobs: verticalResources.fontResources.blobs,
      faces: [{
        id: unsupportedFaceKey,
        blobKey: verticalResources.fontResources.blobs[0].id,
        faceIndex: 1,
      }],
    };
    const unsupportedFaceRun = {
      ...verticalGlyphRun,
      shapeKey: {
        ...verticalGlyphRun.shapeKey,
        fontInstance: {
          ...verticalGlyphRun.shapeKey.fontInstance,
          faceKey: unsupportedFaceKey,
        },
      },
    };
    const unsupportedFaceStatus = verticalCache.replayStatus(
      unsupportedFaceRun,
      unsupportedFaceResources,
    );
    assert.equal(unsupportedFaceStatus.replayable, false);
    assert.equal(unsupportedFaceStatus.reason, 'faceIndexUnsupported');
    assert.deepEqual(
      [...selectLayerTextVariantsForLeaf(
        [verticalFallback, unsupportedFaceRun],
        () => false,
        op => canvasKitCanvasSupportsGlyphRunReplay(canvas)
          && verticalCache.replayStatus(op, unsupportedFaceResources).replayable,
      )],
      [verticalFallback],
      'font face 생성 실패도 TextRun fallback을 보존해야 한다',
    );
    const paint = new CanvasKit.Paint();
    try {
      paint.setColor(CanvasKit.BLACK);
      paint.setStyle(CanvasKit.PaintStyle.Fill);
      for (const fixture of verticalFixtures) {
        const verticalFont = verticalCache.font(
          fixture.verticalGlyphRun,
          verticalResources.fontResources,
        );
        assert.ok(verticalFont, 'actual Noto face에서 bounded vertical Font를 만들어야 한다');
        let drawCalls = 0;
        let deliveredGlyphs = [];
        let deliveredPositions = [];
        let deliveredOrigin = [];
        canvas.clear(CanvasKit.TRANSPARENT);
        const countingCanvas = {
          save: () => canvas.save(),
          concat: matrix => canvas.concat(matrix),
          drawGlyphs: (...args) => {
            drawCalls += 1;
            deliveredGlyphs = Array.from(args[0]);
            deliveredPositions = Array.from(args[1]);
            deliveredOrigin = args.slice(2, 4);
            canvas.drawGlyphs(...args);
          },
          restore: () => canvas.restore(),
        };
        assert.equal(
          drawCanvasKitGlyphRun(
            countingCanvas,
            fixture.verticalGlyphRun,
            verticalFont,
            paint,
          ),
          true,
        );
        assert.equal(drawCalls, 1, 'bounded vertical leaf는 정확히 한 번 drawGlyphs를 호출해야 한다');
        assert.deepEqual(
          deliveredGlyphs,
          fixture.verticalGlyphRun.glyphIds,
          'D3 glyph id를 reshape 없이 전달해야 한다',
        );
        assert.deepEqual(deliveredPositions, [32, 48], 'D3 glyph position을 재측정 없이 전달해야 한다');
        assert.deepEqual(deliveredOrigin, [0, 0], 'D3 baseline origin을 변경하지 않아야 한다');
        surface.flush();
        const snapshot = surface.makeImageSnapshot();
        try {
          const pixels = snapshot.readPixels(0, 0, {
            width: 128,
            height: 80,
            colorType: CanvasKit.ColorType.RGBA_8888,
            alphaType: CanvasKit.AlphaType.Unpremul,
            colorSpace: CanvasKit.ColorSpace.SRGB,
          });
          assert.ok(pixels, 'actual Noto bounded vertical pixel을 읽을 수 있어야 한다');
          const ink = alphaBounds(pixels, 128, 80);
          assert.deepEqual(ink, fixture.expectedInk);
          console.log(JSON.stringify({
            status: 'pass',
            selector: 'boundedVerticalGlyphRun',
            sourceId: fixture.verticalGlyphRun.source.id,
            drawCalls,
            glyphIds: fixture.verticalGlyphRun.glyphIds,
            ink,
            fontCache: verticalCache.diagnostics(),
          }));
        } finally {
          snapshot.delete();
        }
      }

      if (process.env.RHWP_Q4_D5_ABA === '1') {
        const receiptWidth = 128;
        const receiptHeight = 128;
        const receiptSurface = CanvasKit.MakeSurface(receiptWidth, receiptHeight);
        assert.ok(receiptSurface, 'Q4-D5 actual CanvasKit A/B/A surface를 만들 수 있어야 한다');
        const receiptCanvas = receiptSurface.getCanvas();
        const [firstFixture, secondFixture] = verticalFixtures;
        const firstFont = verticalCache.font(
          firstFixture.verticalGlyphRun,
          verticalResources.fontResources,
        );
        const secondFont = verticalCache.font(
          secondFixture.verticalGlyphRun,
          verticalResources.fontResources,
        );
        assert.ok(firstFont && secondFont, 'Q4-D5 actual Noto fonts를 준비해야 한다');
        const secondRun = {
          ...secondFixture.verticalGlyphRun,
          positions: [{ x: 32, y: 88 }],
        };
        const drawLegacy = () => {
          receiptCanvas.clear(CanvasKit.TRANSPARENT);
          receiptCanvas.drawText('한', 32, 48, paint, firstFont);
          receiptCanvas.drawText('글', 32, 88, paint, secondFont);
        };
        const drawBounded = () => {
          receiptCanvas.clear(CanvasKit.TRANSPARENT);
          assert.equal(drawCanvasKitGlyphRun(
            receiptCanvas,
            firstFixture.verticalGlyphRun,
            firstFont,
            paint,
          ), true);
          assert.equal(drawCanvasKitGlyphRun(
            receiptCanvas,
            secondRun,
            secondFont,
            paint,
          ), true);
        };
        try {
          drawLegacy();
          const legacyPixels = readSurfacePixels(receiptSurface, receiptWidth, receiptHeight);
          const legacyHash = bytesToHex(blake3(legacyPixels));
          drawBounded();
          const boundedPixels = readSurfacePixels(receiptSurface, receiptWidth, receiptHeight);
          const boundedHash = bytesToHex(blake3(boundedPixels));
          assert.equal(
            legacyHash,
            boundedHash,
            '단순 CJK target은 legacy drawText와 bounded drawGlyphs의 actual pixel이 같아야 한다',
          );

          const a1ElapsedNs = measureCanvasKitPrimitive(drawLegacy);
          const bElapsedNs = measureCanvasKitPrimitive(drawBounded);
          const a2ElapsedNs = measureCanvasKitPrimitive(drawLegacy);
          drawLegacy();
          assert.equal(
            bytesToHex(blake3(readSurfacePixels(receiptSurface, receiptWidth, receiptHeight))),
            legacyHash,
            'A1/A2 legacy primitive pixel hash는 같아야 한다',
          );
          drawBounded();
          assert.equal(
            bytesToHex(blake3(readSurfacePixels(receiptSurface, receiptWidth, receiptHeight))),
            boundedHash,
            'bounded primitive pixel hash는 반복 뒤에도 같아야 한다',
          );
          console.log(JSON.stringify({
            kind: 'q4-d5-actual-canvaskit-aba-performance',
            warmups: 20,
            iterations: 64,
            fontBytes: verticalFontBytes.byteLength,
            fontBlake3: bytesToHex(blake3(verticalFontBytes)),
            cases: [
              { label: 'A1-legacy-drawText', elapsedNs: a1ElapsedNs, drawCallsPerIteration: 2, pixelBlake3: legacyHash },
              { label: 'B-bounded-drawGlyphs', elapsedNs: bElapsedNs, drawCallsPerIteration: 2, pixelBlake3: boundedHash },
              { label: 'A2-legacy-drawText', elapsedNs: a2ElapsedNs, drawCallsPerIteration: 2, pixelBlake3: legacyHash },
            ],
            fontCache: verticalCache.diagnostics(),
          }));
        } finally {
          receiptSurface.delete();
        }
      }
    } finally {
      paint.delete();
    }
    // write_paint_text_style and write_shape_key use three and six decimals respectively.
    const fractional = structuredClone(verticalGlyphRun);
    for (const [paintSize, sizePx, expected] of [
      [13.333, 13.333333, true],
      [13.333, 13.3335, true],
      [13.334, 13.3335, true],
      [13.333, 13.333501, false],
      [13.3331, 13.333333, false],
    ]) {
      fractional.paintStyle.fontSize = paintSize;
      fractional.shapeKey.fontInstance.sizePx = sizePx;
      assert.equal(verticalCache.replayStatus(fractional, verticalResources.fontResources).replayable,
        expected, `paint=${paintSize}, shape=${sizePx}`);
    }
  } finally {
    surface.delete();
  }
} finally {
  verticalCache.clear();
}

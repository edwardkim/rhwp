// 납입고지서 RawSvg 프리페치 검사 추가분은 관계형이다. 외부 SVG와 내부 그림의 소속을 확인한다.
// 주석 갱신 2026-12-22 10:11 KST (+0900). 직전 변경 2026-12-08 23:39:03 KST, 70c37c50b9b19a4a1cfadf0a9fa9371749dfb881.
// 2026-12-22 notice-emf.hwp와 한컴 2024 인쇄본을 96 DPI Print로 비교했다.
// 색상 경계 보정 전 2px silhouette_raw_match_percent. 1쪽 및 전쪽 최저 Native 99.02%, fresh WASM 98.97% (각 1쪽).
// mydocs/pr/assets/ole-payment-notice/native.tsv 및 mydocs/pr/assets/ole-payment-notice/wasm.tsv.
import test from 'node:test';
import { codeOnly } from './support/source-guard.ts';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';

import {
  clampRenderScale,
  resolveCanvasKitRenderMode,
  resolveCanvasKitRenderModeRequest,
  resolveCanvasKitSurfaceRequest,
  resolveRenderBackend,
  resolveRenderBackendRequest,
  resolveRenderProfile,
} from '../src/view/render-backend.ts';
import type { PageInfo } from '../src/core/types.ts';
import {
  boundedCanvasKitSourceImageKey,
  canvasKitImageCacheKey,
  canvasKitImageContainRect,
  canvasKitImageFillModeContains,
  canvasKitImageFillModeTiles,
  canvasKitImageFillModeStretches,
  canvasKitImagePlacement,
  canvasKitImageSourceRect,
  HWPUNIT_PER_PIXEL,
} from '../src/view/canvaskit/image-replay.ts';
import { imageCropScale, imageCropSelectionIsEmpty, imageCropSourceRect } from '../src/view/image-crop-scale.ts';
import {
  CANVASKIT_REPLAY_PLANES,
  layerPaintOpReplayPlane,
  renderLayerReplayPlane,
} from '../src/view/canvaskit/replay-plane.ts';
import { isExpectedCanvasKitUnsupportedOp } from '../src/view/canvaskit/diagnostics.ts';
import type { LayerInfo, LayerPaintOp } from '../src/core/types.ts';
import { glyphOutlinePayloadResourceKey, glyphOutlinePayloadStatus } from '../src/view/glyph-outline-payload-status.ts';
import { collectVectorRawSvgDataUrls } from '../src/view/raw-svg-prefetch.ts';
import {
  canvasKitCanonicalClipEnabled,
  canvasKitCanonicalClipRect,
} from '../src/view/canvaskit/clip-replay.ts';

test('CanvasKit applies producer-published clip geometry verbatim', () => {
  const xywh = (x: number, y: number, width: number, height: number) => ({ x, y, width, height });
  assert.deepEqual(
    canvasKitCanonicalClipRect({ x: 10, y: 20, width: 88, height: 40 }, xywh),
    { x: 10, y: 20, width: 88, height: 40 },
    'marked Body width must stay 88 instead of receiving another 48px pad',
  );
  assert.deepEqual(
    canvasKitCanonicalClipRect({ x: 3, y: 4, width: 25, height: 16 }, xywh),
    { x: 3, y: 4, width: 25, height: 16 },
    'non-Body clips must remain unchanged',
  );
});

test('CanvasKit honors the canonical clip enable switch', () => {
  assert.equal(canvasKitCanonicalClipEnabled(false, true), false);
  assert.equal(canvasKitCanonicalClipEnabled(undefined, false), false);
  assert.equal(canvasKitCanonicalClipEnabled(undefined, undefined), true);
});

test('render backend resolver keeps Canvas2D as the compatibility default and accepts explicit aliases', () => {
  assert.equal(resolveRenderBackend(''), 'canvas2d');
  assert.equal(resolveRenderBackend('?renderer=auto'), 'auto');
  assert.equal(resolveRenderBackend('?renderer=canvas'), 'canvas2d');
  assert.equal(resolveRenderBackend('?renderer=canvas2d'), 'canvas2d');
  assert.equal(resolveRenderBackend('?renderer=canvaskit'), 'canvaskit');
  assert.equal(resolveRenderBackend('?renderer=skia'), 'canvaskit');
});

test('render backend resolver reports invalid explicit values and keeps URL opt-ins ephemeral', () => {
  const originalStorage = (globalThis as { localStorage?: unknown }).localStorage;
  (globalThis as { localStorage?: unknown }).localStorage = {
    getItem: () => 'canvaskit',
    setItem: () => undefined,
  };
  try {
    assert.equal(resolveRenderBackend(''), 'canvas2d');
    assert.deepEqual(resolveRenderBackendRequest(''), {
      backend: 'canvas2d',
      source: 'default',
    });
    assert.deepEqual(resolveRenderBackendRequest('?renderer=auto'), {
      backend: 'auto',
      source: 'url',
      requested: 'auto',
    });
    assert.deepEqual(resolveRenderBackendRequest('?renderer=canvaskit'), {
      backend: 'canvaskit',
      source: 'url',
      requested: 'canvaskit',
    });
    assert.deepEqual(resolveRenderBackendRequest('?renderer=unknown'), {
      backend: 'canvas2d',
      source: 'url',
      requested: 'unknown',
      unsupportedReason: 'unsupportedRenderBackend',
    });
  } finally {
    (globalThis as { localStorage?: unknown }).localStorage = originalStorage;
  }
});

test('render backend module does not expose a persistent CanvasKit opt-in path', () => {
  const source = readFileSync(new URL('../src/view/render-backend.ts', import.meta.url), 'utf8');
  assert.equal(source.includes('rhwp.renderBackend'), false);
  assert.equal(source.includes('persistRenderBackend'), false);
});

test('render scale mirrors the Rust canvas lower bound at low zoom', () => {
  const pageInfo = { width: 1122.5, height: 1587.4 } as PageInfo;

  assert.equal(clampRenderScale(pageInfo, 0.1), 0.25);
  assert.equal(clampRenderScale(pageInfo, 0.2), 0.25);
  assert.equal(clampRenderScale(pageInfo, 0.5), 0.5);
});

test('CanvasKit readiness classification keeps new diagnostic suffixes unexpected', () => {
  for (const expected of [
    'glyphOutline:unsupportedColorGlyph',
    'imageEffect:grayScale',
  ]) {
    assert.equal(isExpectedCanvasKitUnsupportedOp(expected), true, expected);
  }
  for (const unexpected of [
    'glyphOutline:replayInvariant',
    'imageEffect:futureEffect',
    'textRun:verticalText',
    'textRun:newCoverageGap',
    'renderPage',
    'unknown',
  ]) {
    assert.equal(isExpectedCanvasKitUnsupportedOp(unexpected), false, unexpected);
  }
});

test('CanvasKit mode resolver exposes default and conservative compat direct modes', () => {
  assert.equal(resolveCanvasKitRenderMode(''), 'default');
  assert.equal(resolveCanvasKitRenderMode('?canvaskitMode=compat'), 'compat');
  assert.equal(resolveCanvasKitRenderMode('?skiaMode=compatibility'), 'compat');
  assert.equal(resolveCanvasKitRenderMode('?canvaskitMode=overlay'), 'default');
  assert.deepEqual(resolveCanvasKitRenderModeRequest('?canvaskitMode=compat'), {
    mode: 'compat',
    source: 'url',
    requested: 'compat',
  });
  assert.deepEqual(resolveCanvasKitRenderModeRequest('?canvaskitMode=overlay'), {
    mode: 'default',
    source: 'url',
    requested: 'overlay',
    unsupportedReason: 'unsupportedCanvasKitMode',
  });
});

test('CanvasKit mode request reports storage selection and lets URL override it', () => {
  const originalStorage = (globalThis as { localStorage?: unknown }).localStorage;
  (globalThis as { localStorage?: unknown }).localStorage = {
    getItem: (key: string) => key === 'rhwp.canvaskitMode' ? 'compat' : null,
    setItem: () => undefined,
  };
  try {
    assert.deepEqual(resolveCanvasKitRenderModeRequest(''), {
      mode: 'compat',
      source: 'storage',
      requested: 'compat',
    });
    assert.deepEqual(resolveCanvasKitRenderModeRequest('?canvaskitMode=default'), {
      mode: 'default',
      source: 'url',
      requested: 'default',
    });
  } finally {
    (globalThis as { localStorage?: unknown }).localStorage = originalStorage;
  }
});

test('CanvasKit surface resolver records unsupported requests without throwing', () => {
  assert.deepEqual(resolveCanvasKitSurfaceRequest('?canvaskitSurface=webgpu'), {
    preference: 'webgpu',
    requested: 'webgpu',
  });
  assert.deepEqual(resolveCanvasKitSurfaceRequest('?canvaskitSurface=cpu'), {
    preference: 'software',
    requested: 'cpu',
  });
  assert.deepEqual(resolveCanvasKitSurfaceRequest('?canvaskitSurface=metal'), {
    preference: 'auto',
    requested: 'metal',
    unsupportedReason: 'unsupportedSurfaceBackend',
  });
});

test('render profile resolver keeps screen as the stable browser default', () => {
  assert.equal(resolveRenderProfile(''), 'screen');
  assert.equal(resolveRenderProfile('?renderProfile=fast-preview'), 'fastPreview');
  assert.equal(resolveRenderProfile('?profile=print'), 'print');
  assert.equal(resolveRenderProfile('?profile=highQuality'), 'highQuality');
});

test('CanvasKit renderer source does not introduce Canvas2D overlay replay', () => {
  const source = readFileSync(new URL('../src/view/canvaskit-renderer.ts', import.meta.url), 'utf8');
  assert.equal(source.includes("getContext('2d')"), false);
  assert.equal(source.includes('renderPageToCanvas'), false);
  assert.equal(source.includes('rhwpOverlay'), false);
});

test('CanvasKit text replay preserves LayerTree positions for regular runs', () => {
  const source = readFileSync(new URL('../src/view/canvaskit-renderer.ts', import.meta.url), 'utf8');
  assert.match(source, /if \(hasLayoutPositions\) \{[\s\S]*?canvas\.drawGlyphs\(/);
  assert.doesNotMatch(source, /needsPreservedAdvances && hasLayoutPositions/);
});

test('CanvasKit text replay uses positioned fallback glyphs and external text visuals', () => {
  const source = readFileSync(new URL('../src/view/canvaskit-renderer.ts', import.meta.url), 'utf8');
  assert.match(codeOnly(source), /const candidateFonts = \[font\][\s\S]*?selectedFontIndices[\s\S]*?canvas\.drawGlyphs/);
  assert.match(source, /case 'charOverlap':\s+this\.renderCharOverlap/);
  assert.match(source, /case 'textControlMark':\s+this\.renderTextControlMark/);
  assert.match(source, /case 'tabLeader':\s+this\.renderTabLeader/);
  assert.match(source, /case 'textDecoration':\s+this\.renderTextDecoration/);
  assert.doesNotMatch(source, /case 'charOverlap':[\s\S]{0,200}unsupportedOps\.add\(op\.type\)/);
});

test('CanvasKit auto preflight permits text marks and structural control markers', () => {
  const source = readFileSync(new URL('../src/main.ts', import.meta.url), 'utf8');
  assert.doesNotMatch(source, /viewOption:showParagraphMarks/);
  assert.doesNotMatch(source, /viewOption:showControlCodes/);
});

test('CanvasKit contains malformed images and bounds both decode caches', () => {
  const source = readFileSync(new URL('../src/view/canvaskit-renderer.ts', import.meta.url), 'utf8');
  const admissionSource = readFileSync(
    new URL('../src/view/canvaskit/image-header.ts', import.meta.url),
    'utf8',
  );
  assert.match(source, /try \{\s*image = this\.canvasKit\.MakeImageFromEncoded/);
  assert.match(source, /image:decodeFailed/);
  assert.match(codeOnly(source), /MAX_IMAGE_CACHE_ENTRIES = 128/);
  assert.match(codeOnly(source), /MAX_IMAGE_FAILURE_CACHE_ENTRIES = 128/);
  assert.match(source, /replayableEncodedImageHeader\(bytes\)/);
  assert.match(codeOnly(admissionSource), /CANVASKIT_MAX_IMAGE_DIMENSION = 8192/);
  assert.match(codeOnly(admissionSource), /CANVASKIT_MAX_DECODED_IMAGE_PIXELS = 32 \* 1024 \* 1024/);
  assert.match(codeOnly(source), /MAX_IMAGE_CACHE_PIXELS = 64 \* 1024 \* 1024/);
  assert.match(source, /oldest\?\.image\.delete\?\.\(\)/);
  assert.match(source, /'base64DecodeFailed'/);
  assert.match(source, /'encodedImageRejected'/);
  assert.match(source, /'decodedDimensionsMismatch'/);
  assert.match(source, /imageFailureCacheHits/);
  assert.match(source, /generation !== this\.documentGeneration/);
  assert.match(source, /resetDocumentResources\(\): void/);
});

test('CanvasKit translates a present missing-picture op without a profile gate', () => {
  const source = readFileSync(new URL('../src/view/canvaskit-renderer.ts', import.meta.url), 'utf8');
  const code = codeOnly(source);
  const placeholder = code.slice(code.indexOf('private renderPlaceholder('), code.indexOf('private drawStyledShape('));
  assert.match(placeholder, /private renderPlaceholder\(canvas: SkCanvas, op: LayerPlaceholderOp\): void/);
  assert.match(placeholder, /op\.kind === 'missingPicture'/);
  // Other paint operations may use the print profile. Missing-picture replay
  // itself has no profile input and must keep its geometry in every profile.
  assert.doesNotMatch(placeholder, /profile === 'print' \|\| profile === 'highQuality'/);
  assert.match(codeOnly(source), /this\.renderPlaceholder\(canvas, op\)/);
  assert.match(codeOnly(source), /MAX_PLACEHOLDER_DASH_SEGMENTS_PER_AXIS = 2048/);
  assert.match(source, /\.every\(Number\.isFinite\)/);
});

test('CanvasKit form replay consumes validated producer drawing rather than deriving control geometry', () => {
  const source = readFileSync(new URL('../src/view/canvaskit-renderer.ts', import.meta.url), 'utf8');
  assert.match(codeOnly(source), /formDrawingReplayRejection\(op\)/);
  assert.match(codeOnly(source), /const drawing = op\.drawing!/);
  assert.match(codeOnly(source), /x: label\.x, y: label\.baseline/);
});

test('PageLayerTree bridge verifies the returned profile instead of relabeling it', () => {
  const source = readFileSync(new URL('../src/core/wasm-bridge.ts', import.meta.url), 'utf8');
  assert.match(source, /if \(tree\.profile !== profile\)/);
  assert.match(source, /PageLayerTree profile 불일치/);
  assert.doesNotMatch(source, /tree\.profile = profile/);
});

test('CanvasKit replay planes match native Skia direct z-order contract', () => {
  assert.deepEqual(
    [...CANVASKIT_REPLAY_PLANES],
    ['background', 'behindText', 'flow', 'inFrontOfText'],
  );
});

test('CanvasKit replay plane helper classifies PageLayerTree ops by wrap', () => {
  const bbox = { x: 0, y: 0, width: 10, height: 10 };
  const cases: Array<[LayerPaintOp, string]> = [
    [{ type: 'pageBackground', bbox }, 'background'],
    [{ type: 'image', bbox, wrap: 'behindText' }, 'behindText'],
    [{ type: 'image', bbox, wrap: 'inFrontOfText' }, 'inFrontOfText'],
    [{ type: 'image', bbox, wrap: 'topAndBottom' }, 'flow'],
    [{ type: 'image', bbox }, 'flow'],
    [{ type: 'textRun', bbox, text: 'flow' }, 'flow'],
    [{ type: 'rectangle', bbox, style: { fillColor: '#ff0000' } }, 'flow'],
  ];

  for (const [op, expected] of cases) {
    assert.equal(layerPaintOpReplayPlane(op), expected, op.type);
  }
});

test('CanvasKit replay plane helper lets LayerNode metadata override non-image ops', () => {
  const bbox = { x: 0, y: 0, width: 10, height: 10 };
  const rect: LayerPaintOp = { type: 'rectangle', bbox, style: { fillColor: '#ff0000' } };
  const behind: LayerInfo = { textWrap: 'behindText', zOrder: 1, stableIndex: 1 };
  const front: LayerInfo = { textWrap: 'inFrontOfText', zOrder: 2, stableIndex: 2 };
  const flow: LayerInfo = { textWrap: 'topAndBottom', zOrder: 3, stableIndex: 3 };

  assert.equal(renderLayerReplayPlane(behind), 'behindText');
  assert.equal(renderLayerReplayPlane(front), 'inFrontOfText');
  assert.equal(renderLayerReplayPlane(flow), 'flow');
  assert.equal(layerPaintOpReplayPlane(rect, behind), 'behindText');
  assert.equal(layerPaintOpReplayPlane(rect, front), 'inFrontOfText');
});

test('CanvasKit replay plane caps master-page layers at behindText (#2318)', () => {
  // 한컴 의미론: 바탕쪽 개체의 textWrap 은 바탕쪽 내부 순서에만 적용되고
  // 바탕쪽 전체는 본문 뒤에 깔린다. masterPage provenance 가 있으면
  // front/flow 분류를 behindText 로 상한 고정한다 (rust cap_master_page_plane 동일 계약).
  const bbox = { x: 0, y: 0, width: 10, height: 10 };
  const rect: LayerPaintOp = { type: 'rectangle', bbox, style: { fillColor: '#ff0000' } };
  const image: LayerPaintOp = { type: 'image', bbox, wrap: 'inFrontOfText' };
  const pageBg: LayerPaintOp = { type: 'pageBackground', bbox };

  const masterFront: LayerInfo = {
    textWrap: 'inFrontOfText', zOrder: 1, stableIndex: 1, masterPage: true,
  };
  const masterPlain: LayerInfo = { textWrap: null, zOrder: 0, stableIndex: 0, masterPage: true };
  const masterBehind: LayerInfo = {
    textWrap: 'behindText', zOrder: 1, stableIndex: 1, masterPage: true,
  };

  // 바탕쪽 글상자(글 앞으로) → behindText 로 cap (shortcut.hwp 재현 형상)
  assert.equal(renderLayerReplayPlane(masterFront), 'behindText');
  assert.equal(layerPaintOpReplayPlane(rect, masterFront), 'behindText');
  assert.equal(layerPaintOpReplayPlane(image, masterFront), 'behindText');
  // 바탕쪽 텍스트(layer 상속, wrap 없음) → flow 가 아니라 behindText
  assert.equal(layerPaintOpReplayPlane(rect, masterPlain), 'behindText');
  // 이미 behindText 인 바탕쪽 개체는 그대로
  assert.equal(renderLayerReplayPlane(masterBehind), 'behindText');
  // pageBackground 는 cap 대상 아님
  assert.equal(layerPaintOpReplayPlane(pageBg, masterFront), 'background');
  // masterPage 미표시 layer 는 기존 분류 유지
  const bodyFront: LayerInfo = { textWrap: 'inFrontOfText', zOrder: 1, stableIndex: 1 };
  assert.equal(renderLayerReplayPlane(bodyFront), 'inFrontOfText');
});

test('CanvasKit renderer source replays the root once per replay plane', () => {
  const source = readFileSync(new URL('../src/view/canvaskit-renderer.ts', import.meta.url), 'utf8');
  assert.match(codeOnly(source), /for \(const replayPlane of CANVASKIT_REPLAY_PLANES\)/);
  assert.match(source, /layerPaintOpReplayPlane\(op,\s*activeLayer\) !== replayPlane/);
});

test('PageRenderer uses filtered canvas layers for background, behind, and front planes', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  assert.match(source, /createOrReuseFilteredCanvasLayer\(\s*pageIdx,\s*canvas,\s*renderScale,\s*'background'/);
  assert.match(source, /createOrReuseFilteredCanvasLayer\(\s*pageIdx,\s*canvas,\s*renderScale,\s*'behind'/);
  assert.match(source, /createOrReuseFilteredCanvasLayer\(\s*pageIdx,\s*canvas,\s*renderScale,\s*'front'/);
  assert.match(source, /createFilteredCanvasLayer\(\s*pageIdx,\s*sourceCanvas,\s*renderScale,\s*layerKind,/);
  assert.match(source, /layer\.style\.background\s*=\s*'transparent'/);
  // [#5763] 트리 폴백 경로도 flow-static 가림 판정을 함께 누적한다.
  assert.match(source, /collectLayerPlaneSummary\(root,\s*summary,\s*null,\s*\{\s*opaqueFlowFills:\s*\[\]\s*\}\)/);
});

test('[#5763] PageRenderer skips the flow-static split when an opaque flow fill sits under a flow image', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  // 요약에 판정 필드가 있고, 분리 결정이 그 값을 본다.
  assert.match(source, /flowStaticOccluded: boolean;/);
  assert.match(source, /!layers\.flowStaticOccluded/);
  // 좁은 질의(WASM 요약)에서 읽고, 없으면(구형 WASM) 종전대로 분리를 허용한다.
  assert.match(source, /wrapper\.flowStaticOccluded === true/);
  // 캐시 서명에 포함돼야 판정이 바뀌었을 때 재계산된다.
  assert.match(source, /flowStaticOccluded \? 1 : 0/);
  // 트리 폴백도 같은 규칙(불투명 채우기 → 겹치는 그림)을 쓴다.
  assert.match(source, /function opaqueFlowFillBbox\(/);
  assert.match(source, /scan\.opaqueFlowFills\.some\(/);
});

test('CanvasKit은 공통 인쇄 종이의 소수 경계를 보존하고 편집 좌표는 원본으로 전달한다', () => {
  const pageRenderer = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  const compareResult = readFileSync(new URL('../src/ui/compare-result-window.ts', import.meta.url), 'utf8');

  // 제품 메서드를 그대로 실행한다. 조판 종이와 실제 인쇄 종이가 다른 경우도
  // 포함해, 변수 이름이 아니라 표면의 우·하단 보존과 원본 좌표 전달을 검사한다.
  const start = pageRenderer.indexOf('  private renderPageCanvasKit(');
  const end = pageRenderer.indexOf('\n  /**', start);
  assert(start >= 0 && end > start);
  const executable = stripTypeScriptTypes(
    `class Renderer {\n${pageRenderer.slice(start, end)}\n}`,
    { mode: 'strip' },
  );
  const Renderer = new Function(`${executable}\nreturn Renderer;`)();
  const cases = [
    { profile: 'screen', layout: [100.25, 200.125], paper: [100.25, 200.125], scale: 1, pixels: [101, 201] },
    { profile: 'print', layout: [100.25, 200.125], paper: [300.125, 400.25], scale: 1.5, pixels: [451, 601] },
    { profile: 'print', layout: [300, 500], paper: [100.25, 200.125], scale: 2, pixels: [201, 401] },
  ];
  for (const item of cases) {
    const pageInfo = { width: item.layout[0], height: item.layout[1] };
    const tree = { pageWidth: item.paper[0], pageHeight: item.paper[1] };
    const canvas = { width: 0, height: 0, parentElement: null };
    const renderer = new Renderer();
    renderer.renderProfile = item.profile;
    renderer.canvaskitDiagnosticsByPage = new Map();
    renderer.imageRetryCounts = new Map();
    renderer.cancelReRender = () => {};
    renderer.wasm = {
      getPageInfo: (page: number) => { assert.equal(page, 7); return pageInfo; },
      getPageLayerTreeObject: (page: number, profile: string) => {
        assert.equal(page, 7);
        assert.equal(profile, item.profile);
        return tree;
      },
    };
    let rendered = false;
    renderer.canvaskitRenderer = {
      diagnostics: () => ({}),
      recordRenderFailure: (error: unknown) => { throw error; },
      renderPage: (paint: unknown, target: unknown, scale: number, editPage: unknown) => {
        assert.equal(paint, tree);
        assert.equal(target, canvas);
        assert.equal(scale, item.scale);
        assert.equal(editPage, pageInfo);
        assert.deepEqual([canvas.width, canvas.height], item.pixels, item.profile);
        rendered = true;
        return canvas;
      },
    };
    assert.equal(renderer.renderPageCanvasKit(7, canvas, item.scale), canvas);
    assert(rendered);
  }
  assert.match(compareResult, /canvas\.width\s*=\s*Math\.max\(1,\s*Math\.ceil\(info\.width \* scale\)\)/);
  assert.match(compareResult, /canvas\.height\s*=\s*Math\.max\(1,\s*Math\.ceil\(info\.height \* scale\)\)/);
});

test('PageRenderer prefers lightweight overlay summary before full PageLayerTree fallback', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  assert.match(source, /getLayerPlaneSummaryFromOverlayImages\(pageIdx\)/);
  assert.match(source, /if \(overlaySummary\) \{/);
  assert.match(source, /this\.layerSummaryCache\.set\(pageIdx,\s*\{ key: cacheKey,\s*summary: overlaySummary \}\)/);
  assert.match(source, /this\.wasm\.getPageOverlayImages\(pageIdx\)/);
  assert.match(source, /getLayerPlaneSummaryFromTree\(pageIdx\)/);
  assert.match(source, /this\.layerSummaryCache\.set\(pageIdx,\s*\{ key: cacheKey,\s*summary: treeSummary \}\)/);
  assert.match(source, /this\.wasm\.getPageLayerTree\(pageIdx\)/);
  assert.match(codeOnly(source), /typeof wrapper\?\.hasBehind !== 'boolean'/);
  assert.match(codeOnly(source), /const rawSvgCount = finiteCount\(wrapper\.rawSvgCount\)/);
  assert.match(codeOnly(source), /const flowImageCount =/);
  assert.match(codeOnly(source), /const flowRawSvgCount =/);
  assert.match(source, /flowStaticCount/);
});

test('PageRenderer skips full flow-image JSON when the summary has no flow images', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  assert.match(source, /reuseStaticFlow && layers\.flowImageCount > 0/);
  assert.match(source, /\? this\.getFlowImagePaintOps\(pageIdx\)/);
});

test('CanvasView forwards text-edit invalidation as static overlay reuse context', () => {
  const source = readFileSync(new URL('../src/view/canvas-view.ts', import.meta.url), 'utf8');
  assert.match(source, /type PageRenderContext/);
  assert.match(codeOnly(source), /reason === 'text-edit'/);
  assert.match(source, /allowStaticOverlayReuse:\s*true/);
  assert.match(source, /allowStaticOverlayReuse:\s*false/);
  assert.match(source, /renderCanvas\(pageIndex,\s*canvas,\s*renderContext\)/);
  assert.match(source, /renderPage\(pageIdx,\s*canvas,\s*renderScale,\s*zoom,\s*dpr,\s*renderContext,\s*preparedTree\)/);
});

test('#3137 stable text edit forwards a validated focused patch to partial Canvas replay', () => {
  const canvasView = readFileSync(new URL('../src/view/canvas-view.ts', import.meta.url), 'utf8');
  const pageRenderer = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  const wasmBridge = readFileSync(new URL('../src/core/wasm-bridge.ts', import.meta.url), 'utf8');

  assert.match(canvasView, /'focusedPagePatch' in payload/);
  assert.match(canvasView, /candidate\.pageIndex !== pageIndex/);
  assert.match(canvasView, /\.\.\.\(validFocusedPagePatch \? \{ focusedPagePatch: validFocusedPagePatch \} : \{\}\)/);
  assert.match(pageRenderer, /context\.focusedPagePatch\?\.pageIndex === pageIdx/);
  assert.match(
    pageRenderer,
    /this\.renderFocusedPagePatch\(pageIdx,\s*canvas,\s*renderScale,\s*displayScale,\s*context\)/,
  );
  assert.match(pageRenderer, /layers\.imageCount > 0 \|\| layers\.rawSvgCount > 0/);
  assert.match(pageRenderer, /this\.wasm\.renderPagePatchToCanvasFiltered\(/);
  assert.match(wasmBridge, /renderPagePatchToCanvasFilteredWithProfile/);
});

test('CanvasView coalesces text-edit invalidations before rerendering a page', () => {
  const source = readFileSync(new URL('../src/view/canvas-view.ts', import.meta.url), 'utf8');
  assert.match(source, /pendingTextEditRefreshes = new Map<number,\s*PageRenderContext>\(\)/);
  assert.match(source, /textEditRefreshRafId: number \| null = null/);
  assert.match(source, /scheduleTextEditPageRefresh\(pageIndex,\s*renderContext\)/);
  assert.match(source, /requestAnimationFrame\(\(\) => \{/);
  assert.match(source, /Array\.from\(this\.pendingTextEditRefreshes\.entries\(\)\)/);
  assert.match(source, /this\.refreshInvalidatedPageNow\(pendingPageIndex,\s*pendingContext\)/);
  assert.match(source, /cancelPendingTextEditRefresh\(pageIndex\)/);
  assert.match(source, /cancelAnimationFrame\(this\.textEditRefreshRafId\)/);
});

test('CanvasView verifies reused static layers after text-edit idle', () => {
  const source = readFileSync(new URL('../src/view/canvas-view.ts', import.meta.url), 'utf8');
  assert.match(source, /TEXT_EDIT_STATIC_LAYER_VERIFY_DELAY_MS/);
  assert.match(source, /textEditStaticLayerVerifyTimers = new Map<number,\s*ReturnType<typeof setTimeout>>\(\)/);
  assert.match(source, /needsTextEditStaticLayerVerification/);
  assert.match(source, /scheduleTextEditStaticLayerVerification\(pageIdx\)/);
  assert.match(source, /cancelTextEditStaticLayerVerification\(pageIndex\)/);
  assert.match(source, /refreshInvalidatedPageNow\(pageIndex,\s*\{\s*reason:\s*'unknown',\s*allowStaticOverlayReuse:\s*false\s*\}\)/);
});

test('PageRenderer reuses static overlay canvases only when the overlay key matches', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  assert.match(source, /export interface PageRenderContext/);
  assert.match(source, /export interface PageRenderResult/);
  assert.match(source, /needsTextEditStaticLayerVerification/);
  assert.match(codeOnly(source), /context\.reason === 'text-edit' && context\.allowStaticOverlayReuse === true/);
  assert.match(source, /if \(!allowReuse\) \{/);
  assert.match(source, /this\.removePageLayers\(parent,\s*pageIdx\);/);
  assert.match(source, /reusableLayer\?\.dataset\.rhwpStaticOverlayKey === key/);
  assert.match(source, /reusableLayer\.width === sourceCanvas\.width/);
  assert.match(source, /reusableLayer\.height === sourceCanvas\.height/);
  assert.match(source, /layer\.dataset\.rhwpStaticOverlayKey = key/);
  assert.match(source, /summary=\$\{summary\.signature\}/);
  assert.match(source, /profile=\$\{this\.renderProfile\}/);
  assert.match(source, /backend=\$\{this\.backend\}/);
});

test('PageRenderer reuses layer summaries on the text-edit fast path', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  assert.match(source, /layerSummaryCache = new Map<number,\s*LayerSummaryCacheEntry>\(\)/);
  assert.match(source, /buildLayerSummaryCacheKey\(pageIdx,\s*canvas,\s*renderScale\)/);
  assert.match(codeOnly(source), /context\.reason === 'text-edit' && context\.allowStaticOverlayReuse === true/);
  assert.match(source, /cached\?\.key === cacheKey/);
  assert.match(source, /return \{ \.\.\.cached\.summary \}/);
  assert.match(source, /rememberLayerPlaneSummary\(pageIdx,\s*canvas,\s*renderScale,\s*layers\)/);
  assert.match(source, /this\.layerSummaryCache\.clear\(\)/);
});

test('PageRenderer splits flow static images before the first Canvas2D flow render', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  assert.match(source, /shouldSplitStaticFlow\(layers\)/);
  assert.match(source, /layers\.flowStaticCount > 0/);
  assert.match(source, /!layers\.hasBehind/);
  assert.match(
    source,
    /renderPageToCanvasFiltered\(\s*pageIdx,\s*canvas,\s*renderScale,\s*'flow-dynamic',\s*this\.renderProfile,\s*\)/,
  );
  assert.match(source, /createOrReuseFilteredCanvasLayer\(\s*pageIdx,\s*canvas,\s*renderScale,\s*'flow-static'/);
  assert.match(source, /this\.flowSplitSupported = false/);
  assert.match(source, /flow-dynamic 렌더 미지원/);
  assert.match(source, /flow-static 지연 재렌더 실패/);
  // RawSvg 차트/OLE는 첫 Canvas2D 렌더에서 이미지 디코드를 시작해야 다음 재렌더에서 보인다.
  assert.match(source, /'flow-static',\s*layers,\s*allowReuse,\s*\)/);
  assert.doesNotMatch(source, /'flow-static',\s*layers,\s*allowReuse,\s*false/);
  assert.match(source, /createOrReuseFlowImageLayer\(/);
  assert.match(source, /usesDomFlowImages \? overlays\.rawSvgCount/);
  // [#3315] DOM <img> 는 생산자가 정한 src 를 그대로 쓴다 — 전체 트리 경로의 data URL 이든
  // 좁은 질의 경로의 신원 키별 object URL 이든 조립부는 분기하지 않는다.
  assert.match(source, /element\.src = image\.src/);
  // [#6954] crop 축척은 CanvasKit 백엔드·rust 와 공유하는 한 함수가 정한다 — 여기에
  // 96dpi 상수를 다시 심으면 백엔드끼리 갈린다(canvas 시각 파리티 게이트가 깨졌다).
  assert.match(codeOnly(source), /imageCropSourceRect\(/);
  assert.doesNotMatch(codeOnly(source), /HWP_UNITS_PER_CSS_PIXEL/);
  // [#6099] 90/270° 프레임은 회전 전 치수로 만들어지므로 crop 사영도 프레임
  // 치수를 받는다.
  assert.match(source, /applyFlowImageCrop\(element, image, displayScale, frameWidth, frameHeight\)/);
});

// [#6099] 90° 회전 그림: image.bbox 는 회전 후 외접 상자다. 프레임을 그 크기로
// 만들고 rotate 를 다시 걸면 이중 회전이 된다 — 프레임은 회전 전 치수(swap)로
// 만들고 같은 중심에서 rotate 해야 한다(2197981: 한글 712×506 vs 503×452 정사각형).
test('PageRenderer builds quarter-turned flow image frames with pre-rotation dims (#6099)', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  assert.match(source, /quarterTurned \? image\.bbox\.height : image\.bbox\.width/);
  assert.match(source, /image\.bbox\.x \+ \(image\.bbox\.width - frameWidth\) \/ 2/);
  assert.match(source, /frameX - \(needsClipWrapper \? visibleBbox\.x : 0\)/);
});

// [#3315] 편집마다 전체 레이어 트리(그림 1장에 6.6MB)를 받던 자리를 좁은 질의가 대체한다.
// 못 쓰는 경우에는 반드시 종전 경로로 되돌아가야 한다 — 조용히 그림을 빠뜨리면 안 된다.
test('PageRenderer prefers the narrow flow-image query and keeps the full-tree fallback', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  assert.match(source, /this\.wasm\.getPageFlowImageOps\(pageIdx\)/);
  assert.match(source, /flowImageOpsFromNarrowQuery\(/);
  assert.match(source, /this\.wasm\.getSourceImageBytes\(k\)/);
  // fallback 경로가 남아 있어야 한다.
  assert.match(source, /this\.wasm\.getPageLayerTree\(pageIdx\)/);
  assert.match(source, /collectFlowImagePaintOps\(/);
  assert.match(source, /private flowImageUrls = new FlowImageUrlCache\(\)/);
});

// [#3315 P1] 그림 키는 문서 안에서만 신원이므로(문서마다 `bin_data_id`·epoch 가 다시 시작)
// 문서가 갈리는 경계에서 캐시를 넘겨야 한다. 그 경계는 캐시가 어느 문서의 것인지 정하는 자리다.
test('PageRenderer hands the flow-image URL cache the document identity at the load boundary', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  const beginStart = source.indexOf('  beginDocument(): void {');
  assert.ok(beginStart >= 0, 'beginDocument 이 있어야 한다');
  const beginBody = source.slice(
    beginStart,
    beginStart + source.slice(beginStart).indexOf('\n  }'),
  );
  assert.match(beginBody, /this\.flowImageUrls\.beginDocument\(/);
  assert.match(beginBody, /digest: this\.wasm\.documentDigest/);
  assert.match(beginBody, /generation: this\.wasm\.documentGeneration/);
});

// [#3315] 회수를 조회 시점에 두면 새 문서가 flow 그림을 한 장도 조회하지 않을 때 옛 문서의
// object URL 이 renderer 수명 내내 남는다. 문서 (재)로드 경계가 캐시에 알려 줘야 한다.
test('CanvasView notifies the renderer of the document boundary', () => {
  const source = readFileSync(new URL('../src/view/canvas-view.ts', import.meta.url), 'utf8');
  const prepareStart = source.indexOf('  prepareDocumentLoad(): void {');
  assert.ok(prepareStart >= 0, 'prepareDocumentLoad 이 있어야 한다');
  const prepareBody = source.slice(
    prepareStart,
    prepareStart + source.slice(prepareStart).indexOf('\n  }'),
  );
  assert.match(
    prepareBody,
    /this\.pageRenderer\.beginDocument\(\)/,
    '문서 교체 경계가 renderer 의 문서 범위 자원을 넘기지 않으면 옛 문서 URL 이 남는다',
  );
});

// [#3315 P1] object URL 캐시를 편집 경로에서 비우면 캐시가 없는 것과 같아진다.
// `invalidateDocumentRevision` 은 renderer decision key 에 묶여 같은 문서 편집마다 불리므로
// (canvas-view.ts 의 `decisionChanged && !changed`), 그 자리에서 회수해서는 안 된다.
test('PageRenderer keeps the flow-image URL cache across edits and releases only on dispose', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  const releaseSites = source.match(/this\.flowImageUrls\.releaseAll\(\)/g) ?? [];
  assert.equal(releaseSites.length, 1, 'releaseAll 은 dispose 한 곳에서만 — 문서 경계는 beginDocument');

  const disposeBody = source.slice(source.indexOf('  dispose(): void {'));
  assert.match(
    disposeBody.slice(0, disposeBody.indexOf('\n  }')),
    /this\.flowImageUrls\.releaseAll\(\)/,
    'dispose 는 URL 을 거둔다',
  );

  const invalidateStart = source.indexOf('  invalidateDocumentRevision(): void {');
  assert.ok(invalidateStart >= 0, 'invalidateDocumentRevision 이 있어야 한다');
  const invalidateBody = source.slice(
    invalidateStart,
    invalidateStart + source.slice(invalidateStart).indexOf('\n  }'),
  );
  assert.doesNotMatch(
    invalidateBody,
    /flowImageUrls/,
    'invalidateDocumentRevision 은 편집마다 불리므로 URL 캐시를 건드리면 안 된다',
  );
});

test('PageRenderer deferred image rerender preserves static layer reuse policy', () => {
  const source = readFileSync(new URL('../src/view/page-renderer.ts', import.meta.url), 'utf8');
  assert.match(source, /interface ReRenderPolicy/);
  assert.match(source, /retrySignature: overlays\.signature/);
  assert.match(source, /reuseStaticFlow/);
  assert.match(source, /reuseStaticOverlay/);
  // [#3315] 재시도 키는 개수·overlay 서명만으로는 그림 **내용** 변화를 못 본다. 문서 신원과
  // 그림 신원 키를 함께 들어야 blanket 리셋 없이 재사용 판정이 성립한다.
  assert.match(codeOnly(source), /const retryKey = this\.buildImageRetryKey\(/);
  const keyBuilder = source.slice(source.indexOf('private buildImageRetryKey('));
  const keyBody = keyBuilder.slice(0, keyBuilder.indexOf('\n  }'));
  assert.match(keyBody, /getPageSourceImageKeys\(pageIdx\)/, '그림 신원 키를 재료로 쓴다');
  assert.match(keyBody, /documentDigest/, '문서 digest 를 재료로 쓴다');
  assert.match(keyBody, /documentGeneration/, '문서 generation 을 재료로 쓴다');
  assert.match(keyBody, /policy\.retrySignature/, 'overlay 서명도 유지한다');
  assert.match(
    keyBody,
    /if \(rawSvgCount > 0\) return null;/,
    'RawSvg는 source-image key와 decoder cache 상태로 판정할 수 없으므로 재사용하지 않는다',
  );
  // 판정 재료가 없으면 재사용하지 않는다 — 안전망을 없애는 쪽으로 작동해서는 안 된다.
  assert.match(
    keyBody,
    /if \(imageKeys === null \|\| documentDigest === null\) return null;/,
    '판정 재료가 없으면 null 로 재사용을 포기해야 한다',
  );
  assert.match(source, /retryKey !== null && this\.imageRetryCounts\.get\(pageIdx\) === retryKey/,
    'null 키로는 재사용 조기 반환이 일어나면 안 된다');
  assert.match(codeOnly(source), /IMAGE_RE_RENDER_FALLBACK_DELAY_MS = 1500/);
  assert.match(source, /RAW_SVG_EARLY_RE_RENDER_DELAYS_MS = \[0, 32, 96, 240\]/);
  assert.match(codeOnly(source), /const job: ReRenderJob/);
  assert.match(source, /if \(rawSvgCount > 0\)/);
  assert.match(source, /earlyRawSvgTimers/);
  assert.match(
    source,
    /this\.prefetchLayerImages\(\s*pageIdx,\s*rawSvgCount,\s*prefetchRequestToken\s*\)/,
  );
  assert.match(source, /if \(decoded\) finish\(\)/);
  assert.equal(source.includes('const delays = [200, 600, 1500]'), false);
  assert.match(source, /this\.reRenderPageCanvases\(pageIdx,\s*canvas,\s*renderScale,\s*policy\)/);
  assert.match(source, /this\.findOverlayLayer\(parent,\s*pageIdx,\s*'flow-static'\)/);
  assert.match(source, /if \(policy\.reuseStaticOverlay\) return/);
});

test('순수 RawSvg 프리페치는 PageLayerTree bbox 계약으로 SVG URL을 만든다', () => {
  const urls: string[] = [];
  collectVectorRawSvgDataUrls({
    root: {
      kind: 'leaf',
      ops: [{
        type: 'rawSvg',
        bbox: { x: 12.5, y: 34.25, width: 56.75, height: 78.5 },
        svg: '<g class="hwp-ooxml-chart"><path d="M0 0"/></g>',
      }],
    },
  }, urls);

  assert.equal(urls.length, 1);
  assert.match(urls[0], /^data:image\/svg\+xml;base64,/);
  const encoded = urls[0].slice(urls[0].indexOf(',') + 1);
  const svg = Buffer.from(encoded, 'base64').toString('utf8');
  assert.equal(
    svg,
    '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
      + 'width="56.750" height="78.500" viewBox="12.500 34.250 56.750 78.500">\n'
      + '<g class="hwp-ooxml-chart"><path d="M0 0"/></g>\n</svg>',
  );

  collectVectorRawSvgDataUrls({
    type: 'rawSvg',
    bbox: { x: 0, y: 0, width: 1, height: 1 },
    svg: '<image href="data:image/png;base64,AA=="/>',
  }, urls);
  assert.equal(urls.length, 1, '단일 그림은 별도 SVG로 감싸지 않는다');
});

test('무늬 그림이 있는 OLE는 표와 글자를 담은 바깥 SVG도 프리페치한다', () => {
  const bbox = { x: 0, y: 0, width: 100, height: 80 };
  const image = '<image xlink:href="data:image/png;base64,AA=="/>';
  const grid = '<g><defs><pattern id="p">' + image + '</pattern></defs>'
    + '<rect width="100" height="80" fill="url(#p)"/><text>납입통지서</text></g>';
  const urls: string[] = [];
  collectVectorRawSvgDataUrls({
    ops: [
      { type: 'rawSvg', bbox, svg: grid },
      { type: 'rawSvg', bbox, svg: image + image },
      { type: 'rawSvg', bbox, svg: '  ' + image + '\n' },
    ],
  }, urls);

  const fragments = urls.map((url) => {
    assert.match(url, /^data:image\/svg\+xml;base64,/);
    const svg = Buffer.from(url.slice(url.indexOf(',') + 1), 'base64').toString('utf8');
    return svg.slice(svg.indexOf('\n') + 1, svg.lastIndexOf('\n'));
  });
  assert.deepEqual(fragments, [grid, image + image]);
});

test('CanvasView gives visible work precedence over deferred prefetch work', () => {
  const source = readFileSync(new URL('../src/view/canvas-view.ts', import.meta.url), 'utf8');
  const scheduler = readFileSync(
    new URL('../src/view/page-render-scheduler.ts', import.meta.url),
    'utf8',
  );
  assert.match(
    codeOnly(source),
    /const visibleWork = deferVisible[\s\S]*?buildVisibleRenderWork[\s\S]*?const prefetchWork = this\.buildPrefetchRenderWork[\s\S]*?pageRenderScheduler\.setDesiredWork/,
  );
  assert.match(scheduler, /if \(this\.visible\.size > 0\) \{[\s\S]*?this\.cancelDeferredTask\(\)/);
  assert.match(scheduler, /const DEFAULT_IDLE_TIMEOUT_MS = 1000/);
  assert.match(scheduler, /requestIdleCallback\?[\s\S]*?requestIdle:/);
  assert.match(scheduler, /runOnePrefetch/);
  assert.match(source, /cancelPendingPrefetch\(\)/);
});

test('CanvasView falls back from failed CanvasKit readiness only for auto requests', () => {
  const source = readFileSync(new URL('../src/view/canvas-view.ts', import.meta.url), 'utf8');
  assert.match(
    source,
    /canvaskitDiagnostics[\s\S]*?!canvaskitDiagnostics\.passesRuntimeReadinessGate[\s\S]*?rendererSession\.isAutoRequest\(\)/,
  );
  assert.match(source, /readinessBlockers\.join\(','\)/);
  assert.match(source, /lastRenderError[\s\S]*?lastUnexpectedUnsupportedOps/);
  assert.doesNotMatch(
    source,
    /getCanvasKitRenderDiagnostics\(pageIdx\)\?\.lastRenderError/,
  );
});

test('ViewportManager coalesces scroll events to one animation frame', () => {
  const source = readFileSync(new URL('../src/view/viewport-manager.ts', import.meta.url), 'utf8');
  assert.match(source, /scrollAnimationFrame: number \| null = null/);
  assert.match(source, /if \(this\.scrollAnimationFrame !== null\) return/);
  assert.match(source, /this\.scrollAnimationFrame = requestAnimationFrame/);
  assert.match(source, /cancelAnimationFrame\(this\.scrollAnimationFrame\)/);
});

test('WasmBridge exposes flow split filtered render layer kinds', () => {
  const source = readFileSync(new URL('../src/core/wasm-bridge.ts', import.meta.url), 'utf8');
  assert.match(source, /'flow-dynamic'/);
  assert.match(source, /'flow-static'/);
});

test('PageLayerTree bridge normalizes canonical build/debug option metadata', () => {
  const source = readFileSync(new URL('../src/core/wasm-bridge.ts', import.meta.url), 'utf8');
  assert.match(source, /buildOptions:\s*\{/);
  assert.match(source, /debugOptions:\s*\{/);
  assert.match(source, /buildOptions\.showTransparentBorders \?\?= outputOptions\.showTransparentBorders \?\? false/);
  assert.match(source, /buildOptions\.clipEnabled \?\?= outputOptions\.clipEnabled \?\? true/);
  assert.match(source, /debugOptions\.debugOverlay \?\?= outputOptions\.debugOverlay \?\? false/);
  assert.match(source, /outputOptions\.showTransparentBorders \?\?= buildOptions\.showTransparentBorders/);
  assert.match(source, /outputOptions\.clipEnabled \?\?= buildOptions\.clipEnabled/);
  assert.match(source, /outputOptions\.debugOverlay \?\?= debugOptions\.debugOverlay/);
});

test('CanvasKit replay bridge fallback keeps compat on direct replay contract', () => {
  const source = readFileSync(new URL('../src/core/wasm-bridge.ts', import.meta.url), 'utf8');
  const method = source.match(/getCanvasKitReplayPlan\([^)]*\): string \{(?<body>[\s\S]*?)\n  \}/);
  assert.ok(method?.groups?.body);
  const fallback = method.groups.body;
  assert.match(fallback, /hiddenCanvas2dOverlayAllowed:\s*false/);
  assert.match(fallback, /directReplayRequired:\s*true/);
  assert.equal(fallback.includes("mode === 'compat'"), false);
  assert.equal(fallback.includes("mode === 'default'"), false);
});

test('CanvasKit image replay cache key includes payload fingerprint with repeated image refs', () => {
  const first = canvasKitImageCacheKey({ imageRef: 7, mime: 'image/png', base64: 'AAAA' });
  const second = canvasKitImageCacheKey({ imageRef: 7, mime: 'image/png', base64: 'BBBB' });
  assert.notEqual(first, second);
  assert.ok((first ?? '').startsWith('ref:7|image/png:4:'));
  assert.match(first ?? '', /:blake3:[0-9a-f]{64}$/);

  const fnvCollisionPngA =
    'iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAFElEQVR4AQEJAPb/ALjHZwCHKJKlEgEDzUwrqc8AAAAASUVORK5CYII=';
  const fnvCollisionPngB =
    'iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAFElEQVR4AQEJAPb/AB3Rhl4tN/FbDzgDg0NfIYUAAAAASUVORK5CYII=';
  assert.equal(fnvCollisionPngA.length, fnvCollisionPngB.length);
  const fnvCollisionA = canvasKitImageCacheKey({
    mime: 'image/png',
    base64: fnvCollisionPngA,
  }, 1);
  const fnvCollisionB = canvasKitImageCacheKey({
    mime: 'image/png',
    base64: fnvCollisionPngB,
  }, 1);
  assert.notEqual(
    fnvCollisionA,
    fnvCollisionB,
    'equal-length payloads that collide under FNV-1a must not share a cache identity',
  );

  const stable = canvasKitImageCacheKey(
    { imageRef: 7, sourceImageKey: 'bin:3:7:src', mime: 'image/png', base64: 'AAAA' },
    11,
  );
  const sameSource = canvasKitImageCacheKey(
    { imageRef: 7, sourceImageKey: 'bin:3:7:src', mime: 'image/png', base64: 'BBBB' },
    11,
  );
  const nextDocument = canvasKitImageCacheKey(
    { imageRef: 7, sourceImageKey: 'bin:3:7:src', mime: 'image/png', base64: 'AAAA' },
    12,
  );
  assert.equal(stable, sameSource, 'producer source key avoids rehashing unchanged image identity');
  assert.equal(stable, 'document:11|source:bin:3:7:src');
  assert.notEqual(stable, nextDocument, 'document generation isolates source and failure caches');

  assert.equal(boundedCanvasKitSourceImageKey(' bin:3:7:src '), ' bin:3:7:src ');
  assert.equal(boundedCanvasKitSourceImageKey('bin:\n3'), null);
  assert.equal(boundedCanvasKitSourceImageKey('x'.repeat(257)), null);
  assert.notEqual(
    canvasKitImageCacheKey(
      { sourceImageKey: ' bin:3:7:src ', mime: 'image/png', base64: 'AAAA' },
      11,
    ),
    stable,
    'opaque source identities must not be trimmed into cache collisions',
  );
  assert.ok(
    canvasKitImageCacheKey(
      { imageRef: 'x'.repeat(257), mime: 'image/png', base64: 'AAAA' },
      11,
    )?.includes('image/png:4:'),
    'unbounded resource labels should fall back to the bounded payload fingerprint',
  );
  assert.ok(
    canvasKitImageCacheKey(
      { imageRef: 7, mime: 'x'.repeat(129), base64: 'AAAA' },
      11,
    )?.includes('application/octet-stream:4:'),
    'unbounded MIME labels should not be copied into cache keys',
  );
});

// [#6954] `originalSizeHu` 가 없는 그림에서 SVG 와 같은 창을 잘라 온다.
//
// 종전에는 곧장 `HWPUNIT_PER_PIXEL`(96dpi 상수 가정)로 떨어졌다. rust 는 #3239 에서
// 그 고정 폴백이 비-96dpi 스캔을 확대·절단시킨다는 것을 실측하고 **crop 의
// right/bottom 을 원본 전체 범위로 읽는 적응식**을 사이에 넣었는데, studio 만 그대로
// 남아 있었다.
test('CanvasKit image crop source follows the same HWPUNIT crop scale as SVG replay', () => {
  // #5731 한컴2020 정본은 역전된 높이 선택에서 원본 전체를 복원하지 않는다.
  assert.equal(imageCropSelectionIsEmpty({ left: 0, top: 72900, right: 2096, bottom: 21632 }), true);
  assert.equal(imageCropSelectionIsEmpty({ left: 0, top: 0, right: 100, bottom: 100 }), false);
  assert.equal(imageCropSelectionIsEmpty(null), false);
  // 기준 전체 크기가 없는 끝점은 무-crop이라는 증거가 아니다.
  // 공통 단위로 환산한 창은 저장 crop의 종횡비를 유지한다.
  const selection = canvasKitImageSourceRect(2320, 354, { left: 0, top: 0, right: 102366, bottom: 26580 });
  assert.ok(selection);
  assert.equal(selection.height, 354);
  assert.ok(selection.width > 0 && selection.width < 2320);
  assert.ok(Math.abs(selection.width / selection.height - 102366 / 26580) < 1e-9);
  // 명시적 전체 기준 크기는 종횡비 추정 없이 두 축의 전 범위를 보존한다.
  assert.equal(canvasKitImageSourceRect(2320, 354, { left: 0, top: 0, right: 174000, bottom: 26580 }, [174000, 26580]), null);

  // 156627451 1쪽 ② 로고 — 두 축을 모두 자른 그림. #6954 는 여기에 적응 배율을 써서
  // `x 104.05 / w 739.95` 를 고정했지만, 두 축 모두 crop 이 0 에서 시작하지 않으므로
  // `right`/`bottom` 은 전체 범위가 아니다(#7015). 한컴 2020 PDF(`pdf/156627451-…-2020.pdf`)
  // 1쪽 로고의 잉크 폭은 140.50px 이고 75 HU/px 창으로 그린 Native SVG 도 140.50px 이다(#7525).
  const logo = canvasKitImageSourceRect(844, 342, {
    left: 6947, top: 2777, right: 56348, bottom: 24865,
  });
  assert.ok(logo);
  assert.ok(Math.abs(logo.x - 92.63) < 0.01, `x=${logo.x}`);
  assert.ok(Math.abs(logo.y - 37.03) < 0.01, `y=${logo.y}`);
  assert.ok(Math.abs(logo.width - 658.68) < 0.01, `width=${logo.width}`);
  assert.ok(Math.abs(logo.height - 294.51) < 0.01, `height=${logo.height}`);

  // right/bottom 을 못 쓰면 종전대로 96dpi 가정으로 떨어진다.
  const degenerate = canvasKitImageSourceRect(200, 100, {
    left: 750, top: 0, right: 0, bottom: 0,
  });
  assert.equal(degenerate, null);
});

// [#6954] canvas2d(DOM) 백엔드와 CanvasKit 백엔드가 **같은 축척 함수**를 쓴다.
//
// 둘이 각자 폴백을 갖고 있어 갈렸다 — CanvasKit 만 고쳤을 때 `pic-crop-01` 의 배너가
// 두 백엔드에서 다르게 그려져 canvas 시각 파리티 게이트(image-crop)가 깨졌다.
// 이 시험은 `imageCropScale` 이 rust `compute_image_crop_src` 의 사슬과 같은지,
// 그리고 CanvasKit 경로가 그 함수의 결과를 그대로 쓰는지를 함께 고정한다.
test('image crop scale follows the rust fallback chain for both studio backends', () => {
  // ① imgDim 이 있으면 그것 — 축은 전체 좌표 범위를 디코딩 크기에 대응시킨다.
  assert.deepEqual(
    imageCropScale([144000, 81000], { left: 0, top: 0, right: 144000, bottom: 81000 }, 192, 108),
    { scaleX: 750, scaleY: 750 },
  );

  // ② imgDim 이 없으면 zero-origin 끝점의 후보로 공통 길이 단위를 유지한다.
  // #3239 200dpi 스캔 — 두 축 모두 자르지 않았으므로 두 축 모두 적응 배율(36 HU/px).
  const adaptive = imageCropScale(null, { left: 0, top: 0, right: 59520, bottom: 84240 }, 1654, 2340);
  assert.equal(adaptive.scaleX, 7200 / 200);
  assert.equal(adaptive.scaleY, 7200 / 200);
  assert.ok(adaptive.scaleX < HWPUNIT_PER_PIXEL, `scaleX=${adaptive.scaleX}`);

  // 한 축만 후보로 사용할 수 있으면 그 배율을 두 축에 쓴다(30442 3쪽: x 축 75.0).
  const oneAxis = imageCropScale(null, { left: 0, top: 20745, right: 88560, bottom: 45453 }, 1181, 945);
  assert.ok(Math.abs(oneAxis.scaleX - 88560 / 1181) < 1e-9);
  assert.equal(oneAxis.scaleY, oneAxis.scaleX);
  const otherAxis = imageCropScale(null, { left: 20745, top: 0, right: 45453, bottom: 47250 }, 945, 945);
  assert.equal(otherAxis.scaleX, 50);
  assert.equal(otherAxis.scaleY, 50);

  // 두 축 모두 잘렸으면 전체 범위를 확인할 축이 없어 ③으로 떨어진다.
  assert.deepEqual(
    imageCropScale(null, { left: 6947, top: 2777, right: 56348, bottom: 24865 }, 844, 342),
    { scaleX: HWPUNIT_PER_PIXEL, scaleY: HWPUNIT_PER_PIXEL },
  );

  // ③ 둘 다 못 쓰면 96dpi 가정.
  assert.deepEqual(
    imageCropScale(null, { left: 0, top: 0, right: 0, bottom: 0 }, 200, 100),
    { scaleX: HWPUNIT_PER_PIXEL, scaleY: HWPUNIT_PER_PIXEL },
  );
  assert.deepEqual(
    imageCropScale([0, 0], { left: 0, top: 0, right: -1, bottom: -1 }, 200, 100),
    { scaleX: HWPUNIT_PER_PIXEL, scaleY: HWPUNIT_PER_PIXEL },
  );

  // 한 축만 유효한 imgDim 은 rust 와 같이 **쌍으로** 버린다 — 섞으면 원본에 없는 사영이
  // 된다. 여기서는 ②로 내려가 두 축 모두 crop 범위를 쓴다.
  assert.deepEqual(
    imageCropScale([144000, 0], { left: 0, top: 0, right: 96000, bottom: 54000 }, 192, 108),
    { scaleX: 500, scaleY: 500 },
  );

  // 동일 원문의 한컴 Print PDF: 첫 배너는 70행, 둘째는 약 58행만 보인다.
  // imgDim 부재와 zero-origin만으로 아래쪽 자르기를 지우면 안 된다.
  const secondCrop = { left: 0, top: 0, right: 47940, bottom: 4366 };
  const second = imageCropSourceRect(639, 70, secondCrop);
  const first = imageCropSourceRect(639, 70, { left: 0, top: 0, right: 47940, bottom: 5280 });
  assert.ok(first && second);
  assert.equal(first.height, 70);
  assert.ok(first.width > 639 * 0.99 && first.width <= 639);
  assert.equal(second.width, 639);
  assert.ok(second.height > 57 && second.height < 60, `sourceHeight=${second.height}`);
  assert.ok(second.height < first.height * 0.9);
  assert.deepEqual(canvasKitImageSourceRect(639, 70, secondCrop), second);

  // CanvasKit 경로가 그 축척을 그대로 쓴다 — 같은 입력에서 잘라 오는 창이 일치한다.
  const crop = { left: 0, top: 20745, right: 88560, bottom: 45453 };
  const scale = imageCropScale(null, crop, 1181, 945);
  const rect = canvasKitImageSourceRect(1181, 945, crop);
  assert.ok(rect);
  assert.ok(Math.abs(rect.y - crop.top / scale.scaleY) < 1e-9);
  assert.ok(Math.abs(rect.height - (crop.bottom - crop.top) / scale.scaleY) < 1e-9);
});

// [#7525] 저장 HWPUNIT 자르기 범위와 원본 영상 크기의 관계를 검사한다.
// 화면 배치 좌표를 고정하지 않으며, 한컴 PDF와 두 Studio 백엔드의 실제 그림도 대조한다.
test('image crop source matches rust per-axis fallback for issue7525 pictures', () => {
  const crop = { left: 0, top: 20745, right: 88560, bottom: 45453 };
  const imageWidth = 1181;
  const logo = imageCropSourceRect(imageWidth, 945, crop);
  assert.ok(logo);
  const confirmedScale = crop.right / imageWidth;
  assert.equal(logo.x, 0);
  assert.equal(logo.width, imageWidth);
  assert.ok(Math.abs(logo.y * confirmedScale - crop.top) < 1e-6, '확인된 가로 축척으로 세로 시작을 환산한다');
  assert.ok(Math.abs(logo.height * confirmedScale - (crop.bottom - crop.top)) < 1e-6,
    '확인된 가로 축척으로 세로 자르기 범위를 보존한다');

  // 두 축 모두 시작이 잘린 경우 전체 크기를 추정하지 않고 명세의 기본 환산을 쓴다.
  const photoCrop = { left: 48247, top: 30284, right: 95750, bottom: 54568 };
  const photo = imageCropSourceRect(1920, 1080, photoCrop);
  assert.ok(photo);
  for (const [actual, stored] of [
    [photo.x, photoCrop.left], [photo.y, photoCrop.top],
    [photo.width, photoCrop.right - photoCrop.left],
    [photo.height, photoCrop.bottom - photoCrop.top],
  ]) {
    assert.ok(Math.abs(actual * HWPUNIT_PER_PIXEL - stored) < 1e-6, '저장 자르기 범위의 단위 환산을 보존한다');
  }
});

test('CanvasKit image crop source honors issue2817 imgDim coordinates', () => {
  assert.equal(
    canvasKitImageSourceRect(
      192,
      108,
      { left: 0, top: 0, right: 144000, bottom: 81000 },
      [144000, 81000],
    ),
    null,
  );
});

test('CanvasKit image placement follows layer fill-mode anchors', () => {
  const bbox = { x: 10, y: 20, width: 100, height: 80 };
  assert.deepEqual(canvasKitImagePlacement('center', bbox, 40, 20), { x: 40, y: 50 });
  assert.deepEqual(canvasKitImagePlacement('rightBottom', bbox, 40, 20), { x: 70, y: 80 });
  assert.deepEqual(canvasKitImagePlacement('leftTop', bbox, 40, 20), { x: 10, y: 20 });
});

test('CanvasKit image fill-mode tiling detection stays explicit', () => {
  for (const mode of ['tileAll', 'tileHorzTop', 'tileHorzBottom', 'tileVertLeft', 'tileVertRight']) {
    assert.equal(canvasKitImageFillModeTiles(mode), true);
  }
  for (const mode of [undefined, 'fitToSize', 'none', 'center', 'leftTop', 'rightBottom']) {
    assert.equal(canvasKitImageFillModeTiles(mode), false);
  }
});

test('CanvasKit image TOTAL fill stretches like fitToSize', () => {
  for (const mode of [undefined, 'fitToSize', 'total']) {
    assert.equal(canvasKitImageFillModeStretches(mode), true);
  }
  for (const mode of ['none', 'center', 'leftTop', 'tileAll']) {
    assert.equal(canvasKitImageFillModeStretches(mode), false);
  }
});

// [#7235] `none`(이진 유형 15)·`zoom` 은 배치(원본 크기) 모드가 아니다. 종전에는 이 판정이
// 없어 둘 다 `canvasKitImagePlacement` 의 leftTop 으로 떨어져 원본 픽셀 크기를 칸 왼쪽 위에
// 놓고 잘렸다 — 로고가 흰 여백만 남고 사라졌다.
test('CanvasKit image NONE/ZOOM fill contains instead of placing at original size', () => {
  for (const mode of ['none', 'zoom']) {
    assert.equal(canvasKitImageFillModeContains(mode), true);
    assert.equal(canvasKitImageFillModeStretches(mode), false);
    assert.equal(canvasKitImageFillModeTiles(mode), false);
  }
  for (const mode of [undefined, 'fitToSize', 'total', 'center', 'leftTop', 'tileAll']) {
    assert.equal(canvasKitImageFillModeContains(mode), false);
  }
});

// 기대값은 한/글 출력에서 온다 — 156467175 머리 표 `r=0,c=3` 칸(466.613, 100.267,
// 253.373x57.107)에 원본 1628x563 로고가 가로 511~676px 에 그려진다. 종횡비 유지 축소·가운데를
// 계산하면 폭 57.107x(1628/563)=165.16, 왼쪽 510.72, 오른쪽 675.88 로 세 수가 모두 맞는다.
test('CanvasKit contain rect matches the Hancom cell-fill geometry', () => {
  const cell = { x: 466.6133333333333, y: 100.26666666666667, width: 253.3733333333333, height: 57.10666666666667 };
  const fit = canvasKitImageContainRect(cell, 1628, 563);
  assert.ok(Math.abs(fit.width - 165.16) < 0.05, `width=${fit.width}`);
  assert.ok(Math.abs(fit.height - cell.height) < 1e-9, `height=${fit.height}`);
  assert.ok(Math.abs(fit.x - 510.72) < 0.05, `x=${fit.x}`);
  assert.ok(Math.abs(fit.x + fit.width - 675.88) < 0.05, `right=${fit.x + fit.width}`);
  assert.ok(Math.abs(fit.y - cell.y) < 1e-9, `y=${fit.y}`);
  // 원본 크기·왼쪽 위 배치(종전 동작)와 다르다.
  assert.notEqual(Math.round(fit.width), 1628);
  assert.notEqual(Math.round(fit.x), Math.round(cell.x));
  // 크기를 못 읽으면 영역 전체로 폴백한다.
  assert.deepEqual(canvasKitImageContainRect(cell, 0, 0), {
    x: cell.x, y: cell.y, width: cell.width, height: cell.height,
  });
});

test('GlyphOutline advanced payload gates reject richer payloads by default', () => {
  assert.deepEqual(
    glyphOutlinePayloadStatus({
      type: 'glyphOutline',
      bbox: { x: 0, y: 0, width: 10, height: 10 },
      payloadKind: 'colorLayers',
      colorLayers: {
        colorFormat: 'colrV1',
        sourceRangeUtf8: { start: 0, end: 1 },
        glyphRange: { start: 0, end: 1 },
        paintGraph: {
          rootNodeId: 0,
          nodes: [{
            nodeId: 0,
            kind: 'solidPath',
            solidPath: {
              commands: [{ type: 'moveTo', x: 0, y: 0 }],
              fill: { rgba: [0, 0, 0, 1] },
              fillRule: 'nonzero',
            },
            sourceRangeUtf8: { start: 0, end: 1 },
            glyphRange: { start: 0, end: 1 },
            sourceFontRef: { faceKey: 'fixture-face', glyphId: 42, colorFormat: 'colrV1' },
          }],
        },
      },
    }).reason,
    'unsupportedColorGlyph',
  );
  assert.equal(
    glyphOutlinePayloadStatus({
      type: 'glyphOutline',
      bbox: { x: 0, y: 0, width: 10, height: 10 },
      payloadKind: 'bitmapGlyph',
      bitmapGlyph: {
        imageRef: 1,
        sourceRangeUtf8: { start: 0, end: 1 },
        glyphRange: { start: 0, end: 1 },
        placement: { x: 0, y: 0, width: 10, height: 10 },
        scalingPolicy: 'sourceExact',
        filtering: 'linear',
      },
    }).reason,
    'unsupportedBitmapGlyph',
  );
  assert.equal(
    glyphOutlinePayloadStatus({
      type: 'glyphOutline',
      bbox: { x: 0, y: 0, width: 10, height: 10 },
      payloadKind: 'svgGlyph',
      svgGlyph: {
        svgRef: 1,
        sourceRangeUtf8: { start: 0, end: 1 },
        glyphRange: { start: 0, end: 1 },
        viewBox: { x: 0, y: 0, width: 10, height: 10 },
        staticSanitized: true,
        scriptAllowed: false,
        animationAllowed: false,
        externalResourcesAllowed: false,
        interactivityAllowed: false,
      },
    }).reason,
    'unsupportedSvgGlyph',
  );
});

test('GlyphOutline payload resource keys keep payload families and palettes disjoint', () => {
  const colorBase = {
    type: 'glyphOutline' as const,
    bbox: { x: 0, y: 0, width: 10, height: 10 },
    payloadKind: 'colorLayers' as const,
    colorLayers: {
      colorFormat: 'colrV1',
      sourceRangeUtf8: { start: 0, end: 1 },
      glyphRange: { start: 0, end: 1 },
      sourceFontRef: { faceKey: 'fixture-face', glyphId: 42, colorFormat: 'colrV1' },
      paletteRef: { id: 'document-palette', index: 0, cpalDigest: 'a'.repeat(64) },
      paintGraph: {
        rootNodeId: 0,
        nodes: [{
          nodeId: 0,
          kind: 'solidPath',
          solidPath: {
            commands: [{ type: 'moveTo', x: 0, y: 0 }],
            fill: { rgba: [0, 0, 0, 1] },
            fillRule: 'nonzero',
          },
          sourceRangeUtf8: { start: 0, end: 1 },
          glyphRange: { start: 0, end: 1 },
          sourceFontRef: { faceKey: 'fixture-face', glyphId: 42, colorFormat: 'colrV1' },
        }],
      },
    },
  };
  const colorKey = glyphOutlinePayloadResourceKey(colorBase);
  const alternatePaletteKey = glyphOutlinePayloadResourceKey({
    ...colorBase,
    colorLayers: {
      ...colorBase.colorLayers,
      paletteRef: { id: 'document-palette', index: 1, cpalDigest: 'b'.repeat(64) },
    },
  });
  const bitmapKey = glyphOutlinePayloadResourceKey({
    type: 'glyphOutline',
    bbox: { x: 0, y: 0, width: 10, height: 10 },
    payloadKind: 'bitmapGlyph',
    bitmapGlyph: {
      imageRef: 7,
      sourceRangeUtf8: { start: 0, end: 1 },
      glyphRange: { start: 0, end: 1 },
      placement: { x: 0.1234, y: 0.5678, width: 10.9876, height: 10.5432 },
      scalingPolicy: 'sourceExact',
      filtering: 'linear',
    },
  });
  const svgKey = glyphOutlinePayloadResourceKey({
    type: 'glyphOutline',
    bbox: { x: 0, y: 0, width: 10, height: 10 },
    payloadKind: 'svgGlyph',
    svgGlyph: {
      svgRef: 7,
      sourceRangeUtf8: { start: 0, end: 1 },
      glyphRange: { start: 0, end: 1 },
      viewBox: { x: 0.1234, y: 0.5678, width: 10.9876, height: 10.5432 },
      staticSanitized: true,
      scriptAllowed: false,
      animationAllowed: false,
      externalResourcesAllowed: false,
      interactivityAllowed: false,
    },
  });

  assert.ok(colorKey?.includes('palette:id:document-palette:index:0:digest:'));
  assert.notEqual(colorKey, alternatePaletteKey);
  assert.ok(bitmapKey?.startsWith('glyphPayload:bitmapGlyph:imageRef:7'));
  assert.ok(bitmapKey?.includes('placement:0.123,0.568,10.988,10.543'));
  assert.ok(svgKey?.startsWith('glyphPayload:svgGlyph:svgRef:7'));
  assert.ok(svgKey?.includes('viewBox:0.123,0.568,10.988,10.543'));
  assert.notEqual(colorKey, bitmapKey);
  assert.notEqual(colorKey, svgKey);
  assert.notEqual(bitmapKey, svgKey);
});

test('GlyphOutline payload resource keys are suppressed for incomplete payloads', () => {
  assert.equal(glyphOutlinePayloadResourceKey({
    type: 'glyphOutline',
    bbox: { x: 0, y: 0, width: 10, height: 10 },
    payloadKind: 'bitmapGlyph',
    bitmapGlyph: {
      imageRef: 7,
      sourceRangeUtf8: { start: 0, end: 1 },
      glyphRange: { start: 0, end: 1 },
      scalingPolicy: 'backendDefault',
      filtering: 'linear',
    },
  }), null);
  assert.equal(glyphOutlinePayloadResourceKey({
    type: 'glyphOutline',
    bbox: { x: 0, y: 0, width: 10, height: 10 },
    payloadKind: 'svgGlyph',
    svgGlyph: {
      svgRef: 7,
      sourceRangeUtf8: { start: 0, end: 1 },
      glyphRange: { start: 0, end: 1 },
      viewBox: { x: 0, y: 0, width: 10, height: 10 },
      staticSanitized: false,
      scriptAllowed: false,
      animationAllowed: false,
      externalResourcesAllowed: false,
      interactivityAllowed: false,
    },
  }), null);
});

test('GlyphOutline COLRv1 gate rejects an incomplete composite graph', () => {
  const status = glyphOutlinePayloadStatus({
    type: 'glyphOutline',
    bbox: { x: 0, y: 0, width: 10, height: 10 },
    payloadKind: 'colorLayers',
    colorLayers: {
      colorFormat: 'colrV1',
      paintGraph: {
        rootNodeId: 0,
        nodes: [{ nodeId: 0, kind: 'composite' }],
      },
    },
  }, { allowColrv1Stage1ColorGraph: true });
  assert.equal(status.reason, 'unsupportedColorGlyph');
  assert.equal(status.detail, 'colrV1InvalidGraph');
});

test('GlyphOutline COLRv1 gradient graph subset can pass the explicit gate', () => {
  const commands = [{ type: 'moveTo', x: 0, y: 0 }, { type: 'lineTo', x: 10, y: 0 }, { type: 'closePath' }];
  const stops = [
    { offset: 0, color: { rgba: [1, 0, 0, 1] } },
    { offset: 1, color: { rgba: [0, 0, 1, 1] } },
  ];
  const cases = [
    {
      kind: 'linearGradientPath',
      field: 'linearGradientPath',
      value: { commands, gradient: { x0: 0, y0: 0, x1: 10, y1: 10, stops }, fillRule: 'nonzero' },
    },
    {
      kind: 'radialGradientPath',
      field: 'radialGradientPath',
      value: { commands, gradient: { cx: 5, cy: 5, radius: 5, stops }, fillRule: 'nonzero' },
    },
    {
      kind: 'sweepGradientPath',
      field: 'sweepGradientPath',
      value: { commands, gradient: { cx: 5, cy: 5, startAngleDegrees: 0, endAngleDegrees: 360, stops }, fillRule: 'nonzero' },
    },
  ];
  for (const entry of cases) {
    const status = glyphOutlinePayloadStatus({
      type: 'glyphOutline',
      bbox: { x: 0, y: 0, width: 10, height: 10 },
      payloadKind: 'colorLayers',
      colorLayers: {
        colorFormat: 'colrV1',
        sourceRangeUtf8: { start: 0, end: 1 },
        glyphRange: { start: 0, end: 1 },
        sourceFontRef: { faceKey: 'fixture-face', glyphId: 42, colorFormat: 'colrV1' },
        paintGraph: {
          rootNodeId: 0,
          nodes: [{
            nodeId: 0,
            kind: entry.kind,
            [entry.field]: entry.value,
            sourceRangeUtf8: { start: 0, end: 1 },
            glyphRange: { start: 0, end: 1 },
            sourceFontRef: { faceKey: 'fixture-face', glyphId: 42, colorFormat: 'colrV1' },
          }],
        },
      },
    }, { allowColrv1Stage1ColorGraph: true });
    assert.equal(status.supported, true, entry.kind);
  }
});

test('CanvasKit renderer diagnostics keep GlyphOutline payload reject reasons visible', () => {
  const source = readFileSync(new URL('../src/view/canvaskit-renderer.ts', import.meta.url), 'utf8');
  assert.match(source, /allowColrv1Stage1ColorGraph: true/);
  assert.match(source, /allowBitmapGlyph: true/);
  assert.match(source, /allowSvgGlyph: true/);
  assert.match(source, /selectLayerTextVariantsForLeaf/);
  assert.match(source, /glyphOutline:\$\{status\.reason\}/);
});

import { decodeOverlapNumber } from '../src/view/canvaskit/overlap-number.ts';
// 2026-12-31 15:13 KST, 직전 6a98b8638d. #11191 꺾은선 차트의 위치·범례와 차단 조건을 확인한다.
import { oleChartImage } from '../src/view/canvaskit/ole-chart.ts';
// 2026-12-30 21:55 KST, 직전 29f7ee0197. WMF 변환 PNG의 크기, 형식과 수량 경계를 추가로 검사한다.
// 관계형·고정형 검사. 그림 자원 승인과 소수 길이 SVG의 래스터 크기를 검사한다.
// 주석 갱신 2026-12-21 04:53 KST. 직전 파일 변경 2026-12-21 04:50:58 KST (752735554f).
// 합성 입력의 비교 근거는 브라우저에서 확인한 1057198.hwp의 첫 쪽 SVG다.
// 2026-12-21 KST, 한컴 2024 Print 96 DPI, 색상 경계 보정 전 2px 실루엣 일치율.
// Native / fresh WASM 1쪽 100.00 / 100.00%, 56쪽 중 최저 99.57 / 99.56% (8쪽).
// 인쇄 증적은 pdf/docs1095/1057198.md, Studio 화면은 mydocs/pr/assets/issue_1095_appendix/README.md 참조.
import test from 'node:test';
import assert from 'node:assert/strict';
import { localFontFaceStyle } from '../src/view/canvaskit/local-font-style.ts';
import { decodedImageMatchesEncodedHeader, replayableEncodedImageHeader, encodedImageHasStableFrame } from '../src/view/canvaskit/image-header.ts';
import { decodeBrowserImage } from '../src/view/canvaskit/browser-image-decoder.ts';

test('SFNT metadata outranks misleading bold and italic face names', () => {
  assert.deepEqual(localFontFaceStyle({ fullName: 'Bold Italic', postscriptName: '', style: '', weightClass: 300, italic: false } as never),
    { weight: 300, italic: false });
});

test('SVG image admission bounds intrinsic dimensions and rejects active or externally loaded content', () => {
  const header = (value: string) => replayableEncodedImageHeader(new TextEncoder().encode(value));
  assert.deepEqual(header('<svg width="1in" height="12pt"><rect width="1" height="1"/></svg>'),
    { format: 'svg', width: 96, height: 16 });
  assert.deepEqual(header('<svg viewBox="0 0 12 24"><path fill="url(\'#gradient\')" d="M0 0"/></svg>'),
    { format: 'svg', width: 12, height: 24 });
  for (const fragment of ['<script/>', '<animate/>', '<foreignObject/>', '<image href="#local"/>',
    '<path onclick="x"/>', '<path fill="url(https://example.test/image)"/>', '<use href="other.svg#a"/>',
    '<path style="fill:u\\72l(https://example.test/image)"/>', '<style>@im\\70ort "external.css"</style>',
    '<path fill="url&#40;https://example.test/image&#41;"/>', '<g xml:base="https://example.test"/>',
    '<style>@font-face{src:url(#font)}</style>', '<path style="fill:u/**/rl(https://example.test)"/>',
    '<?processing-instruction?>', '<text>&amp;</text>']) {
    assert.equal(header(`<svg width="10" height="10">${fragment}</svg>`), null, fragment);
  }
  assert.equal(header('<!DOCTYPE svg><svg width="10" height="10"/>'), null);
  assert.equal(header('<svg width="9000" height="10"/>'), null);
  assert.equal(header('<svg width="10" width="20" height="10"/>'), null);
  assert.equal(header('<svg width="10" height="10">' + ' '.repeat(4 * 1024 * 1024) + '</svg>'), null);
  assert.deepEqual(header('<?xml version="1.0"?><svg width="10" height="10"><!-- <g> --> <path d="M0 0"/></svg>'),
    { format: 'svg', width: 10, height: 10 });
});

test('SVG image admission validates comment bodies and retains markup boundaries', () => {
  const header = (value: string) => replayableEncodedImageHeader(new TextEncoder().encode(value));
  const dimensions = { format: 'svg', width: 10, height: 10 };
  assert.deepEqual(header('<!-- before --><svg width="10" height="10"><!----><g/><!-- <path/> -->\n</svg><!-- after -->'),
    dimensions);
  assert.deepEqual(header('<?xml version="1.0"?><!-- 설명 😀 --><svg width="10" height="10"/>'),
    dimensions);
  assert.deepEqual(header('<svg width="10" height="10"><text>한<!-- note -->글</text></svg>'),
    dimensions);
  assert.deepEqual(header('<svg width="10" height="10"><!-- note --><style>path {fill:red}</style></svg>'),
    dimensions);
  for (const comment of ['<!-- unfinished', '<!-- alpha--beta -->', '<!-- trailing--->', '<!-- \u0000 -->',
    '<!-- outer <!-- inner --> -->']) {
    assert.equal(header(`<svg width="10" height="10">${comment}</svg>`), null, comment);
  }
  // XML comments cannot interrupt a tag, attribute name, or attribute value.
  for (const source of ['<sv<!-- gap -->g width="10" height="10"/>',
    '<svg wid<!-- gap -->th="10" height="10"/>',
    '<svg width="1<!-- gap -->0" height="10"/>',
    '<svg width="10"<!-- gap --> height="10"/>']) {
    assert.equal(header(source), null, source);
  }
  // XML comments disappear from CSS text content. Admission cannot substitute
  // whitespace there while the browser receives the unmodified input bytes.
  for (const style of ['<style>path {fi<!-- note -->ll:red}</style>',
    '<s:style xmlns:s="http://www.w3.org/2000/svg">path {fill:red}<!-- note --></s:style>',
    '<style><style/><!-- note --></style>']) {
    assert.equal(header(`<svg width="10" height="10">${style}</svg>`), null, style);
  }
});

test('browser image decoder validates dimensions, revokes URLs, and ignores cancellation races', async () => {
  const header = { format: 'svg', width: 2, height: 3 } as const;
  let deleted = 0;
  let revoked = 0;
  let nativeCalls = 0;
  const element = { src: '', onload: null as null | (() => void), onerror: null as null | (() => void) };
  const kit = { MakeImageFromCanvasImageSource: () => { nativeCalls++; return {
    width: () => 2, height: () => 3, delete: () => { deleted++; },
  }; } };
  const env = { createImage: () => element, createObjectURL: () => 'blob:fixture', revokeObjectURL: () => { revoked++; } };
  const load = decodeBrowserImage(kit as never, Uint8Array.of(1), header, env as never);
  element.onload!();
  assert.notEqual(await load.promise, null);
  assert.equal(revoked, 1);
  assert.equal(element.onload, null);
  const cancelled = decodeBrowserImage(kit as never, Uint8Array.of(1), header, env as never);
  const staleOnload = element.onload!;
  cancelled.cancel();
  staleOnload();
  assert.equal(await cancelled.promise, null);
  assert.equal(revoked, 2);
  assert.equal(deleted, 1);
  assert.equal(nativeCalls, 2);
  const mismatch = decodeBrowserImage(kit as never, Uint8Array.of(1), { ...header, width: 10 }, env as never);
  element.onload!();
  assert.equal(await mismatch.promise, null);
  assert.equal(deleted, 2);
});

test('browser PNG fallback rejects APNG rather than sampling an arbitrary animation frame', () => {
  const png = Uint8Array.from(Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVQIHWP4z8DwHwAFgAI/ScLttAAAAABJRU5ErkJggg==', 'base64'));
  const header = replayableEncodedImageHeader(png)!;
  assert.equal(encodedImageHasStableFrame(png, header), true);
  const animated = Uint8Array.from([...png.slice(0, 33), 0, 0, 0, 0, 0x61, 0x63, 0x54, 0x4c, 0, 0, 0, 0, ...png.slice(33)]);
  assert.equal(encodedImageHasStableFrame(animated, header), false);
});

test('fractional SVG lengths reserve whole pixels and admit the browser-rounded pair only', () => {
  const svg = (width: number, height: number) => replayableEncodedImageHeader(
    new TextEncoder().encode(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"/>`),
  );
  const header = svg(656.39, 1121.47)!;
  assert.deepEqual([header.width, header.height], [657, 1122]);
  assert.equal(decodedImageMatchesEncodedHeader(header, 657, 1122), true);
  assert.equal(decodedImageMatchesEncodedHeader(header, 656, 1121), true);
  assert.equal(decodedImageMatchesEncodedHeader(header, 656, 1122), false);
  assert.equal(decodedImageMatchesEncodedHeader(header, 655, 1121), false);
  assert.equal(decodedImageMatchesEncodedHeader(svg(656.7, 1121.1)!, 657, 1121), true);
  assert.equal(decodedImageMatchesEncodedHeader(svg(657, 1122)!, 656, 1121), false);
  assert.equal(svg(8192.1, 1), null);
});

test('OLE chart retains its frame and checks the static SVG and nested brush', () => {
  const bbox = { x: 10, y: 20, width: 100, height: 50 };
  const tile = '<image height="8" href="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAIAAABLbSncAAAADElEQVR4nGNgGB4AAADIAAGtQHYiAAAAAElFTkSuQmCC" width="8" x="0" y="0"></image>';
  const svg = '<svg height="50" width="100" xmlns="http://www.w3.org/2000/svg"><defs><pattern id="a">' + tile
    + '</pattern></defs><text font-family="&apos;돋움&apos;"><tspan x="7">&amp;</tspan></text></svg>';
  const base64 = Buffer.from(svg).toString('base64');
  const url = 'data:image/svg+xml;base64,' + base64;
  const fragment = '<image x="10.00" y="20.00" width="100.00" height="50.00" preserveAspectRatio="none" xlink:href="'
    + url + '" href="' + url + '"/>';
  const chart = (s: string) => oleChartImage({ type: 'rawSvg', bbox, svg: s });
  assert.deepEqual(chart(fragment), { type: 'image', bbox, base64, mime: 'image/svg+xml' });
  assert.equal(chart(fragment.replace(url, 'other.svg')), null);
  assert.equal(chart(fragment + '<path/>'), null);
  assert.equal(chart(fragment.replace('height=', 'transform=')), null);
  const header = (s: string) => replayableEncodedImageHeader(new TextEncoder().encode(s));
  assert.deepEqual(header(svg), { format: 'svg', width: 100, height: 50 });
  for (const invalid of [svg.replace(tile, tile.repeat(65)), svg.replace('image/png', 'image/svg+xml'),
    svg.replace('iVBOR', 'aVBOR'), svg.replace('&amp;', '&#x41;'), svg.replace('&apos;', '&#39;'),
    svg.replace(tile, '<image href="https://example.invalid/a"/>'), svg.replace('&amp;', '<script/>')]) {
    assert.equal(header(invalid), null);
  }
});

test('WMF clipped chart requires a matching bounded RGBA PNG and local clip', () => {
  const png = 'iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAADklEQVR4nGP4z8DwHwQBEPgD/U6VwW8AAAAASUVORK5CYII=';
  const bitmap = '<image clip-path="url(#clip27)" height="1" href="data:image/png;base64,' + png
    + '" id="elem32" preserveAspectRatio="none" width="2" x="110" y="67"></image>';
  const header = (s: string) => replayableEncodedImageHeader(new TextEncoder().encode(
    '<svg width="385" height="241" xmlns="http://www.w3.org/2000/svg">' + s + '</svg>',
  ));
  assert.deepEqual(header(bitmap.repeat(8)), { format: 'svg', width: 385, height: 241 });
  for (const invalid of [bitmap.repeat(9), bitmap.replace('width="2"', 'width="3"'),
    bitmap.replace('#clip27', 'https://example.invalid/a'), bitmap.replace('image/png', 'image/svg+xml'),
    bitmap.replace('iVBOR', 'aVBOR'), bitmap.replace(png, png.slice(0, -4)),
    bitmap.replace('id=', 'onload="x" id='), bitmap.replace('elem32', 'elem32&amp;')]) {
    assert.equal(header(invalid), null);
  }
});

test('legacy line chart preserves page coordinates and Korean labels in a bounded static image', () => {
  const bbox = { x: 398.16, y: 244.827, width: 491.067, height: 176.027 };
  const fragment = '<g class="hwp-ole-chart hwp-ole-chart-rust-svg" data-rhwp-ole-chart-renderer="rust-svg" '
    + 'data-rhwp-ole-chart-schema="rhwp.oleChartIr" data-rhwp-ole-chart-version="1" data-rhwp-bin-data-id="9" '
    + 'transform="translate(398.16 244.83)"><g data-ole-chart-presentation="legacy-line">'
    + '<rect width="490" height="175"/><path d="M0 1L1 0"/><text>주당 근로시간</text></g></g>';
  const chart = (svg: string, bounds = bbox) => oleChartImage({ type: 'rawSvg', bbox: bounds, svg });
  const image = chart(fragment);
  assert.ok(image);
  assert.deepEqual(image.bbox, bbox);
  assert.equal(image.mime, 'image/svg+xml');
  const decoded = Buffer.from(image.base64!, 'base64').toString('utf8');
  assert.ok(decoded.includes('viewBox="398.160 244.827 491.067 176.027"'));
  assert.ok(decoded.includes(fragment));
  for (const tag of ['<script/>', '<image href="file:///test"/>', '<path onload="alert(1)"/>',
    '<path fill="url(https://example.invalid/a)"/>', '<use href="#x"/>']) {
    assert.equal(chart(fragment.replace('<text>', tag + '<text>')), null);
  }
  assert.equal(chart(fragment.replace('legacy-line', 'other')), null);
  assert.equal(chart(fragment + '<path/>'), null);
  for (const width of [0, -1, Infinity, NaN, 1e6]) assert.equal(chart(fragment, { ...bbox, width }), null);
});

// 2026-12-31 15:58 KST, 직전 262a326864. #11191의 표에는 글자 겹치기로 만든 네모 숫자 1~4가 있다.
test('overlap decodes single boxed digits without reinterpreting multi-position sequences', () => {
  for (let n = 0; n <= 9; ++n) {
    assert.deepEqual(decodeOverlapNumber([String.fromCodePoint(0xf02b0 + n)]), { text: String(n), border: 3 });
  }
  assert.deepEqual(decodeOverlapNumber(['\u{F02BA}', '\u{F02C3}']), { text: '10', border: 3 });
  assert.deepEqual(decodeOverlapNumber(['\u{F02BA}']), { text: '1', border: 3 });
  assert.equal(decodeOverlapNumber(['\u{F02B1}', '\u{F02B2}']), null);
  assert.equal(decodeOverlapNumber(['\u{F012B}']), null);
  assert.equal(decodeOverlapNumber(['A']), null);
});

import type { LayerImageOp, LayerRawSvgOp } from '../../core/types.ts';
import { replayableEncodedImageHeader } from './image-header.ts';

// Rust legacy_line_renderer의 정적 차트만 web_canvas::render_raw_svg와 같은
// 쪽 좌표로 감싼다. 조각을 DOM에 삽입하지 않고 기존 이미지 검사를 거친다.
function legacyLineImage(bbox: LayerRawSvgOp['bbox'], fragment: string): LayerImageOp | null {
  const { x, y, width, height } = bbox;
  if (fragment.length > 4 * 1024 * 1024 || ![x, y, width, height].every(Number.isFinite)
    || width <= 0 || height <= 0) return null;
  const prefix = '<g class="hwp-ole-chart hwp-ole-chart-rust-svg" data-rhwp-ole-chart-renderer="rust-svg" '
    + 'data-rhwp-ole-chart-schema="rhwp.oleChartIr" data-rhwp-ole-chart-version="1" data-rhwp-bin-data-id="';
  if (!fragment.startsWith(prefix) || !fragment.endsWith('</g></g>')) return null;
  const match = /^\d{1,10}" transform="translate\(-?\d{1,24}\.\d{2} -?\d{1,24}\.\d{2}\)"><g data-ole-chart-presentation="legacy-line">/
    .exec(fragment.slice(prefix.length));
  if (!match) return null;
  const body = fragment.slice(prefix.length + match[0].length, -8);
  if (!body.includes('<path ') || /<(?!(?:rect |path |text[ >]|\/text>))/.test(body)) return null;
  const [left, top, w, h] = [x, y, width, height].map(n => n.toFixed(3));
  const svg = '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
    + 'width="' + w + '" height="' + h + '" viewBox="' + [left, top, w, h].join(' ') + '">\n' + fragment + '\n</svg>';
  const bytes = new TextEncoder().encode(svg);
  if (replayableEncodedImageHeader(bytes)?.format !== 'svg') return null;
  let binary = '';
  for (let i = 0; i < bytes.length; i += 0x8000) {
    binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  }
  return { type: 'image', bbox, mime: 'image/svg+xml', base64: btoa(binary) };
}

// shape_layout의 OLE 변환 결과만 web_canvas와 같은 bbox에서 재생한다.
// 조각 자체를 DOM에 삽입하지 않는다. 내부 그림은 imageForOp의 검사와 캐시를 거친다.
export function oleChartImage(op: LayerRawSvgOp): LayerImageOp | null {
  const fragment = op.svg;
  if (!fragment || fragment.length > 12 * 1024 * 1024) return null;
  if (fragment.startsWith('<g ')) return legacyLineImage(op.bbox, fragment);
  const prefix = /^<image x="-?\d{1,24}\.\d\d" y="-?\d{1,24}\.\d\d" width="\d{1,24}\.\d\d" height="\d{1,24}\.\d\d" preserveAspectRatio="none" xlink:href="data:image\/svg\+xml;base64,/;
  const start = prefix.exec(fragment)?.[0].length;
  if (!start || !fragment.endsWith('"/>')) return null;
  const split = fragment.indexOf('" href="data:image/svg+xml;base64,', start);
  if (split <= start) return null;
  const base64 = fragment.slice(start, split);
  if (!base64.startsWith('PHN2Zy') || !/^[A-Za-z0-9+/]+={0,2}$/.test(base64)
    || fragment.slice(split) !== '" href="data:image/svg+xml;base64,' + base64 + '"/>') return null;
  return { type: 'image', bbox: op.bbox, mime: 'image/svg+xml', base64 };
}

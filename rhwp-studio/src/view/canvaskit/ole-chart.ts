import type { LayerImageOp, LayerRawSvgOp } from '../../core/types.ts';

// shape_layout의 OLE 변환 결과만 web_canvas와 같은 bbox에서 재생한다.
// 조각 자체를 DOM에 삽입하지 않는다. 내부 그림은 imageForOp의 검사와 캐시를 거친다.
export function oleChartImage(op: LayerRawSvgOp): LayerImageOp | null {
  const fragment = op.svg;
  if (!fragment || fragment.length > 12 * 1024 * 1024) return null;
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

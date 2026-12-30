import type { EncodedImageHeader } from './image-header.ts';

type SvgIntrinsicLength =
  | { kind: 'missing' | 'relative' }
  | { kind: 'absolute'; value: number };

export function parseSvgImageHeader(bytes: Uint8Array): EncodedImageHeader | null {
  if (bytes.byteLength > 4 * 1024 * 1024) return null;
  let source: string;
  try {
    source = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  } catch {
    return null;
  }
  if (source.charCodeAt(0) === 0xfeff) {
    source = source.slice(1);
  }
  const scanSource = svgCommentScanSource(source);
  if (scanSource === null) return null;
  // XML 원문을 바꾸지 않고 검사할 때만 WMF의 제한된 표기를 분리한다.
  // 참조를 URI나 CSS에서 풀거나 임의의 중첩 이미지를 허용하지 않는다.
  let tiles = 0;
  let bitmaps = 0;
  source = scanSource
    .replace(/<text [^<>]*>/g, tag => tag.replace(/ font-family="[^"]*"/g,
      family => family.replaceAll('&apos;', "'")))
    .replace(/(<tspan x="-?\d+">)&(?:amp|lt|gt);(<\/tspan>)/g, '$1_$2')
    .replace(/<image height="8" href="data:image\/png;base64,([A-Za-z0-9+/=]{1,512})" width="8" x="0" y="0"><\/image>/g,
      (tag, data: string) => ++tiles <= 64 && isBrushTile(data) ? '<rect></rect>' : tag)
    .replace(/<image clip-path="url\(#clip\d{1,6}\)" height="(\d{1,6})" href="data:image\/png;base64,([A-Za-z0-9+/=]+)" id="elem\d{1,6}" preserveAspectRatio="none" width="(\d{1,6})" x="\d{1,6}" y="\d{1,6}"><\/image>/g,
      (tag, h: string, data: string, w: string) =>
        ++bitmaps <= 8 && isChartBitmap(data, Number(w), Number(h)) ? '<rect></rect>' : tag);
  if (/<\?(?!xml\s)/i.test(source)) return null;
  let elements = 0;
  let depth = 0;
  for (const tag of source.matchAll(/<\s*(\/?)\s*[A-Za-z_][^>]*>/g)) {
    if (tag[1] === '/') depth -= 1;
    else {
      if (++elements > 4096) return null;
      if (!/\/\s*>$/.test(tag[0]) && ++depth > 64) return null;
    }
    if (depth < 0) return null;
  }
  if (depth !== 0) return null;
  if (source.toLowerCase().includes('<!doctype')
    || /<(?:[\w.-]+:)?(?:script|animate\w*|set|foreignObject|image|feImage)\b/i.test(source)
    || /\bon\w+\s*=/i.test(source)
    || /@|\/\*|&|<!ENTITY/i.test(source)
    // CSS escapes / XML character references can hide url(), @import or a URI scheme.
    // The producer emits literal paths/colors; reject these spellings before browser decoding.
    || /\\|&#|\bxml:base\s*=/i.test(source)
    || /\b(?:href|xlink:href)\s*=\s*(['"])(?!#)[^'"]*\1/i.test(source)
    || [...source.matchAll(/url\(([^)]*)\)/gi)].some(match =>
      !match[1].trim().replace(/^(['"])(.*)\1$/, '$2').startsWith('#'))) {
    return null;
  }

  let cursor = 0;
  while (true) {
    cursor = skipXmlWhitespace(source, cursor);
    if (source.startsWith('<?', cursor)) {
      const end = source.indexOf('?>', cursor + 2);
      if (end < 0) {
        return null;
      }
      cursor = end + 2;
      continue;
    }
    break;
  }

  if (source[cursor] !== '<') {
    return null;
  }
  const tagEnd = findXmlStartTagEnd(source, cursor);
  if (tagEnd < 0) {
    return null;
  }
  const tag = source.slice(cursor + 1, tagEnd);
  const nameMatch = /^([A-Za-z_][A-Za-z0-9_.-]*:)?svg(?=\s|\/?$)/.exec(tag);
  if (nameMatch === null) {
    return null;
  }

  let width: SvgIntrinsicLength = { kind: 'missing' };
  let height: SvgIntrinsicLength = { kind: 'missing' };
  let viewBox: readonly [number, number] | null = null;
  const seen = new Set<string>();
  let attributeCursor = nameMatch[0].length;
  while (attributeCursor < tag.length) {
    attributeCursor = skipXmlWhitespace(tag, attributeCursor);
    if (attributeCursor >= tag.length || tag[attributeCursor] === '/') {
      break;
    }
    const attributeMatch = /^[A-Za-z_:][A-Za-z0-9_.:-]*/.exec(tag.slice(attributeCursor));
    if (attributeMatch === null) {
      return null;
    }
    const name = attributeMatch[0];
    attributeCursor += name.length;
    attributeCursor = skipXmlWhitespace(tag, attributeCursor);
    if (tag[attributeCursor] !== '=') {
      return null;
    }
    attributeCursor = skipXmlWhitespace(tag, attributeCursor + 1);
    const quote = tag[attributeCursor];
    if (quote !== '"' && quote !== "'") {
      return null;
    }
    const valueEnd = tag.indexOf(quote, attributeCursor + 1);
    if (valueEnd < 0) {
      return null;
    }
    const value = tag.slice(attributeCursor + 1, valueEnd);
    attributeCursor = valueEnd + 1;
    if (!['width', 'height', 'viewBox'].includes(name)) {
      continue;
    }
    if (seen.has(name)) {
      return null;
    }
    seen.add(name);
    if (name === 'width') {
      const parsed = parseSvgLength(value);
      if (parsed === null) {
        return null;
      }
      width = parsed;
    } else if (name === 'height') {
      const parsed = parseSvgLength(value);
      if (parsed === null) {
        return null;
      }
      height = parsed;
    } else {
      viewBox = parseSvgViewBox(value);
      if (viewBox === null) {
        return null;
      }
    }
  }

  const dimensions = resolveSvgDimensions(width, height, viewBox);
  if (!dimensions) return null;
  // 자원 한도는 올림한 픽셀 수로 검사하고 실제 디코딩은 두 축의 반올림 결과도 허용한다.
  const header: EncodedImageHeader = {
    format: 'svg', width: Math.ceil(dimensions[0]), height: Math.ceil(dimensions[1]),
  };
  const roundedWidth = Math.round(dimensions[0]);
  const roundedHeight = Math.round(dimensions[1]);
  if (roundedWidth !== header.width || roundedHeight !== header.height) {
    header.roundedSvgSize = { width: roundedWidth, height: roundedHeight };
  }
  return header;
}

/** Build admission-only text; the decoder still receives the original bytes.
 * XML 1.0 §2.5: comments are outside other markup and cannot contain `--`.
 * Keep a separator for every comment so scanning never joins adjacent tokens.
 * The caller bounds UTF-8 input to 4 MiB; each markup span is visited once.
 */
function svgCommentScanSource(source: string): string | null {
  const parts: string[] = [];
  let cursor = 0;
  let copyFrom = 0;
  let styleDepth = 0;
  while (cursor < source.length) {
    const start = source.indexOf('<', cursor);
    if (start < 0) break;
    if (source.startsWith('<!--', start)) {
      // CSS consumes XML text content with comments omitted. Replacing such a
      // comment with whitespace would change the tokens checked below, so this
      // bounded static-image surface rejects comments within style elements.
      if (styleDepth !== 0) return null;
      // The first double hyphen must be the terminator. This rejects nested
      // comments, internal double hyphens and the invalid `--->` ending.
      const end = source.indexOf('--', start + 4);
      if (end < 0 || !source.startsWith('-->', end)
        || /[\u0000-\u0008\u000b\u000c\u000e-\u001f\ufffe\uffff]/.test(source.slice(start + 4, end))) {
        return null;
      }
      parts.push(source.slice(copyFrom, start), ' ');
      cursor = end + 3;
      copyFrom = cursor;
    } else if (source.startsWith('<![CDATA[', start)) {
      // Comment-like text in CDATA or processing instructions is not markup.
      const end = source.indexOf(']]>', start + 9);
      if (end < 0) return null;
      cursor = end + 3;
    } else if (source.startsWith('<?', start)) {
      const end = source.indexOf('?>', start + 2);
      if (end < 0) return null;
      cursor = end + 2;
    } else {
      const end = findXmlStartTagEnd(source, start);
      if (end < 0 || source.slice(start, end).includes('<!--')) return null;
      const tag = source.slice(start, end + 1);
      const style = /^<\s*(\/?)\s*(?:[A-Za-z_][\w.-]*:)?style(?=\s|\/?>)/i.exec(tag);
      if (style?.[1] === '/') styleDepth -= 1;
      else if (style && !/\/\s*>$/.test(tag)) styleDepth += 1;
      if (styleDepth < 0) return null;
      cursor = end + 1;
    }
  }
  if (parts.length === 0) return source;
  parts.push(source.slice(copyFrom));
  return parts.join('');
}

function skipXmlWhitespace(source: string, offset: number): number {
  while (offset < source.length && /[\t\n\r ]/.test(source[offset])) {
    offset += 1;
  }
  return offset;
}

function findXmlStartTagEnd(source: string, offset: number): number {
  let quote: '"' | "'" | null = null;
  for (let index = offset + 1; index < source.length; index += 1) {
    const character = source[index];
    if (quote !== null) {
      if (character === quote) {
        quote = null;
      }
    } else if (character === '"' || character === "'") {
      quote = character;
    } else if (character === '>') {
      return index;
    }
  }
  return -1;
}

function parseSvgLength(value: string): SvgIntrinsicLength | null {
  const normalized = value.trim();
  if (normalized.toLowerCase() === 'auto') {
    return { kind: 'relative' };
  }
  const match = /^([+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?)(px|pt|pc|in|cm|mm|q|%)?$/i
    .exec(normalized);
  if (match === null) {
    return null;
  }
  const number = Number(match[1]);
  if (!Number.isFinite(number) || number <= 0) {
    return null;
  }
  const unit = match[2]?.toLowerCase();
  if (unit === '%') {
    return { kind: 'relative' };
  }
  const scale = unit === 'pt'
    ? 96 / 72
    : unit === 'pc'
      ? 16
      : unit === 'in'
        ? 96
        : unit === 'cm'
          ? 96 / 2.54
          : unit === 'mm'
            ? 96 / 25.4
            : unit === 'q'
              ? 96 / 101.6
              : 1;
  return { kind: 'absolute', value: number * scale };
}

function parseSvgViewBox(value: string): readonly [number, number] | null {
  const values = value.trim().split(/[\s,]+/).map(Number);
  if (
    values.length !== 4
    || values.some((entry) => !Number.isFinite(entry))
    || values[2] <= 0
    || values[3] <= 0
  ) {
    return null;
  }
  return [values[2], values[3]];
}

function resolveSvgDimensions(
  width: SvgIntrinsicLength,
  height: SvgIntrinsicLength,
  viewBox: readonly [number, number] | null,
): readonly [number, number] | null {
  const absoluteWidth = width.kind === 'absolute' ? width.value : null;
  const absoluteHeight = height.kind === 'absolute' ? height.value : null;
  let resolvedWidth: number;
  let resolvedHeight: number;
  if (absoluteWidth !== null && absoluteHeight !== null) {
    [resolvedWidth, resolvedHeight] = [absoluteWidth, absoluteHeight];
  } else if (absoluteWidth !== null && viewBox !== null) {
    resolvedWidth = absoluteWidth;
    resolvedHeight = absoluteWidth * viewBox[1] / viewBox[0];
  } else if (absoluteHeight !== null && viewBox !== null) {
    resolvedWidth = absoluteHeight * viewBox[0] / viewBox[1];
    resolvedHeight = absoluteHeight;
  } else if (viewBox !== null) {
    [resolvedWidth, resolvedHeight] = viewBox;
  } else {
    resolvedWidth = absoluteWidth ?? 300;
    resolvedHeight = absoluteHeight ?? 150;
  }
  const finiteWidth = finiteSvgDimension(resolvedWidth);
  const finiteHeight = finiteSvgDimension(resolvedHeight);
  return finiteWidth === null || finiteHeight === null
    ? null
    : [finiteWidth, finiteHeight];
}

function finiteSvgDimension(value: number): number | null {
  return Number.isFinite(value) && value > 0 && value <= 0xffffffff ? value : null;
}

// Rust image_header/svg.rs와 동일하게 WMF 무늬와 잘라낸 차트의 단일 IDAT만 받는다.
function isBrushTile(data: string): boolean {
  return data.startsWith('iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAIAAABLbSnc') && singlePng(data, 8, 8, 2);
}

function isChartBitmap(data: string, width: number, height: number): boolean {
  return width > 0 && width <= 512 && height > 0 && height <= 512 && data.length <= 524288
    && singlePng(data, width, height, 6);
}

function singlePng(data: string, width: number, height: number, colorType: number): boolean {
  if (data.length % 4 !== 0) return false;
  try {
    const bytes = atob(data);
    const u32 = (i: number) => bytes.charCodeAt(i) * 0x1000000 + bytes.charCodeAt(i + 1) * 65536
      + bytes.charCodeAt(i + 2) * 256 + bytes.charCodeAt(i + 3);
    return bytes.length > 57 && bytes.startsWith('\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR')
      && u32(16) === width && u32(20) === height && bytes.charCodeAt(24) === 8
      && bytes.charCodeAt(25) === colorType && bytes.slice(26, 29) === '\x00\x00\x00'
      && bytes.slice(37, 41) === 'IDAT' && u32(33) === bytes.length - 57
      && bytes.endsWith('\x00\x00\x00\x00IEND\xaeB\x60\x82');
  } catch {
    return false;
  }
}

import { normalizeFontFaceData } from './sfnt-face.ts';

export function normalizeFontAlias(value: unknown): string {
  if (typeof value !== 'string') return '';
  return value
    .replace(/\u0000/g, '')
    .normalize('NFC')
    .replace(/\s+/g, ' ')
    .trim()
    .toLocaleLowerCase('en-US');
}

export function normalizeFontNames(
  values: readonly unknown[],
  aliasFor: (name: string) => string = normalizeFontAlias,
): string[] {
  const byAlias = new Map<string, string>();
  for (const value of values) {
    if (typeof value !== 'string') continue;
    const name = value.replace(/\u0000/g, '').normalize('NFC').replace(/\s+/g, ' ').trim();
    const alias = aliasFor(name);
    if (alias && !byAlias.has(alias)) byAlias.set(alias, name);
  }
  return Array.from(byAlias.values()).sort((a, b) => a.localeCompare(b, 'ko'));
}

export interface SfntFontNames {
  families: string[];
  fullNames: string[];
  postscriptNames: string[];
  styles: string[];
  weightClass?: number;
  italic?: boolean;
}

export function emptySfntFontNames(): SfntFontNames {
  return { families: [], fullNames: [], postscriptNames: [], styles: [] };
}

export function byteRangeAvailable(view: DataView, offset: number, length: number): boolean {
  return Number.isSafeInteger(offset)
    && Number.isSafeInteger(length)
    && offset >= 0
    && length >= 0
    && offset <= view.byteLength
    && length <= view.byteLength - offset;
}

function decodeUtf16Be(bytes: Uint8Array): string {
  const codeUnits: number[] = [];
  for (let index = 0; index + 1 < bytes.length; index += 2) {
    codeUnits.push((bytes[index] << 8) | bytes[index + 1]);
  }
  let text = '';
  for (let index = 0; index < codeUnits.length; index += 4096) {
    text += String.fromCharCode(...codeUnits.slice(index, index + 4096));
  }
  return text;
}

function decodeSfntName(bytes: Uint8Array, platformId: number): string {
  if (platformId === 0 || platformId === 3) return decodeUtf16Be(bytes);
  let text = '';
  for (let index = 0; index < bytes.length; index += 4096) {
    text += String.fromCharCode(...bytes.slice(index, index + 4096));
  }
  return text;
}

/**
 * macOS legacy name record는 문자 인코딩을 platform ID만으로 확정할 수 없다.
 * 브라우저가 제공한 Unicode 이름은 유지하고, 이 record는 표시/별칭 후보에서 제외한다.
 */
function isUnicodeSfntPlatform(platformId: number): boolean {
  return platformId === 0 || platformId === 3;
}

export function parseSfntNameTable(buffer: ArrayBuffer): SfntFontNames {
  const view = new DataView(buffer);
  if (!byteRangeAvailable(view, 0, 6)) return emptySfntFontNames();

  const count = view.getUint16(2, false);
  const stringOffset = view.getUint16(4, false);
  const recordsEnd = 6 + count * 12;
  if (!byteRangeAvailable(view, 6, count * 12) || stringOffset > view.byteLength || recordsEnd > view.byteLength) {
    return emptySfntFontNames();
  }

  const families: string[] = [];
  const fullNames: string[] = [];
  const postscriptNames: string[] = [];
  const styles: string[] = [];
  for (let index = 0; index < count; index += 1) {
    const recordOffset = 6 + index * 12;
    const platformId = view.getUint16(recordOffset, false);
    const nameId = view.getUint16(recordOffset + 6, false);
    const length = view.getUint16(recordOffset + 8, false);
    const relativeOffset = view.getUint16(recordOffset + 10, false);
    const valueOffset = stringOffset + relativeOffset;
    if (!byteRangeAvailable(view, valueOffset, length)) continue;
    if (!isUnicodeSfntPlatform(platformId)) continue;

    const name = decodeSfntName(
      new Uint8Array(buffer, valueOffset, length),
      platformId,
    ).replace(/\u0000/g, '').trim();
    if (!name) continue;
    if (nameId === 1 || nameId === 16) {
      families.push(name);
    } else if (nameId === 2 || nameId === 17) {
      styles.push(name);
    } else if (nameId === 4) {
      fullNames.push(name);
    } else if (nameId === 6) {
      postscriptNames.push(name);
    }
  }

  return {
    families: normalizeFontNames(families),
    fullNames: normalizeFontNames(fullNames),
    postscriptNames: normalizeFontNames(postscriptNames),
    styles: normalizeFontNames(styles),
  };
}

/** TTC의 name ID 6으로 요청한 face를 고른다. 파일의 첫 face를 추정하지 않는다. */
export function selectCollectionFont(bytes: ArrayBuffer, postscriptName: string): { bytes: ArrayBuffer; order: 1 | 2 } | null {
  const view = new DataView(bytes);
  if (!byteRangeAvailable(view, 0, 12) || view.getUint32(0) !== 0x74746366
      || ![0x00010000, 0x00020000].includes(view.getUint32(4))) return null;
  const count = view.getUint32(8);
  if (!count || count > 4096 || !byteRangeAvailable(view, 12, count * 4)) return null;
  for (let face = 0; face < count; face++) {
    const offset = view.getUint32(12 + face * 4);
    if (!byteRangeAvailable(view, offset, 12)) continue;
    const tables = view.getUint16(offset + 4);
    if (!tables || tables > 4096 || !byteRangeAvailable(view, offset + 12, tables * 16)) continue;
    for (let index = 0; index < tables; index++) {
      const entry = offset + 12 + index * 16;
      if (view.getUint32(entry) !== 0x6e616d65) continue;
      const start = view.getUint32(entry + 8), size = view.getUint32(entry + 12);
      if (!byteRangeAvailable(view, start, size)) continue;
      const names = parseSfntNameTable(bytes.slice(start, start + size));
      if (!names.postscriptNames.some(name => normalizeFontAlias(name) === normalizeFontAlias(postscriptName))) continue;
      const selected = normalizeFontFaceData(bytes, face);
      return selected ? { bytes: selected, order: view.getUint32(offset) === 0x4f54544f ? 2 : 1 } : null;
    }
  }
  return null;
}

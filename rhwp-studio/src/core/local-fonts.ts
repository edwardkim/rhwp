/**
 * 로컬 글꼴 감지 모듈
 *
 * Local Font Access API (queryLocalFonts) 를 사용하여 사용자 PC에 설치된
 * 글꼴 목록을 조회한다. 저장된 감지 결과는 재사용하되, 새 목록 조회는
 * 사용자 승인 흐름에서만 호출하도록 API를 분리한다.
 */
import { HostFontSource, type HostFontProvider, type HostFontOptions, type HostFontReference, type HostFontData } from './host-font-provider.ts';
import { normalizeFontFaceData } from './sfnt-face.ts';
import { REGISTERED_FONTS } from './font-loader.ts';
import { setRawCanvasFont } from './canvas-font-raw.ts';

/** queryLocalFonts 반환 타입 (DOM 표준 미포함) */
interface FontData {
  family: string;
  fullName: string;
  postscriptName: string;
  style: string;
  blob?: () => Promise<Blob>;
}

export type LocalFontDetectionSource = 'local-font-access' | 'font-presence-probe';

/**
 * 하나의 설치 글꼴 face를 나타내는 로컬 메타데이터다.
 *
 * `family`는 브라우저 CSS에서 사용할 canonical 이름이고, `aliases`에는 HWP가 저장한
 * 한글/영문 family, full name, PostScript name을 함께 둔다. 원본 SFNT 바이트는 저장하지 않는다.
 */
export interface LocalFontRecord {
  family: string;
  fullName: string;
  postscriptName: string;
  style: string;
  /** SFNT의 실제 face 메타데이터. 이름에서 추정한 스타일보다 우선한다. */
  weightClass?: number;
  italic?: boolean;
  displayName: string;
  aliases: string[];
  /** face를 실제 Local Font Access 열거로 얻었는지, 이름 presence probe로만 확인했는지 구분한다. */
  detectionSource?: LocalFontDetectionSource;
  /** Session-only resource identity; never serialized into browser snapshots. */
  hostReference?: HostFontReference;
}

export interface LocalFontSnapshot {
  /** v1은 family 전용, v2는 face 레코드, v3는 문서 후보 coverage/provenance를 보존한다. */
  version: 1 | 2 | 3;
  detectedAt: string;
  families: string[];
  /** v2 이상에서 저장되는 설치 글꼴 face 메타데이터. */
  fontRecords?: LocalFontRecord[];
  source: LocalFontDetectionSource;
  /** 이 감지 세대에서 존재 여부 판정을 마친 문서 후보. */
  checkedFamilies?: string[];
  /** Local Font Access 결과에 없어 raw Canvas presence probe로 확인된 후보. */
  probedFamilies?: string[];
  /** 확인을 마쳤지만 열거·probe 어느 쪽에서도 찾지 못한 후보. */
  unresolvedFamilies?: string[];
}

export type LocalFontStorageKind =
  | 'chrome-storage-local'
  | 'browser-storage-local'
  | 'local-storage'
  | 'none';

export interface LocalFontState {
  supported: boolean;
  method: LocalFontDetectionSource | null;
  loaded: boolean;
  stored: boolean;
  source: LocalFontDetectionSource | null;
  complete: boolean;
  storage: LocalFontStorageKind;
  count: number;
  checkedFamilies: string[];
  probedFamilies: string[];
  unresolvedFamilies: string[];
  detectedAt: string | null;
  lastError: string | null;
}

export interface DetectLocalFontsOptions {
  /** 저장/메모리 캐시가 있어도 Local Font Access API를 다시 호출한다. */
  force?: boolean;
  /** true면 REGISTERED_FONTS에 포함된 family도 반환한다. */
  includeRegistered?: boolean;
  /** 현재 문서 face 중 열거 결과에 없는 후보를 제한적으로 확인할 때 사용한다. */
  candidateFamilies?: readonly string[];
}

export interface GetLocalFontsOptions {
  /** true면 REGISTERED_FONTS에 포함된 family도 반환한다. */
  includeRegistered?: boolean;
}

type LocalFontGlobal = typeof globalThis & {
  queryLocalFonts?: (options?: { postscriptNames?: string[] }) => Promise<FontData[]>;
  document?: {
    createElement?: (tagName: string) => unknown;
  };
};

interface ChromeRuntimeLike {
  lastError?: { message?: string };
}

interface ChromeStorageAreaLike {
  get(
    keys: string | string[] | Record<string, unknown> | null,
    callback?: (items: Record<string, unknown>) => void,
  ): void | Promise<Record<string, unknown>>;
  set(items: Record<string, unknown>, callback?: () => void): void | Promise<void>;
  remove(keys: string | string[], callback?: () => void): void | Promise<void>;
}

interface ChromeLike {
  runtime?: ChromeRuntimeLike;
  storage?: {
    local?: ChromeStorageAreaLike;
  };
}

type BrowserLike = ChromeLike;

const STORAGE_KEY = 'rhwp-local-fonts';
const PROBE_FONT_SIZE = 72;
const PROBE_WIDTH_EPSILON = 0.1;
const PROBE_FALLBACKS = ['monospace', 'serif', 'sans-serif'];
const PROBE_TEXTS = [
  'mmmmmmmmmiiiiiiiiiWWW',
  '0123456789 ABCDEFG abcdefg',
  '가나다라마바사아자차카타파하',
  '한글과 English 12345',
];
const LOCAL_FONT_NAME_READ_CONCURRENCY = 4;
const HANGUL_RE = /[\u1100-\u11FF\u3130-\u318F\uAC00-\uD7A3]/;

/** 캐시된 로컬 글꼴 snapshot (감지/저장소 로드 전 null) */
let cachedSnapshot: LocalFontSnapshot | null = null;
let cachedFontRecords: LocalFontRecord[] = [];
let cachedFontLookup: LocalFontLookup = emptyLocalFontLookup();
let storageLoaded = false;
let lastStorageError: string | null = null;
/** 동시에 들어온 CanvasKit SFNT 바이트 조회만 합치는 in-flight cache. */
const localFontBytesByPostscriptName = new Map<string, Promise<ArrayBuffer | null>>();
const automaticallyCheckedProgramNames = new Set<string>();
let grantedCatalogRefresh: Promise<void> | null = null;
// 초기화 전에 시작한 비동기 조회가 나중에 감지 결과를 되살리지 못하게 한다.
let catalogGeneration = 0;

/** Local Font Access API 지원 여부 */
export function isLocalFontAccessSupported(): boolean {
  return typeof (globalThis as LocalFontGlobal).queryLocalFonts === 'function';
}

/** 문서 후보 글꼴 단위의 fallback probe 지원 여부 */
export function isFontPresenceProbeSupported(): boolean {
  try {
    const documentLike = (globalThis as LocalFontGlobal).document;
    const canvas = documentLike?.createElement?.('canvas') as {
      getContext?: (contextId: '2d') => unknown;
    } | null | undefined;
    const context = canvas?.getContext?.('2d') as { measureText?: unknown } | null | undefined;
    return typeof context?.measureText === 'function';
  } catch {
    return false;
  }
}

export function getLocalFontDetectionMethod(): LocalFontDetectionSource | null {
  if (isLocalFontAccessSupported()) return 'local-font-access';
  if (isFontPresenceProbeSupported()) return 'font-presence-probe';
  return null;
}

/** 로컬 글꼴 감지 지원 여부. Firefox에서는 문서 후보 글꼴 probe만 지원한다. */
export function isLocalFontSupported(): boolean {
  return getLocalFontDetectionMethod() !== null;
}

function normalizeFamilies(families: unknown): string[] {
  if (!Array.isArray(families)) return [];
  const set = new Set<string>();
  for (const family of families) {
    if (typeof family !== 'string') continue;
    const name = family.trim();
    if (name) set.add(name);
  }
  return Array.from(set).sort((a, b) => a.localeCompare(b, 'ko'));
}

function normalizeFontAlias(value: unknown): string {
  if (typeof value !== 'string') return '';
  return value
    .replace(/\u0000/g, '')
    .normalize('NFC')
    .replace(/\s+/g, ' ')
    .trim()
    .toLocaleLowerCase('en-US');
}

function normalizeFontNames(values: readonly unknown[]): string[] {
  const byAlias = new Map<string, string>();
  for (const value of values) {
    if (typeof value !== 'string') continue;
    const name = value.replace(/\u0000/g, '').normalize('NFC').replace(/\s+/g, ' ').trim();
    const alias = normalizeFontAlias(name);
    if (alias && !byAlias.has(alias)) byAlias.set(alias, name);
  }
  return Array.from(byAlias.values()).sort((a, b) => a.localeCompare(b, 'ko'));
}

interface SfntFontNames {
  families: string[];
  fullNames: string[];
  postscriptNames: string[];
  styles: string[];
  weightClass?: number;
  italic?: boolean;
}

interface LocalFontLookup {
  aliases: Map<string, LocalFontRecord[]>;
  postscriptNames: Map<string, LocalFontRecord[]>;
  fullNames: Map<string, LocalFontRecord[]>;
  familyStyles: Map<string, LocalFontRecord[]>;
  families: Map<string, LocalFontRecord[]>;
}

function emptyLocalFontLookup(): LocalFontLookup {
  return {
    aliases: new Map(),
    postscriptNames: new Map(),
    fullNames: new Map(),
    familyStyles: new Map(),
    families: new Map(),
  };
}

function addLocalFontLookupRecord(
  index: Map<string, LocalFontRecord[]>,
  name: string,
  record: LocalFontRecord,
  normalizedNameCache: Map<string, string>,
): void {
  let key = normalizedNameCache.get(name);
  if (key === undefined) {
    key = normalizeFontAlias(name);
    normalizedNameCache.set(name, key);
  }
  if (!key) return;
  const records = index.get(key);
  if (!records) {
    index.set(key, [record]);
  } else if (!records.includes(record)) {
    records.push(record);
  }
}

function buildLocalFontLookup(records: readonly LocalFontRecord[]): LocalFontLookup {
  const lookup = emptyLocalFontLookup();
  const normalizedNameCache = new Map<string, string>();
  for (const record of records) {
    for (const alias of record.aliases) {
      addLocalFontLookupRecord(lookup.aliases, alias, record, normalizedNameCache);
    }
    addLocalFontLookupRecord(lookup.postscriptNames, record.postscriptName, record, normalizedNameCache);
    addLocalFontLookupRecord(lookup.fullNames, record.fullName, record, normalizedNameCache);
    addLocalFontLookupRecord(lookup.familyStyles, `${record.family} ${record.style}`, record, normalizedNameCache);
    addLocalFontLookupRecord(lookup.families, record.family, record, normalizedNameCache);
  }
  return lookup;
}

function resolveLocalFontFromLookup(fontName: string, lookup: LocalFontLookup): LocalFontRecord | null {
  const target = normalizeFontAlias(fontName);
  if (!target) return null;
  const matches = lookup.aliases.get(target) ?? [];
  if (matches.length === 0) return null;
  // 같은 원본의 한글·영문 파일은 한 이름에 함께 대응할 수 있다. 이전 감지에서
  // 추가된 단일 presence probe를 그 복수 원본보다 정확한 face로 취급하지 않는다.
  const programs = matches.filter(record => record.detectionSource === 'local-font-access' && record.postscriptName);
  const eligible = programs.length ? programs : matches;
  const uniqueMatch = (records: readonly LocalFontRecord[] | undefined): LocalFontRecord | null => {
    const candidates = records?.filter(record => eligible.includes(record)) ?? [];
    return candidates.length === 1 ? candidates[0] : null;
  };
  return uniqueMatch(lookup.postscriptNames.get(target))
    ?? uniqueMatch(lookup.fullNames.get(target))
    ?? uniqueMatch(lookup.familyStyles.get(target))
    // family만으로 여러 style face가 매칭되면 임의 face를 고르지 않는다.
    ?? uniqueMatch(lookup.families.get(target))
    ?? (eligible.length === 1 ? eligible[0] : null);
}

function emptySfntFontNames(): SfntFontNames {
  return { families: [], fullNames: [], postscriptNames: [], styles: [] };
}

function byteRangeAvailable(view: DataView, offset: number, length: number): boolean {
  return Number.isSafeInteger(offset)
    && Number.isSafeInteger(length)
    && offset >= 0
    && length >= 0
    && offset <= view.byteLength
    && length <= view.byteLength - offset;
}

function sfntTag(view: DataView, offset: number): string {
  if (!byteRangeAvailable(view, offset, 4)) return '';
  return String.fromCharCode(
    view.getUint8(offset),
    view.getUint8(offset + 1),
    view.getUint8(offset + 2),
    view.getUint8(offset + 3),
  );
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

function parseSfntNameTable(buffer: ArrayBuffer): SfntFontNames {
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

async function readSfntFontNames(fontData: FontData): Promise<SfntFontNames> {
  if (!fontData.blob) return emptySfntFontNames();
  try {
    const blob = await fontData.blob();
    if (blob.size < 12) return emptySfntFontNames();
    const header = new DataView(await blob.slice(0, 12).arrayBuffer());
    if (header.getUint32(0) === 0x74746366) {
      const selected = matchingCollectionFace(await blob.arrayBuffer(), fontData);
      return selected ? readSfntFontNames({ ...fontData, blob: async () => new Blob([selected]) }) : emptySfntFontNames();
    }
    const tableCount = header.getUint16(4, false);
    const directoryLength = 12 + tableCount * 16;
    if (blob.size < directoryLength) return emptySfntFontNames();
    const directory = new DataView(await blob.slice(0, directoryLength).arrayBuffer());
    const metadata = emptySfntFontNames();
    let headStyle: number | undefined;
    for (let index = 0; index < tableCount; index += 1) {
      const recordOffset = 12 + index * 16;
      const tag = sfntTag(directory, recordOffset);
      if (tag !== 'name' && tag !== 'OS/2' && tag !== 'head') continue;
      const offset = directory.getUint32(recordOffset + 8, false);
      const length = directory.getUint32(recordOffset + 12, false);
      if (offset > blob.size || length > blob.size - offset) continue;
      if (tag === 'name') {
        Object.assign(metadata, parseSfntNameTable(await blob.slice(offset, offset + length).arrayBuffer()));
      } else if (tag === 'OS/2' && length >= 6) {
        const os2 = new DataView(await blob.slice(offset, offset + Math.min(length, 64)).arrayBuffer());
        const weightClass = os2.getUint16(4, false);
        if (weightClass >= 1 && weightClass <= 1000) metadata.weightClass = weightClass;
        if (os2.byteLength >= 64) metadata.italic = (os2.getUint16(62, false) & 0x0201) !== 0;
      } else if (tag === 'head' && length >= 46) {
        headStyle = new DataView(await blob.slice(offset, offset + 46).arrayBuffer()).getUint16(44, false);
      }
    }
    if (headStyle !== undefined) {
      metadata.weightClass ??= (headStyle & 1) !== 0 ? 700 : 400;
      metadata.italic ??= (headStyle & 2) !== 0;
    }
    return metadata;
  } catch {
    // 메타데이터 보강 실패는 감지 자체를 실패시키지 않고 API 기본 이름만 사용한다.
  }
  return emptySfntFontNames();
}

function preferredLocalFontDisplayName(fullNames: readonly string[], families: readonly string[]): string {
  return fullNames.find(name => HANGUL_RE.test(name))
    ?? families.find(name => HANGUL_RE.test(name))
    ?? fullNames[0]
    ?? families[0]
    ?? '';
}

/** UTF-8/UTF-16 이름을 legacy code page로 오독했을 때의 전형적인 깨짐을 제외한다. */
function isUsableFontDisplayName(value: string): boolean {
  if (!value.trim() || /[\u0000-\u001f\u007f-\u009f\ufffd]/.test(value)) return false;
  return !/[\u00ab\u00bb\u00c2\u00c3\u00d0\u00db]/.test(value);
}

function makeLocalFontRecord(
  fontData: Pick<FontData, 'family' | 'fullName' | 'postscriptName' | 'style'>,
  sfntNames: SfntFontNames = emptySfntFontNames(),
  detectionSource: LocalFontDetectionSource = 'local-font-access',
): LocalFontRecord | null {
  const families = normalizeFontNames([fontData.family, ...sfntNames.families]);
  const fullNames = normalizeFontNames([fontData.fullName, ...sfntNames.fullNames]);
  const postscriptNames = normalizeFontNames([fontData.postscriptName, ...sfntNames.postscriptNames]);
  const styles = normalizeFontNames([fontData.style, ...sfntNames.styles]);
  const family = normalizeFontNames([fontData.family])[0] ?? families[0] ?? fullNames[0] ?? postscriptNames[0];
  if (!family) return null;

  const aliases = normalizeFontNames([
    ...families,
    ...fullNames,
    ...postscriptNames,
    ...families.flatMap(familyName => styles.map(style => `${familyName} ${style}`)),
  ]);
  return {
    family,
    fullName: fullNames[0] ?? family,
    // Local Font Access filters by the API identifier. Localized SFNT aliases
    // remain display/lookup names; their locale sort order is not face identity.
    postscriptName: normalizeFontNames([fontData.postscriptName])[0] ?? postscriptNames[0] ?? '',
    style: styles[0] ?? '',
    ...(sfntNames.weightClass !== undefined ? { weightClass: sfntNames.weightClass } : {}),
    ...(sfntNames.italic !== undefined ? { italic: sfntNames.italic } : {}),
    displayName: preferredLocalFontDisplayName(fullNames, families) || family,
    aliases,
    detectionSource,
  };
}

function normalizeLocalFontRecords(
  value: unknown,
  defaultSource: LocalFontDetectionSource = 'local-font-access',
): LocalFontRecord[] {
  if (!Array.isArray(value)) return [];
  const records = new Map<string, LocalFontRecord>();
  for (const candidate of value) {
    if (!candidate || typeof candidate !== 'object') continue;
    const data = candidate as Partial<LocalFontRecord>;
    const record = makeLocalFontRecord({
      family: typeof data.family === 'string' ? data.family : '',
      fullName: typeof data.fullName === 'string' ? data.fullName : '',
      postscriptName: typeof data.postscriptName === 'string' ? data.postscriptName : '',
      style: typeof data.style === 'string' ? data.style : '',
    }, {
      families: [],
      fullNames: [],
      postscriptNames: [],
      styles: [],
      ...(Number.isInteger(data.weightClass) && data.weightClass! >= 1 && data.weightClass! <= 1000
        ? { weightClass: data.weightClass } : {}),
      ...(typeof data.italic === 'boolean' ? { italic: data.italic } : {}),
    }, data.detectionSource === 'font-presence-probe' || data.detectionSource === 'local-font-access'
      ? data.detectionSource
      : defaultSource);
    if (!record) continue;
    const aliases = normalizeFontNames([...record.aliases, ...(Array.isArray(data.aliases) ? data.aliases : [])]);
    const displayCandidates = [
      typeof data.displayName === 'string' ? data.displayName.trim() : '',
      typeof data.fullName === 'string' ? data.fullName.trim() : '',
      typeof data.family === 'string' ? data.family.trim() : '',
      ...aliases,
    ].filter(isUsableFontDisplayName);
    const displayName = displayCandidates.find(name => HANGUL_RE.test(name))
      ?? displayCandidates[0]
      ?? preferredLocalFontDisplayName(aliases.filter(name => HANGUL_RE.test(name)), [record.fullName, record.family])
      ?? record.family;
    const normalized = { ...record, displayName, aliases };
    const key = normalizeFontAlias(normalized.postscriptName || normalized.fullName || normalized.family);
    if (key && !records.has(key)) records.set(key, normalized);
  }
  const values = Array.from(records.values());
  const programAliases = new Set(values
    .filter(record => record.detectionSource === 'local-font-access' && record.postscriptName)
    .flatMap(record => record.aliases.map(normalizeFontAlias)));
  return values.filter(record => record.detectionSource !== 'font-presence-probe'
    || !programAliases.has(normalizeFontAlias(record.family)))
    .sort((a, b) => a.displayName.localeCompare(b.displayName, 'ko'));
}

function recordsFromFamilies(
  families: readonly string[],
  detectionSource: LocalFontDetectionSource = 'font-presence-probe',
): LocalFontRecord[] {
  return normalizeLocalFontRecords(
    families.map(family => ({ family, fullName: family, postscriptName: '', style: '', detectionSource })),
    detectionSource,
  );
}

function snapshotRecords(snapshot: LocalFontSnapshot | null): LocalFontRecord[] {
  if (!snapshot) return [];
  return snapshot.fontRecords?.length
    ? normalizeLocalFontRecords(snapshot.fontRecords, snapshot.source)
    : recordsFromFamilies(snapshot.families, snapshot.source);
}

function cacheLocalFontSnapshot(snapshot: LocalFontSnapshot | null): void {
  cachedSnapshot = snapshot;
  cachedFontRecords = snapshotRecords(snapshot);
  cachedFontLookup = buildLocalFontLookup(cachedFontRecords);
}

async function collectLocalFontRecords(fontDataList: readonly FontData[]): Promise<LocalFontRecord[]> {
  const records: Array<LocalFontRecord | null> = new Array(fontDataList.length).fill(null);
  let nextIndex = 0;
  const worker = async (): Promise<void> => {
    while (nextIndex < fontDataList.length) {
      const index = nextIndex;
      nextIndex += 1;
      const fontData = fontDataList[index];
      records[index] = makeLocalFontRecord(fontData, await readSfntFontNames(fontData), 'local-font-access');
    }
  };
  await Promise.all(Array.from(
    { length: Math.min(LOCAL_FONT_NAME_READ_CONCURRENCY, fontDataList.length) },
    () => worker(),
  ));
  return normalizeLocalFontRecords(records.filter((record): record is LocalFontRecord => record !== null));
}

function normalizeSnapshot(value: unknown): LocalFontSnapshot | null {
  if (!value || typeof value !== 'object') return null;
  const data = value as Partial<LocalFontSnapshot>;
  if (data.source !== 'local-font-access' && data.source !== 'font-presence-probe') return null;
  if (typeof data.detectedAt !== 'string' || !data.detectedAt) return null;
  if (data.version !== 1 && data.version !== 2 && data.version !== 3) return null;
  const records = data.version >= 2
    ? normalizeLocalFontRecords(data.fontRecords, data.source)
    : [];
  return makeSnapshot(
    records.length > 0 ? records : recordsFromFamilies(normalizeFamilies(data.families), data.source),
    data.source,
    {
      checkedFamilies: data.version === 3 || data.source === 'font-presence-probe'
        ? data.checkedFamilies
        : undefined,
      probedFamilies: data.version === 3 ? data.probedFamilies : undefined,
      unresolvedFamilies: data.version === 3 ? data.unresolvedFamilies : undefined,
      detectedAt: data.detectedAt,
    },
  );
}

interface MakeSnapshotOptions {
  checkedFamilies?: readonly string[];
  probedFamilies?: readonly string[];
  unresolvedFamilies?: readonly string[];
  detectedAt?: string;
}

function makeSnapshot(
  records: readonly LocalFontRecord[],
  source: LocalFontDetectionSource,
  options: MakeSnapshotOptions = {},
): LocalFontSnapshot {
  const fontRecords = normalizeLocalFontRecords(records, source);
  const checkedFamilies = normalizeFamilies(options.checkedFamilies);
  const probedFamilies = normalizeFamilies(options.probedFamilies);
  const unresolvedFamilies = normalizeFamilies(options.unresolvedFamilies);
  return {
    version: 3,
    detectedAt: options.detectedAt ?? new Date().toISOString(),
    families: normalizeFamilies(fontRecords.map(record => record.family)),
    fontRecords,
    source,
    checkedFamilies: checkedFamilies.length > 0 ? checkedFamilies : undefined,
    probedFamilies: probedFamilies.length > 0 ? probedFamilies : undefined,
    unresolvedFamilies: unresolvedFamilies.length > 0 ? unresolvedFamilies : undefined,
  };
}

function cssQuoteFontFamily(name: string): string {
  return `"${name.replace(/\\/g, '\\\\').replace(/"/g, '\\"')}"`;
}

function createProbeContext(): CanvasRenderingContext2D | null {
  try {
    const documentLike = (globalThis as LocalFontGlobal).document;
    const canvas = documentLike?.createElement?.('canvas') as {
      getContext?: (contextId: '2d') => CanvasRenderingContext2D | null;
    } | null | undefined;
    return canvas?.getContext?.('2d') ?? null;
  } catch {
    return null;
  }
}

function measureWithFamily(
  context: Pick<CanvasRenderingContext2D, 'font' | 'measureText'>,
  family: string,
  text: string,
): number {
  setRawCanvasFont(context, `${PROBE_FONT_SIZE}px ${family}`);
  return context.measureText(text).width;
}

function isFamilyLikelyAvailable(
  context: Pick<CanvasRenderingContext2D, 'font' | 'measureText'>,
  family: string,
): boolean {
  const quoted = cssQuoteFontFamily(family);
  for (const fallback of PROBE_FALLBACKS) {
    for (const text of PROBE_TEXTS) {
      const baseWidth = measureWithFamily(context, fallback, text);
      const candidateWidth = measureWithFamily(context, `${quoted}, ${fallback}`, text);
      if (Math.abs(candidateWidth - baseWidth) > PROBE_WIDTH_EPSILON) {
        return true;
      }
    }
  }
  return false;
}

async function probeCandidateFamilies(candidateFamilies: readonly string[]): Promise<string[]> {
  const context = createProbeContext();
  if (!context) return [];
  const found: string[] = [];
  for (const family of normalizeFamilies(candidateFamilies)) {
    if (GENERIC_FONTS.has(family)) continue;
    if (typeof FontFace !== 'undefined') {
      // 문서 CSS의 한양→HY 대체나 웹폰트는 로컬 설치 증거가 아니다.
      // 같은 이름의 local()만 확인하고 이 face를 document.fonts에 등록하지 않는다.
      // 기호 전용 프로그램은 probe 문자열의 폭이 같아도 로컬에 존재할 수 있다.
      // 이 결과는 존재 확인이며 실제 프로그램 바이트·다른 이름의 별칭 인증은 아니다.
      try {
        const face = new FontFace(family, `local(${cssQuoteFontFamily(family)})`);
        await face.load();
        if (face.status === 'loaded') found.push(family);
      } catch { /* 없는 원본을 표시용 대체 face로 수집하지 않는다. */ }
    } else if (isFamilyLikelyAvailable(context, family)) {
      // FontFace API가 없는 환경의 기존 제한적 존재 검사다.
      found.push(family);
    }
  }
  return found;
}

function unresolvedCandidateFamilies(
  records: readonly LocalFontRecord[],
  candidateFamilies: readonly string[],
): string[] {
  const lookup = buildLocalFontLookup(records);
  return normalizeFamilies(candidateFamilies)
    .filter(family => !GENERIC_FONTS.has(family))
    // 이름이 복수 face에 대응하는 것과 열거에서 이름 자체가 빠진 것은 다르다.
    .filter(family => !lookup.aliases.get(normalizeFontAlias(family))?.length);
}

const GENERIC_FONTS = new Set(['serif', 'sans-serif', 'monospace']);

function getChromeApi(): ChromeLike | null {
  return (globalThis as typeof globalThis & { chrome?: ChromeLike }).chrome ?? null;
}

function getChromeStorageLocal(): ChromeStorageAreaLike | null {
  return getChromeApi()?.storage?.local ?? null;
}

function getBrowserApi(): BrowserLike | null {
  return (globalThis as typeof globalThis & { browser?: BrowserLike }).browser ?? null;
}

function getBrowserStorageLocal(): ChromeStorageAreaLike | null {
  return getBrowserApi()?.storage?.local ?? null;
}

function getExtensionStorageLocal(): { kind: 'chrome-storage-local' | 'browser-storage-local'; storage: ChromeStorageAreaLike } | null {
  const chromeStorage = getChromeStorageLocal();
  if (chromeStorage) return { kind: 'chrome-storage-local', storage: chromeStorage };
  const browserStorage = getBrowserStorageLocal();
  if (browserStorage) return { kind: 'browser-storage-local', storage: browserStorage };
  return null;
}

function getStorageKind(): LocalFontStorageKind {
  const extensionStorage = getExtensionStorageLocal();
  if (extensionStorage) return extensionStorage.kind;
  try {
    if ((globalThis as typeof globalThis & { localStorage?: Storage }).localStorage) {
      return 'local-storage';
    }
  } catch {
    return 'none';
  }
  return 'none';
}

function chromeLastErrorMessage(): string | null {
  return getChromeApi()?.runtime?.lastError?.message ?? null;
}

function isThenable<T>(value: unknown): value is Promise<T> {
  return !!value && typeof (value as { then?: unknown }).then === 'function';
}

function chromeGet(storage: ChromeStorageAreaLike, key: string): Promise<Record<string, unknown>> {
  return new Promise((resolve, reject) => {
    let settled = false;
    const settle = (fn: () => void) => {
      if (settled) return;
      settled = true;
      fn();
    };
    try {
      const result = storage.get(key, (items) => {
        const err = chromeLastErrorMessage();
        if (err) {
          settle(() => reject(new Error(err)));
        } else {
          settle(() => resolve(items ?? {}));
        }
      });
      if (isThenable<Record<string, unknown>>(result)) {
        result.then(
          (items) => settle(() => resolve(items ?? {})),
          (error) => settle(() => reject(error)),
        );
      }
    } catch (error) {
      settle(() => reject(error));
    }
  });
}

function chromeSet(storage: ChromeStorageAreaLike, items: Record<string, unknown>): Promise<void> {
  return new Promise((resolve, reject) => {
    let settled = false;
    const settle = (fn: () => void) => {
      if (settled) return;
      settled = true;
      fn();
    };
    try {
      const result = storage.set(items, () => {
        const err = chromeLastErrorMessage();
        if (err) {
          settle(() => reject(new Error(err)));
        } else {
          settle(() => resolve());
        }
      });
      if (isThenable<void>(result)) {
        result.then(
          () => settle(() => resolve()),
          (error) => settle(() => reject(error)),
        );
      }
    } catch (error) {
      settle(() => reject(error));
    }
  });
}

function chromeRemove(storage: ChromeStorageAreaLike, key: string): Promise<void> {
  return new Promise((resolve, reject) => {
    let settled = false;
    const settle = (fn: () => void) => {
      if (settled) return;
      settled = true;
      fn();
    };
    try {
      const result = storage.remove(key, () => {
        const err = chromeLastErrorMessage();
        if (err) {
          settle(() => reject(new Error(err)));
        } else {
          settle(() => resolve());
        }
      });
      if (isThenable<void>(result)) {
        result.then(
          () => settle(() => resolve()),
          (error) => settle(() => reject(error)),
        );
      }
    } catch (error) {
      settle(() => reject(error));
    }
  });
}

function localStorageRef(): Storage | null {
  try {
    return (globalThis as typeof globalThis & { localStorage?: Storage }).localStorage ?? null;
  } catch {
    return null;
  }
}

async function readStoredSnapshot(): Promise<LocalFontSnapshot | null> {
  lastStorageError = null;
  const extensionStorage = getExtensionStorageLocal();
  if (extensionStorage) {
    try {
      const data = await chromeGet(extensionStorage.storage, STORAGE_KEY);
      return normalizeSnapshot(data[STORAGE_KEY]);
    } catch (error) {
      lastStorageError = error instanceof Error ? error.message : String(error);
      return null;
    }
  }

  const storage = localStorageRef();
  if (!storage) return null;
  try {
    const raw = storage.getItem(STORAGE_KEY);
    return raw ? normalizeSnapshot(JSON.parse(raw)) : null;
  } catch (error) {
    lastStorageError = error instanceof Error ? error.message : String(error);
    return null;
  }
}

async function writeStoredSnapshot(snapshot: LocalFontSnapshot): Promise<void> {
  lastStorageError = null;
  const extensionStorage = getExtensionStorageLocal();
  if (extensionStorage) {
    try {
      await chromeSet(extensionStorage.storage, { [STORAGE_KEY]: snapshot });
    } catch (error) {
      lastStorageError = error instanceof Error ? error.message : String(error);
    }
    return;
  }

  const storage = localStorageRef();
  if (!storage) return;
  try {
    storage.setItem(STORAGE_KEY, JSON.stringify(snapshot));
  } catch (error) {
    lastStorageError = error instanceof Error ? error.message : String(error);
  }
}

async function removeStoredSnapshot(): Promise<void> {
  lastStorageError = null;
  const extensionStorage = getExtensionStorageLocal();
  if (extensionStorage) {
    try {
      await chromeRemove(extensionStorage.storage, STORAGE_KEY);
    } catch (error) {
      lastStorageError = error instanceof Error ? error.message : String(error);
    }
    return;
  }

  const storage = localStorageRef();
  if (!storage) return;
  try {
    storage.removeItem(STORAGE_KEY);
  } catch (error) {
    lastStorageError = error instanceof Error ? error.message : String(error);
  }
}

/**
 * 저장된 로컬 글꼴 감지 결과를 로드한다.
 * 이 함수는 queryLocalFonts()를 호출하지 않는다.
 */
export async function loadStoredLocalFonts(): Promise<LocalFontSnapshot | null> {
  const snapshot = await readStoredSnapshot();
  cacheLocalFontSnapshot(snapshot);
  storageLoaded = true;
  return snapshot;
}

/** 저장된 로컬 글꼴 감지 결과와 런타임 캐시를 초기화한다. */
export async function clearStoredLocalFonts(): Promise<void> {
  catalogGeneration++;
  grantedCatalogRefresh = null;
  cacheLocalFontSnapshot(null);
  storageLoaded = true;
  localFontBytesByPostscriptName.clear();
  automaticallyCheckedProgramNames.clear();
  await removeStoredSnapshot();
}

/**
 * 로컬 글꼴을 감지하여 family 목록을 반환한다.
 * - 중복 제거, 한국어 로케일 정렬
 * - 기본 반환값은 기존 UI 호환을 위해 REGISTERED_FONTS에 이미 등록된 글꼴을 제외
 * - includeRegistered=true면 문서 상태 분석용 전체 family 목록을 반환
 * - 캐시/저장소 결과가 있으면 권한 프롬프트 없이 즉시 반환
 */
export async function detectLocalFonts(options: DetectLocalFontsOptions = {}): Promise<string[]> {
  const generation = catalogGeneration;
  if (!options.force) {
    if (cachedSnapshot) return getLocalFonts({ includeRegistered: options.includeRegistered });
    if (!storageLoaded) {
      await loadStoredLocalFonts();
      if (cachedSnapshot) return getLocalFonts({ includeRegistered: options.includeRegistered });
    }
  }

  const checkedFamilies = normalizeFamilies([
    ...(cachedSnapshot?.checkedFamilies ?? []),
    ...(options.candidateFamilies ?? []),
  ]);
  let snapshot: LocalFontSnapshot | null = null;
  if (isLocalFontAccessSupported()) {
    const queryLocalFonts = (globalThis as LocalFontGlobal).queryLocalFonts!;
    const fontDataList = await queryLocalFonts();
    const enumeratedRecords = await collectLocalFontRecords(fontDataList);
    const probeCandidates = unresolvedCandidateFamilies(enumeratedRecords, checkedFamilies);
    const probedFamilies = isFontPresenceProbeSupported()
      ? await probeCandidateFamilies(probeCandidates)
      : [];
    const records = [
      ...enumeratedRecords,
      ...recordsFromFamilies(probedFamilies, 'font-presence-probe'),
    ];
    snapshot = makeSnapshot(records, 'local-font-access', {
      checkedFamilies,
      probedFamilies,
      unresolvedFamilies: unresolvedCandidateFamilies(records, checkedFamilies),
    });
  } else if (isFontPresenceProbeSupported() && checkedFamilies.length > 0) {
    const families = await probeCandidateFamilies(checkedFamilies);
    const records = recordsFromFamilies(families, 'font-presence-probe');
    snapshot = makeSnapshot(records, 'font-presence-probe', {
      checkedFamilies,
      probedFamilies: families,
      unresolvedFamilies: unresolvedCandidateFamilies(records, checkedFamilies),
    });
  }

  if (generation !== catalogGeneration) return getLocalFonts({ includeRegistered: options.includeRegistered });
  if (!snapshot) return [];

  localFontBytesByPostscriptName.clear();
  cacheLocalFontSnapshot(snapshot);
  // 방금 전체 목록과 문서 후보를 확인했으므로 같은 갱신에서 다시 열거하지 않는다.
  for (const name of checkedFamilies) automaticallyCheckedProgramNames.add(normalizeFontAlias(name));
  storageLoaded = true;
  await writeStoredSnapshot(snapshot);
  console.log(`[LocalFonts] ${cachedFontRecords.length}개 로컬 글꼴 감지됨 (${snapshot.source})`);
  return getLocalFonts({ includeRegistered: options.includeRegistered });
}

/** 존재만 저장된 문서 원본은 이미 승인된 권한으로 실제 프로그램을 확인한다. */
export async function prepareDocumentLocalFontPrograms(fontNames: readonly string[]): Promise<void> {
  // 브라우저 권한과 앱에서 감지를 선택한 상태는 별개다. 초기화·대체 선택 후에는
  // 권한이 남아 있더라도 새 감지 선택 없이 목록을 자동으로 복원하지 않는다.
  if (!cachedSnapshot || !isLocalFontAccessSupported()) return;
  const missing = normalizeFontNames(fontNames).filter(name => {
    if (automaticallyCheckedProgramNames.has(normalizeFontAlias(name))) return false;
    const records = cachedFontLookup.aliases.get(normalizeFontAlias(name)) ?? [];
    return !records.some(record => record.postscriptName)
      && (!cachedSnapshot || records.some(record => record.detectionSource === 'font-presence-probe'));
  });
  if (!missing.length) return;
  try {
    // 자동 문서 열기는 새 권한 prompt를 띄우지 않는다. 저장된 존재 probe를 실제
    // face와 혼동하지 않으며, 기존 권한이 허용한 경우에만 카탈로그를 보완한다.
    const permission = await globalThis.navigator?.permissions?.query({ name: 'local-fonts' as PermissionName });
    if (permission?.state !== 'granted') return;
    if (!grantedCatalogRefresh) {
      grantedCatalogRefresh = detectLocalFonts({ force: true, candidateFamilies: missing })
        .then(() => undefined);
    }
    const pending = grantedCatalogRefresh;
    try {
      await pending;
      for (const name of missing) automaticallyCheckedProgramNames.add(normalizeFontAlias(name));
    } finally {
      if (grantedCatalogRefresh === pending) grantedCatalogRefresh = null;
    }
  } catch {
    // 권한 철회·지원하지 않는 Permissions API는 기존 대체 경로로 처리한다.
  }
}

/** 캐시된 로컬 글꼴 face 레코드를 반환한다. */
export function getLocalFontRecords(options: GetLocalFontsOptions = {}): LocalFontRecord[] {
  if (options.includeRegistered) return [...cachedFontRecords];
  return cachedFontRecords.filter(record => !record.aliases.some(name => REGISTERED_FONTS.has(name)));
}

/** 감지 전후 달라진 face의 모든 조회 이름이다. */
export function changedLocalFontNames(before: readonly LocalFontRecord[], after: readonly LocalFontRecord[]): string[] {
  const key = (record: LocalFontRecord): string => JSON.stringify({
    family: record.family, fullName: record.fullName, postscriptName: record.postscriptName,
    style: record.style, weightClass: record.weightClass, italic: record.italic,
    aliases: [...record.aliases].sort(), detectionSource: record.detectionSource,
  });
  const oldKeys = new Set(before.map(key));
  const newKeys = new Set(after.map(key));
  return [...new Set([...before.filter(record => !newKeys.has(key(record))),
    ...after.filter(record => !oldKeys.has(key(record)))].flatMap(record =>
    [record.family, record.fullName, record.postscriptName, ...record.aliases]))];
}

export function localFontNamesIntersect(left: readonly string[], right: readonly string[]): boolean {
  const names = new Set(left.map(normalizeFontAlias));
  return right.some(name => names.has(normalizeFontAlias(name)));
}

/** 캐시된 로컬 글꼴 목록을 동기적으로 반환 (감지 전이면 빈 배열) */
export function getLocalFonts(options: GetLocalFontsOptions = {}): string[] {
  return normalizeFamilies(getLocalFontRecords(options).map(record => record.displayName));
}

/** 캐시된 전체 로컬 글꼴 목록을 반환한다. */
export function getDetectedLocalFonts(): string[] {
  return cachedSnapshot ? [...cachedSnapshot.families] : [];
}

/** HWP/CSS 글꼴명에서 동일한 설치 글꼴 face를 찾는다. */
export function resolveLocalFont(fontName: string): LocalFontRecord | null {
  return resolveLocalFontFromLookup(fontName, cachedFontLookup);
}

/** 같은 family·스타일의 실제 face만 프로그램 형식 비교 대상으로 반환한다. */
export function resolveLocalFontProgramCandidates(fontName: string): LocalFontRecord[] {
  const target = normalizeFontAlias(fontName);
  const matches = (cachedFontLookup.aliases.get(target) ?? [])
    .filter(record => record.detectionSource === 'local-font-access' && record.postscriptName);
  const exact = resolveLocalFont(fontName);
  const exactFamily = matches.filter(record => normalizeFontAlias(record.family) === target);
  // 명시한 PostScript 이름을 먼저 존중하고, family 조회에서는 동명 별칭보다 실제 family를 우선한다.
  const candidates = exactFamily.length && normalizeFontAlias(exact?.postscriptName) !== target
    ? exactFamily : matches;
  const exactProgram = exact && candidates.includes(exact) ? exact : undefined;
  // 정확한 이름이 없고 여러 family가 별칭을 공유하면 선택을 보류한다.
  if (!exactProgram && new Set(candidates.map(record => normalizeFontAlias(record.family))).size > 1) return [];
  const reference = exactProgram ?? candidates.find(record =>
    (!record.weightClass || record.weightClass === 400) && !record.italic
    && /^(regular|normal|book|roman|보통|일반)$/i.test(record.style.trim()));
  if (!reference) return [];
  const family = normalizeFontAlias(reference.family);
  const style = normalizeFontAlias(reference.style);
  return candidates.filter(record => normalizeFontAlias(record.family) === family
    && normalizeFontAlias(record.style) === style
    && record.weightClass === reference.weightClass && record.italic === reference.italic);
}

/** CSS family와 달리 style별 native Typeface cache를 구분하는 안정 키다. */
export function localFontFaceKey(record: Pick<LocalFontRecord, 'family' | 'fullName' | 'postscriptName' | 'hostReference'>): string {
  return record.hostReference?.key
    || normalizeFontAlias(record.postscriptName || record.fullName || record.family);
}

function localFontRecordMatchesFontData(record: LocalFontRecord, fontData: FontData): boolean {
  const expectedPostscriptName = normalizeFontAlias(record.postscriptName);
  const actualPostscriptName = normalizeFontAlias(fontData.postscriptName);
  if (expectedPostscriptName && actualPostscriptName) {
    return expectedPostscriptName === actualPostscriptName;
  }
  const names = [fontData.family, fontData.fullName, fontData.postscriptName]
    .map(normalizeFontAlias)
    .filter(Boolean);
  const aliases = new Set(record.aliases.map(normalizeFontAlias));
  return names.some(name => aliases.has(name));
}

async function readLocalFontBytesBatch(records: readonly LocalFontRecord[]): Promise<Map<string, ArrayBuffer>> {
  const bytesByPostscriptName = new Map<string, ArrayBuffer>();
  if (cachedSnapshot?.source !== 'local-font-access') return bytesByPostscriptName;
  const queryLocalFonts = (globalThis as LocalFontGlobal).queryLocalFonts;
  const postscriptNames = normalizeFontNames(records.map(record => record.postscriptName));
  if (!queryLocalFonts || postscriptNames.length === 0) return bytesByPostscriptName;

  try {
    const candidates = await queryLocalFonts({ postscriptNames });
    await Promise.all(records.map(async (record) => {
      const fontData = candidates.find(candidate => localFontRecordMatchesFontData(record, candidate));
      if (!fontData?.blob) return;
      const bytes = await (await fontData.blob()).arrayBuffer();
      bytesByPostscriptName.set(normalizeFontAlias(record.postscriptName), bytes);
    }));
  } catch (error) {
    // 이미 승인된 글꼴을 다시 읽지 못해도 기본 Typeface fallback으로 계속 렌더한다.
    console.warn('[LocalFonts] CanvasKit용 SFNT 바이트 일괄 조회 실패:', error);
  }
  return bytesByPostscriptName;
}

/**
 * CanvasKit이 현재 문서의 local face를 등록할 때만 원본 SFNT 바이트를 일괄 조회한다.
 * 바이트는 localStorage나 session cache에 보존하지 않고, 동시에 들어온 같은
 * PostScript face 요청만 하나의 조회로 합친다.
 */
export async function loadLocalFontBytesFor(fontNames: readonly string[]): Promise<Map<string, ArrayBuffer>> {
  const recordsByPostscriptName = new Map<string, LocalFontRecord>();
  for (const fontName of fontNames) {
    const record = resolveLocalFont(fontName);
    if (!record?.postscriptName) continue;
    recordsByPostscriptName.set(normalizeFontAlias(record.postscriptName), record);
  }

  const missing = Array.from(recordsByPostscriptName.entries())
    .filter(([postscriptName]) => !localFontBytesByPostscriptName.has(postscriptName));
  if (missing.length > 0) {
    const records = missing.map(([, record]) => record);
    const batch = readLocalFontBytesBatch(records);
    for (const [postscriptName] of missing) {
      const pending = batch.then(
        bytesByPostscriptName => bytesByPostscriptName.get(postscriptName) ?? null,
      );
      localFontBytesByPostscriptName.set(postscriptName, pending);
      void pending.then(
        () => {
          if (localFontBytesByPostscriptName.get(postscriptName) === pending) {
            localFontBytesByPostscriptName.delete(postscriptName);
          }
        },
        () => {
          if (localFontBytesByPostscriptName.get(postscriptName) === pending) {
            localFontBytesByPostscriptName.delete(postscriptName);
          }
        },
      );
    }
  }

  const pendingByPostscriptName = new Map(
    Array.from(recordsByPostscriptName.keys(), postscriptName => [
      postscriptName,
      localFontBytesByPostscriptName.get(postscriptName),
    ] as const),
  );
  const result = new Map<string, ArrayBuffer>();
  for (const [postscriptName, record] of recordsByPostscriptName) {
    const bytes = await pendingByPostscriptName.get(postscriptName);
    if (bytes) result.set(localFontFaceKey(record), bytes);
  }
  return result;
}

/** 단일 face 요청도 일괄 조회 cache를 경유하는 편의 함수다. */
export async function loadLocalFontBytes(fontName: string): Promise<ArrayBuffer | null> {
  const record = resolveLocalFont(fontName);
  if (!record) return null;
  return (await loadLocalFontBytesFor([fontName])).get(localFontFaceKey(record)) ?? null;
}

const localProgramOrder = new WeakMap<ArrayBuffer, number>();

/** 선택된 collection face도 원래 컨테이너의 조회 우선순위를 보존한다. */
export function localFontProgramOrder(bytes: ArrayBuffer): number {
  return localProgramOrder.get(bytes) ??
    (bytes.byteLength >= 4 && [0x00010000, 0x74727565].includes(new DataView(bytes).getUint32(0)) ? 0 : 2);
}

/** TTC의 name ID 6으로 요청한 face를 고른다. 파일의 첫 face를 추정하지 않는다. */
function matchingCollectionFace(bytes: ArrayBuffer, record: Pick<LocalFontRecord, 'postscriptName'>): ArrayBuffer | null {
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
      if (!names.postscriptNames.some(name => normalizeFontAlias(name) === normalizeFontAlias(record.postscriptName))) continue;
      const selected = normalizeFontFaceData(bytes, face);
      if (selected) localProgramOrder.set(selected, view.getUint32(offset) === 0x4f54544f ? 2 : 1);
      return selected;
    }
  }
  return null;
}

/** 같은 원본 face는 TTF → TTC의 일치 face → OTF 순서로 고른다. */
export async function loadPreferredLocalFontBytes(record: LocalFontRecord): Promise<ArrayBuffer | null> {
  const query = (globalThis as LocalFontGlobal).queryLocalFonts;
  if (!query || !record.postscriptName || record.detectionSource !== 'local-font-access') return null;
  try {
    const candidates = await query({ postscriptNames: [record.postscriptName] });
    let collection: ArrayBuffer | null = null;
    let openType: ArrayBuffer | null = null;
    let fallback: ArrayBuffer | null = null;
    for (const candidate of candidates) {
      if (!candidate.blob || !localFontRecordMatchesFontData(record, candidate)) continue;
      const bytes = await (await candidate.blob()).arrayBuffer();
      if (bytes.byteLength < 4) continue;
      const signature = new DataView(bytes).getUint32(0);
      if (signature === 0x00010000 || signature === 0x74727565) return bytes;
      if (signature === 0x74746366) {
        const selected = matchingCollectionFace(bytes, record);
        if (selected && localFontProgramOrder(selected) === 1 && !collection) collection = selected;
        else if (selected && !openType) openType = selected;
        continue;
      }
      if (signature === 0x4f54544f && !openType) openType = bytes;
      // 형식 미확인 바이트도 기존처럼 FontFace 로드를 시도하되 공급 형식은 인증하지 않는다.
      if (!fallback && signature !== 0x74746366) fallback = bytes;
    }
    return collection ?? openType ?? fallback;
  } catch {
    return null;
  }
}

/** 현재 로컬 글꼴 감지/저장 상태를 반환한다. */
export function getLocalFontState(): LocalFontState {
  const method = getLocalFontDetectionMethod();
  // Local Font Access가 성공해도 설치 face 일부가 빠질 수 있으므로 전체 시스템 기준 complete를
  // 주장하지 않는다. 문서별 완료 여부는 checkedFamilies로 판정한다.
  const complete = false;
  const checkedFamilies = cachedSnapshot?.checkedFamilies ?? [];
  return {
    supported: method !== null,
    method,
    loaded: storageLoaded,
    stored: cachedSnapshot !== null,
    source: cachedSnapshot?.source ?? null,
    complete,
    storage: getStorageKind(),
    // 설정 화면과 목록 모두 저장된 face 수를 표시한다. family는 여러 face를 합친다.
    count: cachedFontRecords.length,
    checkedFamilies,
    probedFamilies: cachedSnapshot?.probedFamilies ?? [],
    unresolvedFamilies: cachedSnapshot?.unresolvedFamilies ?? [],
    detectedAt: cachedSnapshot?.detectedAt ?? null,
    lastError: lastStorageError,
  };
}

/** 테스트 전용: 모듈 내부 캐시를 초기화한다. */
export function resetLocalFontsForTests(): void {
  cacheLocalFontSnapshot(null);
  storageLoaded = false;
  lastStorageError = null;
  localFontBytesByPostscriptName.clear();
  automaticallyCheckedProgramNames.clear();
  grantedCatalogRefresh = null;
}


// Host catalogs are deliberately separate from the browser/CSS presence snapshot.
const hostFontSource = new HostFontSource();
let hostLookupGeneration = -1;
let hostLookupReferences: readonly HostFontReference[] = [];
let hostRecords: LocalFontRecord[] = [];
let hostLookup = emptyLocalFontLookup();
hostFontSource.subscribe(() => {
  hostLookupGeneration = -1;
  hostLookupReferences = [];
  hostRecords = [];
  hostLookup = emptyLocalFontLookup();
});

export interface LocalFontStyleRequest { weight: number; slant: 'normal' | 'italic' | 'oblique' }

export function setHostFontProvider(provider: HostFontProvider | null, options: HostFontOptions = {}): Promise<void> {
  return hostFontSource.setProvider(provider, options);
}
export function onHostFontsChanged(listener: () => void): () => void {
  return hostFontSource.subscribe(listener);
}
export function releaseHostLayoutPrograms(): void { hostFontSource.releaseLayoutPrograms(); }
export function hostFontLayoutEnabled(): boolean { return hostFontSource.layoutEnabled; }
export function hasHostFontProvider(): boolean { return hostFontSource.active; }
export function prepareHostFontCatalog(): Promise<void> { return hostFontSource.ready(); }
export function getHostFontState(): { active: boolean; generation: number; count: number; lastError: string | null } {
  return { active: hostFontSource.active, generation: hostFontSource.generation,
    count: hostFontSource.references().length, lastError: hostFontSource.lastError };
}

function currentHostRecords(): LocalFontRecord[] {
  const references = hostFontSource.references();
  // The catalog can finish loading without changing the invalidation generation.
  if (hostLookupGeneration !== hostFontSource.generation
    || references[0]?.face !== hostLookupReferences[0]?.face || references.length !== hostLookupReferences.length) {
    hostLookupGeneration = hostFontSource.generation;
    hostLookupReferences = references;
    hostRecords = references.map(reference => {
      const face = reference.face;
      return { family: face.family, fullName: face.fullName, postscriptName: face.postscriptName,
        style: face.style, displayName: face.fullName,
        aliases: normalizeFontNames([face.family, face.fullName, face.postscriptName,
          `${face.family} ${face.style}`, ...(face.aliases ?? [])]), hostReference: reference };
    });
    hostLookup = buildLocalFontLookup(hostRecords);
  }
  return hostRecords;
}

/** Renderer-only resolution. OS/CSS presence probes keep using resolveLocalFont. */
export function resolveRendererLocalFont(name: string, style?: LocalFontStyleRequest): LocalFontRecord | null {
  if (!hostFontSource.active) return resolveLocalFont(name);
  const target = normalizeFontAlias(name);
  currentHostRecords();
  const candidates = hostLookup.aliases.get(target) ?? [];
  const postscript = hostLookup.postscriptNames.get(target) ?? [];
  if (postscript.length) return postscript.length === 1 ? postscript[0] : null;
  // A Regular face often has fullName === family. A shared family alias must still
  // select Bold/Italic from the run style instead of treating that name as exact.
  if (candidates.length === 1) {
    const record = candidates[0];
    if ([record.fullName, `${record.family} ${record.style}`].some(value => normalizeFontAlias(value) === target)
      && normalizeFontAlias(record.family) !== target) return record;
  }
  if (!style) return resolveLocalFontFromLookup(name, hostLookup);
  const styled = candidates.filter(record => record.hostReference?.face.weight === style.weight
    && record.hostReference?.face.slant === style.slant);
  if (styled.length) return styled.length === 1 ? styled[0] : null;
  // Document styles expose an italic flag, while host catalogs can distinguish
  // italic from oblique. Prefer the exact slant, then its inclined counterpart.
  if (style.slant === 'normal') return null;
  const alternate = candidates.filter(record => record.hostReference?.face.weight === style.weight
    && record.hostReference?.face.slant === (style.slant === 'italic' ? 'oblique' : 'italic'));
  return alternate.length === 1 ? alternate[0] : null;
}

/** 같은 family/style의 분할 프로그램을 호스트가 열거한 순서대로 반환한다.
 * 명시 PostScript 이름이나 중복 식별자의 모호성은 기존처럼 해소하지 않는다. */
export function resolveRendererLocalFontCandidates(name: string, style: LocalFontStyleRequest): LocalFontRecord[] {
  const single = resolveRendererLocalFont(name, style);
  if (single) return [single];
  if (!hostFontSource.active) return [];
  const target = normalizeFontAlias(name);
  currentHostRecords();
  if (hostLookup.postscriptNames.has(target)) return [];
  const candidates = hostLookup.aliases.get(target) ?? [];
  const exact = candidates.filter(record => record.hostReference?.face.weight === style.weight
    && record.hostReference?.face.slant === style.slant);
  const alternate = style.slant === 'normal' ? [] : candidates.filter(record =>
    record.hostReference?.face.weight === style.weight
    && record.hostReference?.face.slant === (style.slant === 'italic' ? 'oblique' : 'italic'));
  const selected = exact.length ? exact : alternate;
  if (selected.length < 2 || new Set(selected.map(record => normalizeFontAlias(record.family))).size !== 1) return [];
  const ids = selected.map(record => normalizeFontAlias(record.postscriptName));
  if (ids.some(id => !id) || new Set(ids).size !== ids.length) return [];
  return selected;
}

/** Consume the selected face directly, rather than resolving its name a second time. */
export async function loadRendererLocalFont(record: LocalFontRecord): Promise<HostFontData | null> {
  if (record.hostReference) return hostFontSource.read(record.hostReference);
  const bytes = await loadPreferredLocalFontBytes(record);
  return bytes ? { bytes, faceIndex: 0 } : null;
}

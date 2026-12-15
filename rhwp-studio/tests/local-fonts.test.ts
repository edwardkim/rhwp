// 관계형: 로컬 face 식별·SFNT 이름/형식·복수 프로그램·초기화와 승인 상태를 검사한다.
// Native/fresh WASM 일치율: 비해당. 설치 글꼴이나 문서의 px 배치를 고정하지 않는다.
// 주석 갱신: 2026-11-18 21:18:50 KST. HY·한양의 재감지 신원과 CSS 대체 오인도 검사한다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { normalizeFontFaceData } from '../src/core/sfnt-face.ts';

import {
  clearStoredLocalFonts,
  changedLocalFontNames,
  detectLocalFonts,
  getDetectedLocalFonts,
  getLocalFontRecords,
  getLocalFontState,
  getLocalFonts,
  localFontFaceKey,
  localFontNamesIntersect,
  loadLocalFontBytes,
  loadLocalFontBytesFor,
  loadPreferredLocalFontBytes,
  loadStoredLocalFonts,
  resetLocalFontsForTests,
  resolveLocalFont,
  resolveLocalFontProgramCandidates,
  type LocalFontSnapshot,
} from '../src/core/local-fonts.ts';
import { analyzeDocumentFonts } from '../src/core/document-font-status.ts';
import { fontFamilyChainForDisplay } from '../src/core/font-substitution.ts';
import {
  rememberRawCanvasFontDescriptor,
  resetRawCanvasFontDescriptorForTests,
} from '../src/core/canvas-font-raw.ts';

const STORAGE_KEY = 'rhwp-local-fonts';

test('재감지는 HY와 한양 여섯 계열을 실제 SFNT 이름별로 따로 수집한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = { browser: g.browser, chrome: g.chrome, document: g.document,
    localStorage: g.localStorage, queryLocalFonts: g.queryLocalFonts };
  const pairs = ['중고딕', '신명조', '견고딕', '견명조', '그래픽', '궁서'];
  const names = pairs.flatMap(suffix => [`HY${suffix}`, `한양${suffix}`]);
  let available = names;
  resetLocalFontsForTests();
  g.browser = undefined; g.chrome = undefined; g.document = undefined; g.localStorage = createStorage();
  g.queryLocalFonts = async () => available.map(family => ({ family, fullName: family,
    postscriptName: `${family}-Original`, style: 'Regular',
    blob: async () => new Blob([createSfntWithNameRecords([
      { nameId: 1, value: family }, { nameId: 2, value: 'Regular' },
      { nameId: 4, value: family }, { nameId: 6, value: `${family}-Original` },
    ])]),
  }));
  try {
    await detectLocalFonts({ force: true, candidateFamilies: names, includeRegistered: true });
    assert.equal(getLocalFontRecords({ includeRegistered: true }).length, 12);
    for (const name of names) {
      assert.deepEqual(resolveLocalFontProgramCandidates(name).map(record => record.postscriptName),
        [`${name}-Original`], '다른 이름의 원본을 같은 family로 합치지 않는다');
    }
    available = pairs.map(suffix => `HY${suffix}`);
    await detectLocalFonts({ force: true, candidateFamilies: names, includeRegistered: true });
    for (const suffix of pairs) {
      assert.equal(resolveLocalFontProgramCandidates(`한양${suffix}`).length, 0,
        '재감지 때 사라진 한양 원본을 남은 HY 글꼴로 되살리지 않는다');
      assert.equal(resolveLocalFontProgramCandidates(`HY${suffix}`).length, 1);
    }
  } finally {
    await clearStoredLocalFonts(); resetLocalFontsForTests(); restoreGlobals(originals);
  }
});

test('재감지에서 CSS 대체로 보이는 한양 이름을 HY 로컬 설치의 별칭으로 수집하지 않는다', async () => {
  const g = globalThis as TestGlobals;
  const originals = { browser: g.browser, chrome: g.chrome, document: g.document,
    localStorage: g.localStorage, queryLocalFonts: g.queryLocalFonts };
  const previousFontFace = Object.getOwnPropertyDescriptor(globalThis, 'FontFace');
  const queried: string[] = [];
  resetLocalFontsForTests();
  g.browser = undefined; g.chrome = undefined; g.localStorage = createStorage();
  // 문서의 웹폰트/CSS 대체 때문에 Canvas 폭은 달라도 원본 local()는 존재하지 않는다.
  g.document = createProbeDocument(['한양중고딕']);
  g.queryLocalFonts = async () => [{ family: 'HY중고딕', fullName: 'HY중고딕',
    postscriptName: 'H2gtrM', style: 'Regular' }];
  Object.defineProperty(globalThis, 'FontFace', { configurable: true, value: class {
    status = 'unloaded';
    constructor(_family: string, source: string) { queried.push(source); }
    async load(): Promise<never> { throw new Error('원본 local face 부재'); }
  } });
  try {
    await detectLocalFonts({ force: true, candidateFamilies: ['한양중고딕', 'HY중고딕'], includeRegistered: true });
    assert.equal(getLocalFontRecords({ includeRegistered: true }).some(record => record.family === '한양중고딕'), false,
      'CSS 표시·웹폰트 로드는 한양 원본의 로컬 설치 증거가 아니다');
    assert.equal(resolveLocalFontProgramCandidates('HY중고딕')[0]?.postscriptName, 'H2gtrM');
    assert.ok(queried.some(source => source.includes('local("한양중고딕")')));
  } finally {
    if (previousFontFace) Object.defineProperty(globalThis, 'FontFace', previousFontFace);
    else Reflect.deleteProperty(globalThis, 'FontFace');
    await clearStoredLocalFonts(); resetLocalFontsForTests(); restoreGlobals(originals);
  }
});

test('변경된 face 이름을 문서 글꼴과 대조해 무관한 재감지를 구분한다', () => {
  const font = (family: string, aliases: string[]) => ({
    family, fullName: family, postscriptName: `${family}-Regular`, style: 'Regular',
    displayName: family, aliases, detectionSource: 'local-font-access' as const,
  });
  const strawberry = font('Strawberry', ['Strawberry', '딸기']);
  const other = font('Other', ['Other']);
  assert.deepEqual(changedLocalFontNames([strawberry], [strawberry]), []);
  assert.equal(localFontNamesIntersect(['딸기'], changedLocalFontNames([strawberry], [strawberry, other])), false);
  assert.equal(localFontNamesIntersect(['딸기'], changedLocalFontNames([other], [other, strawberry])), true);
  assert.equal(localFontNamesIntersect(['딸기'], changedLocalFontNames([strawberry], [])), true);
});

test('같은 PostScript 이름의 프로그램 중 CFF와 TrueType 바이트를 구분한다', async () => {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'queryLocalFonts');
  const record = { family: 'Example', fullName: 'Example Regular', postscriptName: 'Example-Regular',
    style: 'Regular', displayName: 'Example', aliases: ['Example'], detectionSource: 'local-font-access' as const };
  const sfnt = (signature: number) => {
    const bytes = new ArrayBuffer(4);
    new DataView(bytes).setUint32(0, signature);
    return bytes;
  };
  let values = [0x00010000, 0x4f54544f];
  Object.defineProperty(globalThis, 'queryLocalFonts', { configurable: true,
    value: async () => values.map(signature => ({ ...record, blob: async () => new Blob([sfnt(signature)]) })) });
  try {
    let selected = await loadPreferredLocalFontBytes(record);
    assert.equal(new DataView(selected!).getUint32(0), 0x00010000);
    values = [0x4f54544f];
    selected = await loadPreferredLocalFontBytes(record);
    assert.equal(new DataView(selected!).getUint32(0), 0x4f54544f);
  } finally {
    if (previous) Object.defineProperty(globalThis, 'queryLocalFonts', previous);
    else Reflect.deleteProperty(globalThis, 'queryLocalFonts');
  }
});

type TestGlobals = typeof globalThis & {
  browser?: unknown;
  chrome?: unknown;
  document?: unknown;
  localStorage?: Storage;
  queryLocalFonts?: unknown;
};

function createStorage(initial: Record<string, string> = {}): Storage {
  const store = new Map(Object.entries(initial));
  return {
    get length() {
      return store.size;
    },
    clear() {
      store.clear();
    },
    getItem(key: string) {
      return store.get(key) ?? null;
    },
    key(index: number) {
      return Array.from(store.keys())[index] ?? null;
    },
    removeItem(key: string) {
      store.delete(key);
    },
    setItem(key: string, value: string) {
      store.set(key, value);
    },
  } as Storage;
}

function sortedKo(values: string[]): string[] {
  return [...values].sort((a, b) => a.localeCompare(b, 'ko'));
}

function restoreGlobals(originals: {
  browser: unknown;
  chrome: unknown;
  document: unknown;
  localStorage: Storage | undefined;
  queryLocalFonts: unknown;
}): void {
  const g = globalThis as TestGlobals;
  if (originals.browser === undefined) {
    delete g.browser;
  } else {
    g.browser = originals.browser;
  }
  if (originals.chrome === undefined) {
    delete g.chrome;
  } else {
    g.chrome = originals.chrome;
  }
  if (originals.document === undefined) {
    delete g.document;
  } else {
    g.document = originals.document;
  }
  if (originals.localStorage === undefined) {
    delete g.localStorage;
  } else {
    g.localStorage = originals.localStorage;
  }
  if (originals.queryLocalFonts === undefined) {
    delete g.queryLocalFonts;
  } else {
    g.queryLocalFonts = originals.queryLocalFonts;
  }
}

function firstQuotedFontFamily(value: string): string | undefined {
  const start = value.indexOf('"');
  if (start < 0) return undefined;

  let result = '';
  for (let index = start + 1; index < value.length; index += 1) {
    const char = value[index];
    if (char === '"') return result;
    if (char === '\\' && index + 1 < value.length) {
      result += value[index + 1];
      index += 1;
      continue;
    }
    result += char;
  }
  return undefined;
}

function createProbeDocument(installedFamilies: readonly string[]): unknown {
  const installed = new Set(installedFamilies);
  const context = {
    font: '',
    measureText(text: string) {
      const fallback = this.font.split(',').pop()?.trim() ?? 'sans-serif';
      const target = firstQuotedFontFamily(this.font);
      const fallbackWidth = fallback.includes('monospace') ? 12 : fallback.includes('serif') ? 10 : 11;
      const width = target && installed.has(target) ? fallbackWidth + 3 : fallbackWidth;
      return { width: text.length * width };
    },
  };
  return {
    createElement(tagName: string) {
      if (tagName !== 'canvas') return {};
      return {
        getContext(contextId: string) {
          return contextId === '2d' ? context : null;
        },
      };
    },
  };
}

function createPatchedProbeDocument(installedFamilies: readonly string[]): {
  document: unknown;
  patchedSetCount: () => number;
  rawSetCount: () => number;
} {
  const installed = new Set(installedFamilies);
  let patchedSetCalls = 0;
  let rawSetCalls = 0;
  const context = {
    rawFont: '',
    measureText(text: string) {
      const fallback = this.rawFont.split(',').pop()?.trim() ?? 'sans-serif';
      const target = firstQuotedFontFamily(this.rawFont);
      const fallbackWidth = fallback.includes('monospace') ? 12 : fallback.includes('serif') ? 10 : 11;
      const width = target && installed.has(target) ? fallbackWidth + 3 : fallbackWidth;
      return { width: text.length * width };
    },
  };
  const rawDescriptor: PropertyDescriptor = {
    configurable: true,
    get(this: typeof context) {
      return this.rawFont;
    },
    set(this: typeof context, value: string) {
      rawSetCalls++;
      this.rawFont = value;
    },
  };
  rememberRawCanvasFontDescriptor(rawDescriptor);
  Object.defineProperty(context, 'font', {
    configurable: true,
    get: rawDescriptor.get,
    set(this: typeof context, value: string) {
      patchedSetCalls++;
      rawDescriptor.set!.call(this, value.replace(/"KoPub바탕체 Light"/u, 'monospace'));
    },
  });
  return {
    document: {
      createElement(tagName: string) {
        if (tagName !== 'canvas') return {};
        return {
          getContext(contextId: string) {
            return contextId === '2d' ? context : null;
          },
        };
      },
    },
    patchedSetCount: () => patchedSetCalls,
    rawSetCount: () => rawSetCalls,
  };
}

function utf16Be(value: string): Uint8Array {
  const bytes = new Uint8Array(value.length * 2);
  for (let index = 0; index < value.length; index += 1) {
    const codeUnit = value.charCodeAt(index);
    bytes[index * 2] = codeUnit >> 8;
    bytes[index * 2 + 1] = codeUnit & 0xff;
  }
  return bytes;
}

function createSfntWithNameRecords(entries: ReadonlyArray<{
  nameId: number;
  value: string;
  platformId?: number;
  bytes?: Uint8Array;
}>): Uint8Array {
  const encoded = entries.map(entry => ({ ...entry, bytes: entry.bytes ?? utf16Be(entry.value) }));
  const nameTableOffset = 12 + 16;
  const stringsOffset = 6 + encoded.length * 12;
  const nameTableLength = stringsOffset + encoded.reduce((sum, entry) => sum + entry.bytes.length, 0);
  const bytes = new Uint8Array(nameTableOffset + nameTableLength);
  const view = new DataView(bytes.buffer);

  view.setUint32(0, 0x00010000, false);
  view.setUint16(4, 1, false);
  bytes.set([0x6e, 0x61, 0x6d, 0x65], 12);
  view.setUint32(20, nameTableOffset, false);
  view.setUint32(24, nameTableLength, false);

  view.setUint16(nameTableOffset, 0, false);
  view.setUint16(nameTableOffset + 2, encoded.length, false);
  view.setUint16(nameTableOffset + 4, stringsOffset, false);
  let stringCursor = 0;
  encoded.forEach((entry, index) => {
    const recordOffset = nameTableOffset + 6 + index * 12;
    view.setUint16(recordOffset, entry.platformId ?? 3, false);
    view.setUint16(recordOffset + 2, 1, false);
    view.setUint16(recordOffset + 4, 0x0412, false);
    view.setUint16(recordOffset + 6, entry.nameId, false);
    view.setUint16(recordOffset + 8, entry.bytes.length, false);
    view.setUint16(recordOffset + 10, stringCursor, false);
    bytes.set(entry.bytes, nameTableOffset + stringsOffset + stringCursor);
    stringCursor += entry.bytes.length;
  });
  return bytes;
}

test('같은 family의 여러 face 수는 감지 직후와 저장본 재로드에서 유지된다', async () => {
  const g = globalThis as TestGlobals;
  const originals = { browser: g.browser, chrome: g.chrome, document: g.document,
    localStorage: g.localStorage, queryLocalFonts: g.queryLocalFonts };
  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = createStorage();
  g.queryLocalFonts = async () => [
    { family: 'Example', fullName: 'Example Regular', postscriptName: 'Example-Regular', style: 'Regular' },
    { family: 'Example', fullName: 'Example Bold', postscriptName: 'Example-Bold', style: 'Bold' },
  ];
  try {
    await detectLocalFonts({ force: true });
    assert.equal(getLocalFontState().count, 2);
    assert.equal(getLocalFontRecords({ includeRegistered: true }).length, 2);
    resetLocalFontsForTests();
    await loadStoredLocalFonts();
    assert.equal(getLocalFontState().count, 2);
    assert.equal(getLocalFontRecords({ includeRegistered: true }).length, 2);
    assert.equal(getDetectedLocalFonts().length, 1, 'family 수와 face 수는 서로 다르다');
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('감지와 저장본 로드 때 한 family의 face 수만큼 같은 별칭을 다시 계산하지 않는다', async () => {
  const g = globalThis as TestGlobals;
  const originals = { browser: g.browser, chrome: g.chrome, document: g.document,
    localStorage: g.localStorage, queryLocalFonts: g.queryLocalFonts };
  const family = '테스트 Family';
  const faces = Array.from({ length: 32 }, (_, i) => ({
    family, fullName: family + ' Style ' + i, postscriptName: 'Test-' + i, style: 'Style ' + i,
  }));
  const lower = String.prototype.toLocaleLowerCase;
  let calls = 0;
  resetLocalFontsForTests();
  g.browser = undefined; g.chrome = undefined; g.localStorage = createStorage();
  g.queryLocalFonts = async () => faces;
  try {
    String.prototype.toLocaleLowerCase = function(this: string, locales?: string | string[]) {
      if (this === family) calls++;
      return lower.call(this, locales);
    };
    await detectLocalFonts({ force: true });
    // 열거·스냅샷·메모리 복원·조회 색인에서 한 번씩이면 충분하다.
    assert.ok(calls <= 4, `감지 시 같은 family를 ${calls}회 변환`);
    const detected = getLocalFontRecords({ includeRegistered: true });
    assert.equal(detected.length, faces.length);
    calls = 0;
    resetLocalFontsForTests();
    const snapshot = await loadStoredLocalFonts();
    assert.ok(calls <= 4, `저장본 로드 시 같은 family를 ${calls}회 변환`);
    assert.deepEqual(snapshot?.fontRecords, detected);
    assert.deepEqual(getLocalFontRecords({ includeRegistered: true }), detected);
    assert.equal(resolveLocalFont('test-31')?.fullName, faces[31].fullName);
    assert.equal(resolveLocalFont(family), null, '여러 face에 대응하는 family를 하나로 합치지 않는다');
  } finally {
    String.prototype.toLocaleLowerCase = lower;
    await clearStoredLocalFonts(); resetLocalFontsForTests(); restoreGlobals(originals);
  }
});

test('저장된 localStorage snapshot 로드는 queryLocalFonts를 호출하지 않는다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  const snapshot: LocalFontSnapshot = {
    version: 1,
    detectedAt: '2026-06-21T00:00:00.000Z',
    families: ['로컬B', '함초롬바탕', '로컬A', '로컬A'],
    source: 'local-font-access',
  };
  let queryCount = 0;

  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = createStorage({ [STORAGE_KEY]: JSON.stringify(snapshot) });
  g.queryLocalFonts = async () => {
    queryCount++;
    return [];
  };

  try {
    const loaded = await loadStoredLocalFonts();
    assert.deepEqual(loaded?.families, sortedKo(['로컬A', '로컬B', '함초롬바탕']));
    assert.equal(queryCount, 0);
    assert.deepEqual(getLocalFonts(), sortedKo(['로컬A', '로컬B']));
    assert.deepEqual(getDetectedLocalFonts(), sortedKo(['로컬A', '로컬B', '함초롬바탕']));
    assert.equal(analyzeDocumentFonts(['새 문서 글꼴']).shouldPromptLocalAccess, true);
    assert.deepEqual(getLocalFontState(), {
      supported: true,
      method: 'local-font-access',
      loaded: true,
      stored: true,
      source: 'local-font-access',
      complete: false,
      storage: 'local-storage',
      count: 3,
      checkedFamilies: [],
      probedFamilies: [],
      unresolvedFamilies: [],
      detectedAt: '2026-06-21T00:00:00.000Z',
      lastError: null,
    });
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('저장된 v2 snapshot의 반복 별칭 해석은 전체 face를 다시 정규화하지 않는다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  const records = Array.from({ length: 256 }, (_, index) => ({
    family: `Family ${index}`,
    fullName: `Family ${index} Regular`,
    postscriptName: `Family${index}-Regular`,
    style: 'Regular',
    displayName: `글꼴 ${index}`,
    aliases: [`Family ${index}`, `Family ${index} Regular`, `별칭 ${index}`],
  }));
  const snapshot: LocalFontSnapshot = {
    version: 2,
    detectedAt: '2026-07-12T00:00:00.000Z',
    families: records.map(record => record.family),
    fontRecords: records,
    source: 'local-font-access',
  };
  const originalNormalize = String.prototype.normalize;
  let normalizeCalls = 0;

  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = createStorage({ [STORAGE_KEY]: JSON.stringify(snapshot) });
  g.queryLocalFonts = undefined;

  try {
    await loadStoredLocalFonts();
    String.prototype.normalize = function(this: string, form?: string): string {
      normalizeCalls++;
      return originalNormalize.call(this, form);
    };

    for (let index = 0; index < 40; index++) {
      assert.equal(resolveLocalFont('별칭 255')?.postscriptName, 'Family255-Regular');
      assert.equal(resolveLocalFont('Family 128 Regular')?.family, 'Family 128');
    }
    assert.equal(normalizeCalls, 80);
  } finally {
    String.prototype.normalize = originalNormalize;
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('Chrome 확장 컨텍스트에서는 chrome.storage.local snapshot을 우선 사용한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  const snapshot: LocalFontSnapshot = {
    version: 1,
    detectedAt: '2026-06-21T01:00:00.000Z',
    families: ['확장로컬'],
    source: 'local-font-access',
  };
  let localStorageRead = 0;

  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = {
    storage: {
      local: {
        get: (_key: string, callback: (items: Record<string, unknown>) => void) => {
          callback({ [STORAGE_KEY]: snapshot });
        },
        set: (_items: Record<string, unknown>, callback: () => void) => {
          callback();
        },
        remove: (_key: string, callback: () => void) => {
          callback();
        },
      },
    },
  };
  g.localStorage = {
    get length() {
      return 0;
    },
    clear() {},
    getItem() {
      localStorageRead++;
      throw new Error('localStorage should not be read');
    },
    key() {
      return null;
    },
    removeItem() {},
    setItem() {},
  } as Storage;
  g.queryLocalFonts = async () => {
    throw new Error('queryLocalFonts should not be called');
  };

  try {
    const loaded = await loadStoredLocalFonts();
    assert.deepEqual(loaded?.families, ['확장로컬']);
    assert.equal(localStorageRead, 0);
    assert.equal(getLocalFontState().storage, 'chrome-storage-local');
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('Firefox 확장 컨텍스트에서는 browser.storage.local snapshot을 사용한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  const snapshot: LocalFontSnapshot = {
    version: 1,
    detectedAt: '2026-06-21T01:30:00.000Z',
    families: ['파이어폭스로컬'],
    source: 'font-presence-probe',
    checkedFamilies: ['파이어폭스로컬', '없는글꼴'],
  };

  resetLocalFontsForTests();
  g.chrome = undefined;
  g.browser = {
    storage: {
      local: {
        get: async () => ({ [STORAGE_KEY]: snapshot }),
        set: async () => {},
        remove: async () => {},
      },
    },
  };
  g.localStorage = createStorage();
  g.queryLocalFonts = undefined;
  g.document = createProbeDocument([]);

  try {
    const loaded = await loadStoredLocalFonts();
    const state = getLocalFontState();
    assert.deepEqual(loaded?.families, ['파이어폭스로컬']);
    assert.deepEqual(loaded?.checkedFamilies, sortedKo(['파이어폭스로컬', '없는글꼴']));
    assert.equal(state.storage, 'browser-storage-local');
    assert.equal(state.source, 'font-presence-probe');
    assert.equal(state.complete, false);
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('detectLocalFonts는 전체 snapshot을 저장하고 기본 반환은 웹 등록 글꼴을 제외한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  let storedSnapshot: LocalFontSnapshot | null = null;
  let queryCount = 0;

  resetLocalFontsForTests();
  g.browser = undefined;
  g.localStorage = undefined;
  g.chrome = {
    storage: {
      local: {
        get: (_key: string, callback: (items: Record<string, unknown>) => void) => {
          callback({});
        },
        set: (items: Record<string, unknown>, callback: () => void) => {
          storedSnapshot = items[STORAGE_KEY] as LocalFontSnapshot;
          callback();
        },
        remove: (_key: string, callback: () => void) => {
          storedSnapshot = null;
          callback();
        },
      },
    },
  };
  g.queryLocalFonts = async () => {
    queryCount++;
    return [
      { family: '내 로컬', fullName: '내 로컬', postscriptName: 'LocalPS', style: 'Regular' },
      { family: '함초롬바탕', fullName: '함초롬바탕', postscriptName: 'HCRBatang', style: 'Regular' },
      { family: '내 로컬', fullName: '내 로컬', postscriptName: 'LocalPS', style: 'Regular' },
    ];
  };

  try {
    const filtered = await detectLocalFonts({ force: true });
    assert.equal(queryCount, 1);
    assert.deepEqual(filtered, ['내 로컬']);
    assert.deepEqual(getDetectedLocalFonts(), sortedKo(['내 로컬', '함초롬바탕']));
    assert.deepEqual(storedSnapshot?.families, sortedKo(['내 로컬', '함초롬바탕']));
    assert.equal(storedSnapshot?.source, 'local-font-access');
    assert.equal(storedSnapshot?.checkedFamilies, undefined);
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('SFNT 지역화 이름을 보존해 HWP 한글 full name을 영문 family로 해석한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  const storage = createStorage();

  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = storage;
  g.queryLocalFonts = async (options?: { postscriptNames?: string[] }) => {
    if (options?.postscriptNames && !options.postscriptNames.includes('SeoulHangangM')) return [];
    return [{
    family: '08SeoulHangang',
    fullName: '08SeoulHangang M',
    postscriptName: 'SeoulHangangM',
    style: 'M',
    blob: async () => new Blob([createSfntWithNameRecords([
      { nameId: 1, value: '08서울한강체' },
      { nameId: 2, value: 'M' },
      { nameId: 4, value: '08서울한강체 M' },
      { nameId: 6, value: 'SeoulHangangM' },
      { nameId: 6, value: '서울한강체-지역화PS' },
    ])]),
  }];
  };

  try {
    const fonts = await detectLocalFonts({ force: true, includeRegistered: true });
    const record = resolveLocalFont('08서울한강체 M');
    const englishRecord = resolveLocalFont('08SeoulHangang M');
    const report = analyzeDocumentFonts(['08서울한강체 M']);
    const cssChain = fontFamilyChainForDisplay('08서울한강체 M');
    const stored = JSON.parse(storage.getItem(STORAGE_KEY) ?? '{}') as LocalFontSnapshot;

    assert.deepEqual(fonts, ['08서울한강체 M']);
    assert.equal(record?.family, '08SeoulHangang');
    assert.equal(englishRecord?.postscriptName, 'SeoulHangangM');
    assert.equal(record?.postscriptName, 'SeoulHangangM');
    assert.ok(record?.aliases.includes('08서울한강체 M'));
    assert.ok(record?.aliases.includes('서울한강체-지역화PS'));
    assert.ok(await loadLocalFontBytes('08서울한강체 M'), '표시용 지역화 별칭 대신 API face 식별자로 원 프로그램을 읽는다');
    assert.deepEqual(getLocalFontRecords().map(item => item.displayName), ['08서울한강체 M']);
    assert.deepEqual(report.fonts.map(item => [item.fontName, item.status, item.source]), [
      ['08서울한강체 M', 'available', 'local'],
    ]);
    assert.equal(firstQuotedFontFamily(cssChain), record?.fullName);
    assert.equal(stored.version, 3);
    assert.equal('blob' in (stored.fontRecords?.[0] ?? {}), false);
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('여러 style이 있는 local family는 요청 face의 full name을 Canvas chain 첫 항목으로 둔다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  const storage = createStorage();

  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = storage;
  g.queryLocalFonts = async () => [{
    family: 'KoPub Batang',
    fullName: 'KoPub Batang Light',
    postscriptName: 'KoPubBatang-Light',
    style: 'Light',
    blob: async () => new Blob([createSfntWithNameRecords([
      { nameId: 1, value: 'KoPub바탕체' },
      { nameId: 2, value: 'Light' },
      { nameId: 4, value: 'KoPub바탕체 Light' },
      { nameId: 6, value: 'KoPubBatang-Light' },
    ])]),
  }];

  try {
    await detectLocalFonts({ force: true, includeRegistered: true });
    const record = resolveLocalFont('KoPub바탕체 Light');
    const chain = fontFamilyChainForDisplay('KoPub바탕체 Light');

    assert.equal(record?.style, 'Light');
    assert.equal(firstQuotedFontFamily(chain), record?.fullName);
    assert.notEqual(firstQuotedFontFamily(chain), record?.family);
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('CanvasKit용 휴먼명조 조회는 대체 family가 아니라 정확한 local face bytes를 반환한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  const storage = createStorage();
  const fontBytes = createSfntWithNameRecords([
    { nameId: 1, value: '휴먼명조' },
    { nameId: 2, value: 'Regular' },
    { nameId: 4, value: '휴먼명조' },
    { nameId: 6, value: '휴먼명조' },
  ]);
  const queryCalls: Array<string[] | undefined> = [];

  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = storage;
  g.queryLocalFonts = async (options?: { postscriptNames?: string[] }) => {
    queryCalls.push(options?.postscriptNames);
    return [{
      family: '휴먼명조',
      fullName: '휴먼명조',
      postscriptName: '휴먼명조',
      style: 'Regular',
      blob: async () => new Blob([fontBytes]),
    }];
  };

  try {
    await detectLocalFonts({ force: true, includeRegistered: true });
    const record = resolveLocalFont('휴먼명조');
    assert.equal(record?.family, '휴먼명조');
    assert.equal(record?.fullName, '휴먼명조');
    assert.equal(record?.postscriptName, '휴먼명조');

    const bytesByFace = await loadLocalFontBytesFor(['휴먼명조']);
    assert.deepEqual(
      new Uint8Array(bytesByFace.get(localFontFaceKey(record!)) ?? new ArrayBuffer(0)),
      fontBytes,
    );
    assert.deepEqual(queryCalls, [undefined, ['휴먼명조']]);
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('legacy Macintosh name record는 표시 이름에 섞지 않는다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  const storage = createStorage();
  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = storage;
  g.queryLocalFonts = async () => [{
    family: 'Browser Font',
    fullName: 'Browser Font Regular',
    postscriptName: 'BrowserFont-Regular',
    style: 'Regular',
    blob: async () => new Blob([createSfntWithNameRecords([
      { nameId: 1, value: '!legacy', platformId: 1, bytes: new TextEncoder().encode('!legacy') },
      { nameId: 4, value: '!legacy display', platformId: 1, bytes: new TextEncoder().encode('!legacy display') },
    ])]),
  }];

  try {
    assert.deepEqual(await detectLocalFonts({ force: true }), ['Browser Font Regular']);
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('저장된 깨진 표시 이름은 브라우저 family 이름으로 복구한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  const snapshot: LocalFontSnapshot = {
    version: 2,
    detectedAt: '2026-07-12T00:00:00.000Z',
    families: ['Browser Font'],
    fontRecords: [{
      family: 'Browser Font',
      fullName: 'Browser Font Regular',
      postscriptName: 'BrowserFont-Regular',
      style: 'Regular',
      displayName: '»Ã깨진 이름',
      aliases: ['Browser Font', 'Browser Font Regular', '»Ã깨진 이름'],
    }],
    source: 'local-font-access',
  };
  const storage = createStorage({ [STORAGE_KEY]: JSON.stringify(snapshot) });
  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = storage;
  g.queryLocalFonts = undefined;

  try {
    await loadStoredLocalFonts();
    assert.deepEqual(getLocalFonts(), ['Browser Font Regular']);
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('CanvasKit용 SFNT 바이트는 여러 PostScript face를 일괄 조회하고 동시 요청만 공유한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  const storage = createStorage();
  const nameTableBytes = createSfntWithNameRecords([
    { nameId: 1, value: '08서울한강체' },
    { nameId: 2, value: 'M' },
    { nameId: 4, value: '08서울한강체 M' },
    { nameId: 6, value: 'SeoulHangangM' },
  ]);
  const secondNameTableBytes = createSfntWithNameRecords([
    { nameId: 1, value: '08서울한강체' },
    { nameId: 2, value: 'L' },
    { nameId: 4, value: '08서울한강체 L' },
    { nameId: 6, value: 'SeoulHangangL' },
  ]);
  const fontBytes = new Uint8Array(nameTableBytes.length + 4);
  fontBytes.set(nameTableBytes);
  fontBytes.set([0xde, 0xad, 0xbe, 0xef], nameTableBytes.length);
  const secondFontBytes = new Uint8Array(secondNameTableBytes.length + 4);
  secondFontBytes.set(secondNameTableBytes);
  secondFontBytes.set([0xca, 0xfe, 0xba, 0xbe], secondNameTableBytes.length);
  const queryCalls: Array<string[] | undefined> = [];

  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = storage;
  g.queryLocalFonts = async (options?: { postscriptNames?: string[] }) => {
    queryCalls.push(options?.postscriptNames);
    return [
      {
        family: '08SeoulHangang',
        fullName: '08SeoulHangang M',
        postscriptName: 'SeoulHangangM',
        style: 'M',
        blob: async () => new Blob([options ? fontBytes : nameTableBytes]),
      },
      {
        family: '08SeoulHangang',
        fullName: '08SeoulHangang L',
        postscriptName: 'SeoulHangangL',
        style: 'L',
        blob: async () => new Blob([options ? secondFontBytes : secondNameTableBytes]),
      },
    ];
  };

  try {
    await detectLocalFonts({ force: true, includeRegistered: true });
    const [all, first] = await Promise.all([
      loadLocalFontBytesFor(['08서울한강체 M', '08서울한강체 L']),
      loadLocalFontBytes('08서울한강체 M'),
    ]);
    const hangangRecord = resolveLocalFont('08서울한강체 M');
    const hangangLightRecord = resolveLocalFont('08서울한강체 L');

    assert.deepEqual(new Uint8Array(all.get(localFontFaceKey(hangangRecord!)) ?? new ArrayBuffer(0)), fontBytes);
    assert.deepEqual(new Uint8Array(all.get(localFontFaceKey(hangangLightRecord!)) ?? new ArrayBuffer(0)), secondFontBytes);
    assert.deepEqual(new Uint8Array(first ?? new ArrayBuffer(0)), fontBytes);
    assert.equal(resolveLocalFont('08SeoulHangang'), null);
    assert.equal(queryCalls.length, 2);
    assert.equal(queryCalls[0], undefined);
    assert.deepEqual(new Set(queryCalls[1]), new Set(['SeoulHangangM', 'SeoulHangangL']));
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('저장소 읽기 실패는 빈 상태로 처리하고 오류 상태만 기록한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };

  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = {
    get length() {
      return 0;
    },
    clear() {},
    getItem() {
      throw new Error('storage blocked');
    },
    key() {
      return null;
    },
    removeItem() {},
    setItem() {},
  } as Storage;
  g.queryLocalFonts = undefined;

  try {
    const loaded = await loadStoredLocalFonts();
    const state = getLocalFontState();
    assert.equal(loaded, null);
    assert.equal(state.loaded, true);
    assert.equal(state.stored, false);
    assert.equal(state.storage, 'local-storage');
    assert.equal(state.method, null);
    assert.equal(state.source, null);
    assert.equal(state.complete, false);
    assert.deepEqual(state.checkedFamilies, []);
    assert.equal(state.lastError, 'storage blocked');
    assert.deepEqual(getLocalFonts(), []);
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('clearStoredLocalFonts는 저장된 snapshot과 런타임 상태를 초기화한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  const snapshot: LocalFontSnapshot = {
    version: 1,
    detectedAt: '2026-06-21T02:00:00.000Z',
    families: ['초기화대상'],
    source: 'local-font-access',
  };
  const storage = createStorage({ [STORAGE_KEY]: JSON.stringify(snapshot) });

  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = storage;
  g.queryLocalFonts = async () => {
    throw new Error('queryLocalFonts should not be called');
  };

  try {
    await loadStoredLocalFonts();
    assert.equal(getLocalFontState().stored, true);
    assert.deepEqual(getDetectedLocalFonts(), ['초기화대상']);

    await clearStoredLocalFonts();
    const state = getLocalFontState();
    assert.equal(storage.getItem(STORAGE_KEY), null);
    assert.equal(state.loaded, true);
    assert.equal(state.stored, false);
    assert.equal(state.count, 0);
    assert.equal(state.detectedAt, null);
    assert.deepEqual(state.checkedFamilies, []);
    assert.deepEqual(getDetectedLocalFonts(), []);
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('Local Font Access API가 없으면 문서 후보 글꼴만 probe snapshot으로 저장한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  let storedSnapshot: LocalFontSnapshot | null = null;

  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = {
    get length() {
      return storedSnapshot ? 1 : 0;
    },
    clear() {
      storedSnapshot = null;
    },
    getItem() {
      return null;
    },
    key() {
      return storedSnapshot ? STORAGE_KEY : null;
    },
    removeItem() {
      storedSnapshot = null;
    },
    setItem(_key: string, value: string) {
      storedSnapshot = JSON.parse(value) as LocalFontSnapshot;
    },
  } as Storage;
  g.queryLocalFonts = undefined;
  g.document = createProbeDocument(['문서로컬']);

  try {
    const fonts = await detectLocalFonts({
      force: true,
      includeRegistered: true,
      candidateFamilies: ['문서로컬', '없는글꼴', '함초롬바탕'],
    });
    const state = getLocalFontState();
    assert.deepEqual(fonts, ['문서로컬']);
    assert.equal(storedSnapshot?.source, 'font-presence-probe');
    assert.deepEqual(storedSnapshot?.families, ['문서로컬']);
    assert.deepEqual(storedSnapshot?.checkedFamilies, sortedKo(['문서로컬', '없는글꼴', '함초롬바탕']));
    assert.equal(state.method, 'font-presence-probe');
    assert.equal(state.source, 'font-presence-probe');
    assert.equal(state.complete, false);
    assert.deepEqual(state.checkedFamilies, sortedKo(['문서로컬', '없는글꼴', '함초롬바탕']));
  } finally {
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

test('Local Font Access가 문서 face를 누락하면 미해소 후보만 probe해 exact face를 보존한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = {
    browser: g.browser,
    chrome: g.chrome,
    document: g.document,
    localStorage: g.localStorage,
    queryLocalFonts: g.queryLocalFonts,
  };
  let storedSnapshot: LocalFontSnapshot | null = null;
  let queryCount = 0;

  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.localStorage = {
    get length() {
      return storedSnapshot ? 1 : 0;
    },
    clear() {
      storedSnapshot = null;
    },
    getItem() {
      return null;
    },
    key() {
      return storedSnapshot ? STORAGE_KEY : null;
    },
    removeItem() {
      storedSnapshot = null;
    },
    setItem(_key: string, value: string) {
      storedSnapshot = JSON.parse(value) as LocalFontSnapshot;
    },
  } as Storage;
  g.queryLocalFonts = async () => {
    queryCount++;
    return [{
      family: '열거된 글꼴',
      fullName: '열거된 글꼴 Regular',
      postscriptName: 'Enumerated-Regular',
      style: 'Regular',
    }];
  };
  const patchedProbe = createPatchedProbeDocument(['KoPub바탕체 Light']);
  g.document = patchedProbe.document;

  try {
    const fonts = await detectLocalFonts({
      force: true,
      includeRegistered: true,
      candidateFamilies: ['열거된 글꼴 Regular', 'KoPub바탕체 Light', '없는글꼴'],
    });
    const state = getLocalFontState();
    const chain = fontFamilyChainForDisplay('KoPub바탕체 Light');

    assert.equal(queryCount, 1);
    assert.equal(patchedProbe.patchedSetCount(), 0);
    assert.ok(patchedProbe.rawSetCount() > 0);
    assert.ok(patchedProbe.rawSetCount() <= 48);
    assert.ok(fonts.includes('KoPub바탕체 Light'));
    assert.equal(resolveLocalFont('KoPub바탕체 Light')?.fullName, 'KoPub바탕체 Light');
    assert.equal(resolveLocalFont('KoPub바탕체 Light')?.detectionSource, 'font-presence-probe');
    assert.equal(resolveLocalFont('열거된 글꼴 Regular')?.detectionSource, 'local-font-access');
    assert.match(chain, /^"KoPub바탕체 Light"/u);
    assert.deepEqual(
      state.checkedFamilies,
      sortedKo(['열거된 글꼴 Regular', 'KoPub바탕체 Light', '없는글꼴']),
    );
    assert.equal(storedSnapshot?.version, 3);
    assert.deepEqual(storedSnapshot?.probedFamilies, ['KoPub바탕체 Light']);
    assert.deepEqual(storedSnapshot?.unresolvedFamilies, ['없는글꼴']);
    assert.deepEqual(state.probedFamilies, ['KoPub바탕체 Light']);
    assert.deepEqual(state.unresolvedFamilies, ['없는글꼴']);
    assert.equal(state.complete, false);

    const rawSetCount = patchedProbe.rawSetCount();
    assert.deepEqual(
      await detectLocalFonts({
        candidateFamilies: ['KoPub바탕체 Light'],
        includeRegistered: true,
      }),
      fonts,
    );
    assert.equal(queryCount, 1);
    assert.equal(patchedProbe.rawSetCount(), rawSetCount);
    assert.equal(await loadLocalFontBytes('KoPub바탕체 Light'), null);
    assert.equal(queryCount, 1);
  } finally {
    resetRawCanvasFontDescriptorForTests();
    await clearStoredLocalFonts();
    resetLocalFontsForTests();
    restoreGlobals(originals);
  }
});

// 관계형: TTC의 선택 face 신원·컨테이너 우선순위. px 고정 검사가 아니다.
// 주석 갱신: 2026-11-07T17:45:00+09:00.
test('TTF가 없으면 TTC의 이름이 일치하는 두 번째 face를 OTF보다 먼저 고른다', async () => {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'queryLocalFonts');
  const raw = readFileSync(new URL('../../tests/fixtures/fonts/RHWPExactFaceSmoke.ttc', import.meta.url));
  const collection = raw.buffer.slice(raw.byteOffset, raw.byteOffset + raw.byteLength);
  const expected = normalizeFontFaceData(collection, 1)!;
  const record = { family: 'RHWP Exact Face One', fullName: 'RHWP Exact Face One Regular',
    postscriptName: 'RHWPExactFaceOne-Regular', style: 'Regular', displayName: 'One',
    aliases: ['RHWP Exact Face One'], detectionSource: 'local-font-access' as const };
  const otf = new ArrayBuffer(4); new DataView(otf).setUint32(0, 0x4f54544f);
  let values = [otf, collection];
  Object.defineProperty(globalThis, 'queryLocalFonts', { configurable: true,
    value: async () => values.map(bytes => ({ ...record, blob: async () => new Blob([bytes]) })) });
  try {
    assert.deepEqual(new Uint8Array((await loadPreferredLocalFontBytes(record))!), new Uint8Array(expected));
    values = [otf, collection, expected];
    assert.deepEqual(new Uint8Array((await loadPreferredLocalFontBytes(record))!), new Uint8Array(expected));
    const missing = { ...record, postscriptName: 'Missing-Face' };
    values = [collection];
    assert.equal(await loadPreferredLocalFontBytes(missing), null, '다른 face나 첫 face를 대입하지 않는다');
  } finally {
    if (previous) Object.defineProperty(globalThis, 'queryLocalFonts', previous);
    else Reflect.deleteProperty(globalThis, 'queryLocalFonts');
  }
});

// 관계형: 초기화 전 조회의 늦은 응답은 새 사용자 선택을 대신하지 않는다.
// 주석 갱신: 2026-11-07 19:55 KST. 설치 글꼴·좌표 고정 없이 비동기 상태를 검사한다.
test('초기화 전에 시작한 감지 응답은 저장된 목록을 되살리지 않는다', async () => {
  const g = globalThis as TestGlobals;
  const originals = { browser: g.browser, chrome: g.chrome,
    document: g.document, localStorage: g.localStorage, queryLocalFonts: g.queryLocalFonts };
  let finish!: (fonts: Array<{ family: string; fullName: string; postscriptName: string; style: string }>) => void;
  const pending = new Promise<Array<{ family: string; fullName: string; postscriptName: string; style: string }>>(resolve => { finish = resolve; });
  const storage = createStorage();
  resetLocalFontsForTests();
  g.browser = undefined; g.chrome = undefined; g.document = undefined;
  g.localStorage = storage;
  g.queryLocalFonts = () => pending;
  try {
    const detecting = detectLocalFonts({ force: true, includeRegistered: true });
    await clearStoredLocalFonts();
    finish([{ family: '초기화 전 글꼴', fullName: 'Old Regular', postscriptName: 'Old-Regular', style: 'Regular' }]);
    assert.deepEqual(await detecting, []);
    assert.equal(getLocalFontState().stored, false);
    assert.equal(storage.getItem(STORAGE_KEY), null);
    assert.deepEqual(getDetectedLocalFonts(), []);
  } finally {
    await clearStoredLocalFonts(); resetLocalFontsForTests(); restoreGlobals(originals);
  }
});

// 관계형: 같은 family의 분할 프로그램은 이름 하나를 공유해도 둘 다 원본이다.
// 주석 갱신: 2026-11-07 20:08 KST. 사설 글꼴 없이 공개 SFNT 이름 표 fixture로 검사한다.
test('분할 원본의 공통 한글 이름에 presence probe를 덧붙여 실제 프로그램을 가리지 않는다', async () => {
  const g = globalThis as TestGlobals;
  const originals = { browser: g.browser, chrome: g.chrome, document: g.document,
    localStorage: g.localStorage, queryLocalFonts: g.queryLocalFonts };
  const source = '분할 원본';
  const storage = createStorage();
  resetLocalFontsForTests();
  g.browser = undefined; g.chrome = undefined; g.localStorage = storage;
  g.document = createProbeDocument([source]);
  g.queryLocalFonts = async () => ['Latin', 'Hangul'].map(part => ({
    family: 'Split Original', fullName: source, postscriptName: `SplitOriginal-${part}`, style: 'Regular',
    blob: async () => new Blob([createSfntWithNameRecords([
      { nameId: 1, value: source }, { nameId: 2, value: 'Regular' },
      { nameId: 4, value: source }, { nameId: 6, value: `SplitOriginal-${part}` },
    ])]),
  }));
  try {
    await detectLocalFonts({ force: true, candidateFamilies: [source] });
    const records = getLocalFontRecords({ includeRegistered: true });
    assert.equal(records.length, 2, '같은 별칭의 복수 원본은 미감지가 아니므로 가짜 단일 probe를 추가하지 않는다');
    assert.ok(records.every(record => record.detectionSource === 'local-font-access'));
    assert.equal(resolveLocalFont(source), null, '단일 face인 것처럼 임의로 확정하지 않는다');
    const expected = ['SplitOriginal-Hangul', 'SplitOriginal-Latin'];
    assert.deepEqual(resolveLocalFontProgramCandidates(source).map(record => record.postscriptName).sort(), expected,
      '같은 family·style의 한글/영문 프로그램을 함께 공급한다');
    assert.equal(analyzeDocumentFonts([source]).fonts[0].status, 'available',
      '같은 family의 복수 프로그램을 미감지·대체 상태로 표시하지 않는다');
    const snapshot = JSON.parse(storage.getItem(STORAGE_KEY)!) as LocalFontSnapshot;
    snapshot.fontRecords!.push({ family: source, fullName: source, postscriptName: '', style: '',
      displayName: source, aliases: [source], detectionSource: 'font-presence-probe' });
    storage.setItem(STORAGE_KEY, JSON.stringify(snapshot));
    await loadStoredLocalFonts();
    assert.equal(getLocalFontRecords({ includeRegistered: true }).length, 2,
      '실제 프로그램이 확인된 예전 snapshot의 중복 probe도 감지 목록에서 정리한다');
    assert.equal(resolveLocalFont(source), null, '예전 snapshot의 probe도 실제 복수 face의 우선권을 빼앗지 않는다');
    assert.deepEqual(resolveLocalFontProgramCandidates(source).map(record => record.postscriptName).sort(), expected,
      '이미 저장된 잘못된 probe가 있어도 원본 프로그램을 선택한다');
  } finally {
    await clearStoredLocalFonts(); resetLocalFontsForTests(); restoreGlobals(originals);
  }
});

test('다른 family의 동명 별칭이 있어도 정확한 family의 복수 프로그램을 공급한다', async () => {
  const g = globalThis as TestGlobals;
  const originals = { browser: g.browser, chrome: g.chrome, document: g.document,
    localStorage: g.localStorage, queryLocalFonts: g.queryLocalFonts };
  const source = '문서 명조';
  const sharedAlias = '공통 명조';
  const font = (family: string, postscriptName: string) => ({
    family, fullName: source, postscriptName, style: 'Regular',
    blob: async () => new Blob([createSfntWithNameRecords([
      { nameId: 1, value: family }, { nameId: 1, value: sharedAlias },
      { nameId: 2, value: 'Regular' }, { nameId: 4, value: source },
      { nameId: 6, value: postscriptName },
    ])]),
  });
  resetLocalFontsForTests();
  g.browser = undefined;
  g.chrome = undefined;
  g.document = undefined;
  g.localStorage = createStorage();
  g.queryLocalFonts = async () => [
    font('Other Myeongjo', 'OtherMyeongjo-Regular'),
    font(source, 'DocumentMyeongjo-TrueType'),
    font(source, 'DocumentMyeongjo-OpenType'),
  ];
  try {
    await detectLocalFonts({ force: true, candidateFamilies: [source, sharedAlias] });
    assert.equal(getLocalFontRecords({ includeRegistered: true }).length, 3);
    assert.deepEqual(resolveLocalFontProgramCandidates(source).map(record => record.postscriptName).sort(),
      ['DocumentMyeongjo-OpenType', 'DocumentMyeongjo-TrueType']);
    assert.deepEqual(resolveLocalFontProgramCandidates(sharedAlias), [],
      '정확한 family가 없는 공통 별칭은 양쪽 프로그램을 섞지 않는다');
    assert.equal(resolveLocalFontProgramCandidates('OtherMyeongjo-Regular')[0]?.family, 'Other Myeongjo',
      'PostScript 이름으로 명시한 원본은 그대로 찾는다');
  } finally {
    await clearStoredLocalFonts(); resetLocalFontsForTests(); restoreGlobals(originals);
  }
});

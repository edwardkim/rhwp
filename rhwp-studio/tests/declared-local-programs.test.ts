// 관계형: 승인한 프로그램 바이트·원본 TTF 소유·표시 별칭의 관계를 검사한다.
// 주석 갱신: 2026-11-07 20:13 KST. 관계형이며 설치된 사설 글꼴에 의존하지 않는다.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { prepareDeclaredLocalPrograms, declaredOpenTypeProgram, prepareDeclaredOtfPrograms, invalidateDeclaredOtfPrograms, clearDeclaredLocalPrograms } from '../src/core/declared-font-environment.ts';
import { getDetectedOSFonts, registerLoadedLocalFontFace, clearLoadedLocalFontFaces } from '../src/core/font-loader.ts';
import { fontFamilyCandidatesForDisplay } from '../src/core/font-substitution.ts';
import { clearStoredLocalFonts, detectLocalFonts, loadStoredLocalFonts, resetLocalFontsForTests } from '../src/core/local-fonts.ts';

test('선언 프로그램은 승인된 face를 선택하고 검증되지 않은 local() 이름을 공급하지 않는다', async () => {
  const keys = ['FontFace', 'document', 'queryLocalFonts', 'localStorage'] as const;
  const previous = new Map(keys.map(key => [key, Object.getOwnPropertyDescriptor(globalThis, key)]));
  const created: Array<{ family: string; source: ArrayBuffer }> = [];
  const supplied: string[] = [];
  class LoadedFace {
    status = 'loaded';
    family: string;
    source: ArrayBuffer;
    constructor(family: string, source: ArrayBuffer) { this.family = family; this.source = source; created.push({ family, source }); }
    async load() { return this; }
  }
  const values = {
    FontFace: LoadedFace,
    document: { fonts: { add(face: LoadedFace) { supplied.push(face.family); } } },
    queryLocalFonts: async () => [{
      family: 'Verified Paint Face', fullName: 'Verified Paint Face Regular',
      postscriptName: 'VerifiedPaintFace-Regular', style: 'Regular', blob: async () => new Blob([new Uint8Array(4)]),
    }],
    localStorage: { getItem() { return null; }, setItem() {}, removeItem() {} },
  };
  for (const key of keys) Object.defineProperty(globalThis, key, { configurable: true, value: values[key] });
  resetLocalFontsForTests();
  const detected = getDetectedOSFonts() as Set<string>;
  const previouslyDetected = detected.has('휴먼명조');
  const plan = {
    environmentId: null,
    requests: [{ source: 'Unverified Original', primary: ['Unverified Original', 'Verified Paint Face'], substitute: [] }],
  };
  try {
    await detectLocalFonts({ force: true, includeRegistered: true });
    detected.add('휴먼명조');
    assert.notEqual(fontFamilyCandidatesForDisplay('휴먼명조')[0], '휴먼명조', '폭만 다른 플랫폼 placeholder를 원 face로 선택하지 않는다');
    const programs = await prepareDeclaredLocalPrograms(plan, () => true);
    assert.deepEqual(programs.map(program => [program.query, program.family]), [['Verified Paint Face', 'Verified Paint Face']]);
    assert.equal(programs[0].trueType, false, 'load 성공만으로 형식 미확인 바이트를 TrueType으로 선언하지 않는다');
    assert.ok(created.every(face => face.source instanceof ArrayBuffer));
    assert.ok(created.every(face => face.source === created[0].source), '별칭과 공급자는 같은 승인 프로그램 바이트를 사용한다');
    assert.ok(supplied.includes('Verified Paint Face'));
    assert.ok(supplied.includes('Unverified Original'), '원본 별칭은 확인된 대체 프로그램에 연결한다');
    const exactAlias = await prepareDeclaredLocalPrograms({
      environmentId: null,
      requests: [{ source: 'Verified Paint Face Regular', primary: ['Verified Paint Face Regular'], substitute: [] }],
    }, () => true);
    assert.deepEqual(exactAlias.map(program => [program.query, program.family]), [['Verified Paint Face Regular', 'Verified Paint Face Regular']], '같은 family의 다른 face를 덮어쓰지 않고 요청한 face 별칭을 유지한다');
    const previousSupply = supplied.length;
    assert.deepEqual(await prepareDeclaredLocalPrograms(plan, () => false), []);
    assert.equal(supplied.length, previousSupply, '오래된 문서의 공급은 적용하지 않는다');
    resetLocalFontsForTests();
    assert.deepEqual(await prepareDeclaredLocalPrograms(plan, () => true), [], '이전 프로그램 캐시가 현재 face 확인을 대신하지 않는다');
    assert.equal(supplied.length, previousSupply);
  } finally {
    if (!previouslyDetected) detected.delete('휴먼명조');
    resetLocalFontsForTests();
    for (const key of keys) {
      const descriptor = previous.get(key);
      if (descriptor) Object.defineProperty(globalThis, key, descriptor);
      else Reflect.deleteProperty(globalThis, key);
    }
  }
});

test('승인된 SFNT의 같은 glyph 프로그램을 정규화한 뒤 선언 환경과 paint에 공급한다', async () => {
  const fixture = readFileSync(new URL('../../tests/fixtures/fonts/RHWPBitmapSvgGlyphSmoke.ttf', import.meta.url));
  const original = fixture.buffer.slice(fixture.byteOffset, fixture.byteOffset + fixture.byteLength);
  const source = new DataView(original);
  const count = source.getUint16(4, false);
  const directoryEnd = 12 + count * 16;
  // SFNT 표는 4바이트 경계에 있어야 한다. 저장된 glyph/hmtx는 그대로 두고
  // 디렉터리 정렬만 잘못된 실제 로드 경계를 재현한다.
  const unaligned = new Uint8Array(original.byteLength + 1);
  unaligned.set(new Uint8Array(original, 0, directoryEnd));
  unaligned.set(new Uint8Array(original, directoryEnd), directoryEnd + 1);
  const raw = new DataView(unaligned.buffer);
  for (let i = 0; i < count; i++) {
    const record = 12 + i * 16;
    raw.setUint32(record + 8, source.getUint32(record + 8, false) + 1, false);
  }
  const keys = ['FontFace', 'document', 'queryLocalFonts', 'localStorage'] as const;
  const previous = new Map(keys.map(key => [key, Object.getOwnPropertyDescriptor(globalThis, key)]));
  const supplied: Array<{ family: string; source: ArrayBuffer }> = [];
  class ValidatedFace {
    status = 'loaded';
    family: string;
    source: ArrayBuffer;
    constructor(family: string, source: ArrayBuffer) { this.family = family; this.source = source; }
    async load() {
      const view = new DataView(this.source);
      for (let i = 0; i < view.getUint16(4, false); i++) {
        if (view.getUint32(12 + i * 16 + 8, false) % 4 !== 0) {
          throw new SyntaxError('unaligned SFNT table');
        }
      }
      return this;
    }
  }
  const values = {
    FontFace: ValidatedFace,
    document: { fonts: { add(face: ValidatedFace) { supplied.push(face); }, delete() {} } },
    queryLocalFonts: async () => [{
      family: 'RHWP Bitmap SVG Glyph Smoke', fullName: 'RHWP Bitmap SVG Glyph Smoke Regular',
      postscriptName: 'RHWPBitmapSvgGlyphSmoke-Regular', style: 'Regular',
      blob: async () => new Blob([unaligned]),
    }],
    localStorage: { getItem() { return null; }, setItem() {}, removeItem() {} },
  };
  for (const key of keys) Object.defineProperty(globalThis, key, { configurable: true, value: values[key] });
  resetLocalFontsForTests();
  try {
    await detectLocalFonts({ force: true, includeRegistered: true });
    const programs = await prepareDeclaredLocalPrograms({
      environmentId: null,
      requests: [{ source: 'Missing source', primary: ['Missing source'], substitute: ['RHWPBitmapSvgGlyphSmoke-Regular'] }],
    }, () => true);
    assert.equal(programs.length, 1, '로드 가능한 원본 프로그램을 디렉터리 오류만으로 버리지 않는다');
    assert.equal(programs[0].trueType, true, '실제 로드한 SFNT 형식을 공통 선택에 전달한다');
    const provider = supplied.find(face => face.family === 'RHWPBitmapSvgGlyphSmoke-Regular');
    assert.ok(provider);
    assert.deepEqual(
      declaredOpenTypeProgram('RHWPBitmapSvgGlyphSmoke-Regular, DisplayOnly', true),
      new Uint8Array(provider.source),
      '선택한 원본의 cmap도 전체 선언 체인이 아닌 주 family로 공급한다',
    );
    assert.equal(declaredOpenTypeProgram('Missing Original, RHWPBitmapSvgGlyphSmoke-Regular', true), null,
      '뒤의 표시 프로그램을 원본 TrueType으로 승격하지 않는다');
    let requests = [{ family: 'RHWPBitmapSvgGlyphSmoke-Regular', source_ttf: true, bold: false, italic: false }];
    const suppliedPrograms: Array<Array<Uint8Array | Uint8Array[] | null>> = [];
    const owner = {
      getNativeOtfFontRequests: () => JSON.stringify(requests),
      prepareNativeOtfFonts: (supply: (request: string) => Uint8Array | Uint8Array[] | null) => {
        suppliedPrograms.push(requests.map(request => supply(JSON.stringify(request))));
        return true;
      },
    };
    prepareDeclaredOtfPrograms(owner, 1);
    prepareDeclaredOtfPrograms(owner, 1);
    assert.equal(suppliedPrograms.length, 1, '동일 글꼴 요청의 반복 편집은 WASM 공급을 되풀이하지 않는다');
    assert.deepEqual(suppliedPrograms[0][0], new Uint8Array(provider.source));
    requests = [...requests, { ...requests[0], bold: true }];
    prepareDeclaredOtfPrograms(owner, 1);
    assert.equal(suppliedPrograms.length, 2, '새 굵은체 요청은 다시 공급한다');
    assert.equal(suppliedPrograms[1].length, 2);
    prepareDeclaredOtfPrograms(owner, 2);
    assert.equal(suppliedPrograms.length, 3, '글꼴 세대 변경도 다시 공급한다');
    invalidateDeclaredOtfPrograms(owner);
    prepareDeclaredOtfPrograms(owner, 2);
    assert.equal(suppliedPrograms.length, 4, '호스트 공급 전환이나 초기화 뒤에는 공급을 복원한다');
    assert.ok(supplied.every(face => face.source === provider.source), '선택과 표시 별칭은 같은 바이트를 소비한다');
    const normalized = new DataView(provider.source);
    for (const tag of [0x676c7966, 0x686d7478]) { // glyf, hmtx
      const sourceRecord = Array.from({ length: count }, (_, i) => 12 + i * 16).find(offset => source.getUint32(offset, false) === tag);
      const targetRecord = Array.from({ length: normalized.getUint16(4, false) }, (_, i) => 12 + i * 16).find(offset => normalized.getUint32(offset, false) === tag);
      assert.notEqual(sourceRecord, undefined);
      assert.notEqual(targetRecord, undefined);
      const sourceOffset = source.getUint32(sourceRecord! + 8, false);
      const targetOffset = normalized.getUint32(targetRecord! + 8, false);
      const length = source.getUint32(sourceRecord! + 12, false);
      assert.deepEqual(new Uint8Array(provider.source, targetOffset, length), new Uint8Array(original, sourceOffset, length), '원본 윤곽·전진폭은 정규화로 바뀌지 않는다');
    }
    clearDeclaredLocalPrograms();
    prepareDeclaredOtfPrograms(owner, 2);
    assert.equal(suppliedPrograms.length, 5, '요청과 세대가 같아도 실제 프로그램 공급이 사라지면 갱신한다');
    assert.deepEqual(suppliedPrograms[4], [null, null]);
  } finally {
    resetLocalFontsForTests();
    for (const key of keys) {
      const descriptor = previous.get(key);
      if (descriptor) Object.defineProperty(globalThis, key, descriptor);
      else Reflect.deleteProperty(globalThis, key);
    }
  }
});

// 관계형: 실제 로드한 프로그램과 OS 이름 probe를 최종 표시 후보에서 구별한다.
// 주석 갱신: 2026-11-07T18:10:00+09:00. 같은 family의 분할 cmap도 원본 이름을 유지한다.
test('실제 로드한 원본 family는 단일 OS face로 확정되지 않아도 호환 대체보다 앞선다', () => {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'document');
  const fonts = new Set<FontFace>();
  Object.defineProperty(globalThis, 'document', { configurable: true, value: { fonts } });
  const family = '옥수수';
  const alreadyDetected = (getDetectedOSFonts() as Set<string>).has(family);
  const face = { family, status: 'loaded' } as FontFace;
  try {
    assert.notEqual(fontFamilyCandidatesForDisplay(family)[0], family, '존재 이름만으로 공급 완료를 주장하지 않는다');
    registerLoadedLocalFontFace(face);
    assert.equal(fontFamilyCandidatesForDisplay(family)[0], family, '실제 원본 프로그램을 돋움으로 다시 치환하지 않는다');
    assert.notEqual(fontFamilyCandidatesForDisplay(family, 0, 0, { confirmedLocalFonts: [] })[0], family,
      '명시한 검증 목록은 이전 세션의 전역 프로그램보다 우선한다');
    fonts.delete(face);
    assert.notEqual(fontFamilyCandidatesForDisplay(family)[0], family, '등록 해제한 프로그램을 공급 중으로 오인하지 않는다');
  } finally {
    clearLoadedLocalFontFaces();
    if (alreadyDetected) (getDetectedOSFonts() as Set<string>).add(family);
    if (previous) Object.defineProperty(globalThis, 'document', previous);
    else Reflect.deleteProperty(globalThis, 'document');
  }
});

// 관계형: 존재 probe만 저장된 일반 문서 열기에서도 승인된 원본 프로그램을 조회한다.
// 주석 갱신: 2026-11-07 18:32 KST. 공개 OTF fixture를 사용하며 설치 글꼴은 필요 없다.
test('문서 열기는 이미 승인된 권한으로 존재만 확인한 원본 프로그램을 준비한다', async () => {
  const keys = ['FontFace', 'document', 'queryLocalFonts', 'localStorage', 'navigator'] as const;
  const previous = new Map(keys.map(key => [key, Object.getOwnPropertyDescriptor(globalThis, key)]));
  const source = 'RHWP HFT Outline Fixture';
  const bytes = readFileSync(new URL('../../tests/fixtures/fonts/RHWPHftOutline.otf', import.meta.url));
  let permission = 'granted';
  let queries = 0;
  let stored: string | null = JSON.stringify({ version: 1, source: 'font-presence-probe',
    detectedAt: '2026-11-07T09:00:00Z', families: [source] });
  class LoadedFace {
    status = 'loaded';
    family: string; source: unknown;
    constructor(family: string, source: unknown) { this.family = family; this.source = source; }
    async load() { if (typeof this.source === 'string') throw new Error('이름만으로는 프로그램을 증명하지 않는다'); return this; }
  }
  const values = {
    FontFace: LoadedFace, document: { fonts: new Set() },
    navigator: { permissions: { query: async () => ({ state: permission }) } },
    queryLocalFonts: async () => { queries++; return [{ family: 'API name',
      fullName: 'API name Regular', postscriptName: 'RHWPHftOutline-Regular', style: 'Regular',
      blob: async () => new Blob([bytes]) }]; },
    localStorage: { getItem() { return stored; }, setItem(_key: string, value: string) { stored = value; }, removeItem() { stored = null; } },
  };
  for (const key of keys) Object.defineProperty(globalThis, key, { configurable: true, value: values[key] });
  const plan = { environmentId: null, requests: [{ source, primary: [source], substitute: [] }] };
  try {
    resetLocalFontsForTests();
    await loadStoredLocalFonts();
    const programs = await prepareDeclaredLocalPrograms(plan, () => true);
    assert.equal(programs.length, 1, '재감지 버튼 없이 저장된 존재 확인을 실제 승인 프로그램으로 연결한다');
    assert.equal(programs[0].openTypeCff, true);
    assert.ok(queries > 0);
    for (const state of ['prompt', 'denied']) {
      permission = state; queries = 0;
      stored = JSON.stringify({ version: 1, source: 'font-presence-probe', detectedAt: '2026-11-07T09:00:00Z', families: [source] });
      resetLocalFontsForTests(); await loadStoredLocalFonts();
      assert.deepEqual(await prepareDeclaredLocalPrograms(plan, () => true), []);
      assert.equal(queries, 0, '일반 열기에서 승인되지 않은 권한 창이나 조회를 만들지 않는다');
    }
    permission = 'granted'; queries = 0;
    await clearStoredLocalFonts();
    assert.deepEqual(await prepareDeclaredLocalPrograms(plan, () => true), [],
      '초기화 후 브라우저 권한이 남아 있어도 재선택 전에는 프로그램을 자동 공급하지 않는다');
    assert.equal(queries, 0, '감지 초기화는 자동 재감지로 되돌리지 않는다');
    await detectLocalFonts({ force: true, candidateFamilies: [source] });
    assert.equal((await prepareDeclaredLocalPrograms(plan, () => true)).length, 1,
      '사용자가 다시 감지를 선택하면 원본 프로그램 공급을 재개한다');
  } finally {
    resetLocalFontsForTests(); clearLoadedLocalFontFaces();
    for (const key of keys) {
      const descriptor = previous.get(key);
      if (descriptor) Object.defineProperty(globalThis, key, descriptor);
      else Reflect.deleteProperty(globalThis, key);
    }
  }
});

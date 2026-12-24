// 관계형: 승인된 로컬 글꼴의 수식 원 face 프로그램을 엔진의 글리프 포함 판정에 등록하는 소유·수명.
// 주석 갱신: 2026-12-24T15:50:00+09:00, 조회하는 수식 face에 구형 수식 포함. mock bytes는 실제 cmap이나 시각 증거가 아니다.
// 엔진이 등록된 cmap으로 원 face 글리프를 고르는 계약은 scripts/tests/equation-canvas-source-fallback.browser.mjs가,
// 실제 화면은 e2e/equation-source-font-issue9455.test.mjs가 검사한다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { EQUATION_SOURCE_FAMILIES, EquationSourceFontSession } from '../src/core/equation-source-font-session.ts';

function owner() {
  const calls: string[] = [];
  return {
    calls,
    registerTextFontGlyphCoverage(family: string, bytes: Uint8Array, faceIndex: number) {
      calls.push(`register ${family} ${bytes.byteLength} ${faceIndex}`);
      return true;
    },
    clearTextFontFamily(family: string) { calls.push(`clear ${family}`); },
  };
}

const programs = (installed: Record<string, number>) => async (family: string) =>
  family in installed ? new Uint8Array(installed[family]).buffer : null;

test('승인된 로컬 글꼴의 프로그램을 한 번만 등록한다', async () => {
  const doc = owner();
  const session = new EquationSourceFontSession({ enabled: () => true, loadBytes: programs({ HyhwpEQ: 12 }) });
  assert.equal(await session.prepare(doc, ['HyhwpEQ'], 'g1', () => true), true);
  assert.deepEqual(doc.calls, ['register HyhwpEQ 12 0']);
  assert.equal(await session.prepare(doc, ['HyhwpEQ'], 'g1', () => true), false);
  assert.deepEqual(doc.calls, ['register HyhwpEQ 12 0'], '같은 세대는 다시 등록하지 않는다');
});

test('글꼴 세대가 바뀌면 이전 등록을 지우고 다시 등록한다', async () => {
  const doc = owner();
  const session = new EquationSourceFontSession({ enabled: () => true, loadBytes: programs({ HyhwpEQ: 12 }) });
  await session.prepare(doc, ['HyhwpEQ'], 'g1', () => true);
  assert.equal(await session.prepare(doc, ['HyhwpEQ'], 'g2', () => true), true);
  assert.deepEqual(doc.calls, ['register HyhwpEQ 12 0', 'clear HyhwpEQ', 'register HyhwpEQ 12 0']);
});

test('로컬 글꼴 사용이 꺼지면 등록을 지우고 새로 등록하지 않는다', async () => {
  const doc = owner();
  let enabled = true;
  const session = new EquationSourceFontSession({ enabled: () => enabled, loadBytes: programs({ HyhwpEQ: 12 }) });
  await session.prepare(doc, ['HyhwpEQ'], 'g1', () => true);
  enabled = false;
  assert.equal(await session.prepare(doc, ['HyhwpEQ'], 'g1', () => true), true);
  assert.deepEqual(doc.calls, ['register HyhwpEQ 12 0', 'clear HyhwpEQ']);
  assert.equal(await session.prepare(doc, ['HyhwpEQ'], 'g1', () => true), false);
  assert.deepEqual(doc.calls, ['register HyhwpEQ 12 0', 'clear HyhwpEQ']);
});

test('프로그램을 읽지 못한 face는 등록하지 않는다', async () => {
  const doc = owner();
  const session = new EquationSourceFontSession({ enabled: () => true, loadBytes: programs({ HancomEQN: 7 }) });
  assert.equal(await session.prepare(doc, ['HyhwpEQ', 'HancomEQN'], 'g1', () => true), true);
  assert.deepEqual(doc.calls, ['register HancomEQN 7 0']);
});

test('프로그램을 읽는 사이 문서가 바뀌면 등록하지 않는다', async () => {
  const doc = owner();
  let current = true;
  const session = new EquationSourceFontSession({
    enabled: () => true,
    loadBytes: async family => { current = false; return programs({ HyhwpEQ: 12 })(family); },
  });
  assert.equal(await session.prepare(doc, ['HyhwpEQ'], 'g1', () => current), false);
  assert.deepEqual(doc.calls, []);
});

test('clear는 이 세션이 등록한 family만 지운다', async () => {
  const doc = owner();
  const session = new EquationSourceFontSession({ enabled: () => true, loadBytes: programs({ HyhwpEQ: 12 }) });
  session.clear(doc);
  assert.deepEqual(doc.calls, [], '등록한 적이 없으면 지우지 않는다');
  await session.prepare(doc, ['HyhwpEQ', 'HancomEQN'], 'g1', () => true);
  session.clear(doc);
  assert.deepEqual(doc.calls, ['register HyhwpEQ 12 0', 'clear HyhwpEQ']);
});

test('읽지 못했거나 엔진이 바꾸지 않은 face는 같은 세대에서 다시 읽지 않는다', async () => {
  const doc = owner();
  doc.registerTextFontGlyphCoverage = (family: string, bytes: Uint8Array, faceIndex: number) => {
    doc.calls.push(`register ${family} ${bytes.byteLength} ${faceIndex}`);
    return false; // 엔진의 등록 결과는 「바뀜」이다. 같은 프로그램이 이미 있거나 읽을 수 없는 프로그램이면 false다.
  };
  const reads: string[] = [];
  const session = new EquationSourceFontSession({
    enabled: () => true,
    loadBytes: async family => { reads.push(family); return programs({ HancomEQN: 7 })(family); },
  });
  assert.equal(await session.prepare(doc, ['HyhwpEQ', 'HancomEQN'], 'g1', () => true), false);
  assert.equal(await session.prepare(doc, ['HyhwpEQ', 'HancomEQN'], 'g1', () => true), false);
  assert.deepEqual(reads, ['HyhwpEQ', 'HancomEQN'], '편집마다 로컬 글꼴을 다시 조회하지 않는다');
  assert.deepEqual(doc.calls, ['register HancomEQN 7 0']);
  session.clear(doc);
  assert.deepEqual(doc.calls, ['register HancomEQN 7 0'], '이 세션이 바꾸지 않은 등록은 지우지 않는다');
  assert.equal(await session.prepare(doc, ['HyhwpEQ', 'HancomEQN'], 'g2', () => true), false);
  assert.deepEqual(reads, ['HyhwpEQ', 'HancomEQN', 'HyhwpEQ', 'HancomEQN'], '글꼴 세대가 바뀌면 다시 읽는다');
});

test('빈 프로그램은 엔진에 넘기지 않는다', async () => {
  const doc = owner();
  const session = new EquationSourceFontSession({ enabled: () => true, loadBytes: programs({ HyhwpEQ: 0 }) });
  assert.equal(await session.prepare(doc, ['HyhwpEQ'], 'g1', () => true), false);
  assert.deepEqual(doc.calls, [], '엔진은 빈 프로그램을 예외로 거부한다');
});

test('설치된 현대·구형 수식 face를 모두 조회한다', async () => {
  const doc = owner();
  const installed = { HyhwpEQ: 12, HancomEQN: 7, 'RHWP Hancom Legacy Equation': 9 };
  const session = new EquationSourceFontSession({ enabled: () => true, loadBytes: programs(installed) });
  await session.prepare(doc, EQUATION_SOURCE_FAMILIES, 'g1', () => true);
  assert.deepEqual(doc.calls, Object.entries(installed).map(([family, size]) => `register ${family} ${size} 0`));
});

import test from 'node:test';
import { codeOnly } from './support/source-guard.ts';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { assertShowsText, assertDoesNotShowText } from './support/i18n-text.ts';
const commandSource = readFileSync(new URL('../src/command/commands/file.ts', import.meta.url), 'utf8');
const mainSource = readFileSync(new URL('../src/main.ts', import.meta.url), 'utf8');
const bridgeSource = readFileSync(new URL('../src/core/wasm-bridge.ts', import.meta.url), 'utf8');
const dialogSource = readFileSync(new URL('../src/ui/hwp-password-dialog.ts', import.meta.url), 'utf8');
const saveAsDialogSource = readFileSync(new URL('../src/ui/save-as-dialog.ts', import.meta.url), 'utf8');
const indexSource = readFileSync(new URL('../index.html', import.meta.url), 'utf8');
const publicWasmSource = readFileSync(new URL('../public/rhwp.js', import.meta.url), 'utf8');
const publicWasmTypes = readFileSync(new URL('../public/rhwp.d.ts', import.meta.url), 'utf8');

function between(source: string, start: string, end: string): string {
  const startIndex = source.indexOf(start);
  assert.notEqual(startIndex, -1, `시작 표식이 있어야 합니다: ${start}`);
  const endIndex = source.indexOf(end, startIndex + start.length);
  assert.notEqual(endIndex, -1, `끝 표식이 있어야 합니다: ${end}`);
  return source.slice(startIndex, endIndex);
}

test('암호 저장 dialog는 확인 입력, 최소 길이, 닫기 시 DOM 초기화를 제공한다', () => {
  const saveDialog = between(dialogSource, 'class HwpSavePasswordDialog', '/** 새 암호와 확인 입력');
  assert.match(saveDialog, /'hwp-save-password-input'/, '새 암호 입력이 있어야 합니다');
  assert.match(saveDialog, /'hwp-save-password-confirmation'/, '암호 확인 입력이 있어야 합니다');
  assert.match(saveDialog, /input\.type = 'password'/, '암호 입력을 마스킹해야 합니다');
  assert.match(saveDialog, /autocomplete = 'off'/, '브라우저 암호 자동완성을 요청하지 않아야 합니다');
  assert.match(saveDialog, /password\.length < 5/, '한컴 UI와 같은 최소 5자 제한이 있어야 합니다');
  assert.match(saveDialog, /password !== this\.confirmationInput\.value/, '확인 입력 일치 여부를 검사해야 합니다');
  assert.match(saveDialog, /this\.passwordInput\.value = ''/, '닫을 때 새 암호 DOM 값을 비워야 합니다');
  assert.match(saveDialog, /this\.confirmationInput\.value = ''/, '닫을 때 확인 DOM 값을 비워야 합니다');
});

test('다른 이름·HWP·HWPX 저장은 공통 대화상자에서 암호 설정을 선택한다', () => {
  assert.match(commandSource, /async function promptSaveAsOptions/, '공통 저장 옵션 대화상자 경로가 있어야 합니다');
  assert.match(commandSource, /showSaveAs\(/, '파일명을 먼저 받는 대화상자를 열어야 합니다');
  assert.match(codeOnly(commandSource), /const passwordFormat = format !== 'hml'/, 'HWP/HWPX에만 암호 설정을 노출해야 합니다');
  assert.match(codeOnly(commandSource), /allowPassword: passwordFormat/, '암호 지원 형식에서만 암호 설정을 노출해야 합니다');
  assert.match(commandSource, /showHwpSavePasswordDialog\(selection\.fileName\)/, '암호 설정을 누르면 암호/확인 대화상자를 열어야 합니다');
  assert.match(commandSource, /exportPasswordProtectedDocumentWithReportForFormat/, '내용 손실 보고를 포함한 전용 암호 serializer를 선택해야 합니다');
  assert.match(commandSource, /암호 설정 저장은 HWP 또는 HWPX 형식에서만 지원합니다/, 'HML 암호 저장을 거부해야 합니다');
  assert.match(commandSource, /id: 'file:save-as'/, '다른 이름으로 저장 command를 유지해야 합니다');
  assert.match(commandSource, /saveAsFormat\(services, 'hwp'\)/, 'HWP 저장도 공통 저장 경로를 써야 합니다');
  assert.match(commandSource, /saveAsFormat\(services, 'hwpx'\)/, 'HWPX 저장도 공통 저장 경로를 써야 합니다');
  assert.doesNotMatch(commandSource, /file:save-as-password/, '별도 암호 저장 menu command를 두면 안 됩니다');
  assert.doesNotMatch(indexSource, /file:save-as-password/, '파일 메뉴에도 별도 암호 저장 항목이 있으면 안 됩니다');
});

test('저장 대화상자는 HWP/HWPX에서만 암호 설정 action을 반환한다', () => {
  assert.match(saveAsDialogSource, /export interface SaveAsDialogResult/, '파일명과 암호 설정 선택을 함께 반환해야 합니다');
  assert.match(saveAsDialogSource, /configurePassword: boolean/, '암호 설정 여부가 명시되어야 합니다');
  assertShowsText(codeOnly(saveAsDialogSource), '암호 설정...', '대화상자에 암호 설정 button이 있어야 합니다');
  assert.match(saveAsDialogSource, /options\.allowPassword === true/, '호출자가 암호 설정 노출 여부를 제어해야 합니다');
});

test('Studio는 암호 문자열을 보관하지 않고 보호 저장 여부만 기억한다', () => {
  const protectedSave = between(commandSource, 'async function saveAsFormat', 'function reportSaveError');
  const currentSave = between(commandSource, 'export async function saveCurrentDocument', 'async function fallbackNameForCurrentSave');
  assert.match(protectedSave, /password = '';/, '암호 저장 시도 뒤 지역 암호 참조를 비워야 합니다');
  assert.match(currentSave, /services\.wasm\.requiresPasswordForSave/, '다음 저장에서 재입력을 결정할 상태가 있어야 합니다');
  assert.match(currentSave, /password = '';/, '일반 저장의 재입력 암호 참조도 비워야 합니다');
  assert.doesNotMatch(protectedSave, /localStorage|sessionStorage|console\.|fileName\s*[:=]\s*password/i, '암호를 영속/로그/파일명 경로로 보내면 안 됩니다');
  assert.match(bridgeSource, /private _requiresPasswordForSave = false/, 'bridge는 boolean 상태만 보관해야 합니다');
  assert.match(bridgeSource, /exportHwpWithPassword\(password: string\)/, 'HWP password WASM facade가 있어야 합니다');
  assert.match(bridgeSource, /exportHwpxWithPassword\(password: string\)/, 'HWPX password WASM facade가 있어야 합니다');
  assert.match(bridgeSource, /exportHwpWithPasswordAndReport\(password: string\)/, '명시 HWP 암호 저장은 reported facade를 제공해야 합니다');
  assert.match(bridgeSource, /exportHwpxWithPasswordAndReport\(password: string\)/, '명시 HWPX 암호 저장은 reported facade를 제공해야 합니다');
});

test('보호 상태 변경은 fallback download가 성공한 뒤에만 commit한다', () => {
  const protectedSave = between(commandSource, 'async function saveAsFormat', 'function reportSaveError');
  const fallbackPersist = protectedSave.indexOf('persistDownloadWithContentLoss(');
  const protectionCommit = protectedSave.indexOf(
    'services.wasm.requiresPasswordForSave = password !== null;',
    fallbackPersist,
  );
  assert.ok(fallbackPersist >= 0, 'fallback download 경로가 있어야 합니다');
  assert.ok(protectionCommit > fallbackPersist,
    'download가 예외 없이 시작되기 전에 기존 보호 상태를 바꾸면 안 됩니다');
});

test('다른 이름 저장은 새 문서명 상태와 최근 문서를 함께 갱신한다', () => {
  const protectedSave = between(commandSource, 'async function saveAsFormat', 'function reportSaveError');
  assert.match(protectedSave, /addRecentDoc\(\{[\s\S]*?fileName: downloadName/, 'fallback 저장본도 최근 문서에 기록해야 합니다');
  assert.match(protectedSave, /services\.refreshDocumentStatus\(\)/, '저장 뒤 상태바 문서명을 갱신해야 합니다');
  assert.match(commandSource, /function completeHandleSave[\s\S]*?addRecentDoc\(/, '파일 handle 저장본도 최근 문서에 기록해야 합니다');
  assert.match(mainSource, /refreshDocumentStatus: \(\) => \{[\s\S]*?wasm\.fileName/, '상태바 갱신은 현재 문서명을 사용해야 합니다');
  assert.match(codeOnly(mainSource), /RECENT_SUBMENU_COLLAPSED_LIMIT = 8/, '최근 문서는 기본 8개만 보여야 합니다');
  assertShowsText(mainSource, '최근 문서 더보기', '9개 이상이면 더보기 항목을 제공해야 합니다');
});

test('보호된 문서의 Save As 기본 확인은 평문 exporter를 고르지 않는다', () => {
  const prompt = between(commandSource, 'async function promptSaveAsOptions', 'async function saveAsFormat');
  const onConfirm = between(saveAsDialogSource, 'protected onConfirm()', 'override hide()');
  assert.match(
    codeOnly(prompt),
    /inheritPassword: protectedDoc && passwordFormat/,
    '암호 지원 형식 Save As는 보호 의도를 기본 계승해야 합니다',
  );
  assert.match(
    codeOnly(onConfirm),
    /configurePassword: this.inheritPassword/,
    '보호된 문서의 확인 단추는 암호 설정 흐름으로 이어져야 합니다',
  );
  assert.match(
    prompt,
    /showHwpSavePasswordDialog\(selection\.fileName\)/,
    '기본 확인 뒤 암호를 다시 입력받아야 합니다',
  );
  assert.doesNotMatch(
    codeOnly(onConfirm),
    /configurePassword: false/,
    '기본 확인이 평문을 암묵 선택하면 안 됩니다',
  );
});

test('평문 사본은 명시적 보호 해제 동작에서만 만든다', () => {
  assertShowsText(codeOnly(saveAsDialogSource), '암호 없이 저장', '보호된 문서에 암호 없이 저장 선택이 있어야 합니다');
  assert.match(
    saveAsDialogSource,
    /configurePassword: false/,
    '암호 없이 저장만 평문 결과를 내야 합니다',
  );
  const prompt = between(commandSource, 'async function promptSaveAsOptions', 'async function saveAsFormat');
  assertShowsText(
    prompt,
    'HML 형식은 문서 암호를 지원하지 않습니다. 암호 없이 저장하면 보호가 해제됩니다. 계속할까요?',
    '암호 미지원 형식은 보호 해제 경고를 거쳐야 합니다',
  );
  assert.match(prompt, /showConfirm\(/, '보호 해제 경고는 확인 대화상자여야 합니다');
  assert.match(
    prompt,
    /if \(!confirmed\) return null/,
    '경고를 취소하면 기존 보호 의도를 유지해야 합니다',
  );
});

test('Save As 암호 입력 취소는 persist 전에 보호 상태를 바꾸지 않는다', () => {
  const prompt = between(commandSource, 'async function promptSaveAsOptions', 'async function saveAsFormat');
  const saveAs = between(commandSource, 'async function saveAsFormat', 'function reportSaveError');
  const passwordCancel = prompt.indexOf('if (password === null) return null;');
  const createPayload = saveAs.indexOf('createSavePayload(');
  const protectionCommit = saveAs.indexOf('services.wasm.requiresPasswordForSave = password !== null;');
  assert.ok(passwordCancel >= 0, '암호 입력 취소 경로가 있어야 합니다');
  assert.ok(createPayload >= 0, 'export는 옵션이 확정된 뒤에만 호출해야 합니다');
  assert.ok(
    protectionCommit > createPayload,
    '보호 상태 변경은 persist 성공 콜백에서만 이루어져야 합니다',
  );
});

test('Studio public WASM 배포물도 암호 저장 binding을 제공한다', () => {
  assert.match(publicWasmSource, /exportHwpWithPassword\(password\)/, 'public JS HWP binding이 있어야 합니다');
  assert.match(publicWasmSource, /exportHwpxWithPassword\(password\)/, 'public JS HWPX binding이 있어야 합니다');
  assert.match(publicWasmTypes, /exportHwpWithPassword\(password: string\): Uint8Array/, 'public HWP type이 있어야 합니다');
  assert.match(publicWasmTypes, /exportHwpxWithPassword\(password: string\): Uint8Array/, 'public HWPX type이 있어야 합니다');
});

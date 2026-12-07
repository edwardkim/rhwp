/**
 * E2E 테스트: #886 저장되지 않은 변경사항 보호 — 확인 창 없는 복구본 보존
 *
 * 파일을 열거나 새 문서로 바꿀 때마다 뜨던 저장 확인 창을 없앴다. 대신 변경분을
 * 자동저장 복구본으로 남기고, [파일 → 복구본 열기]에서 다시 열 수 있어야 한다.
 */
import { runTest, createNewDocument, typeText, screenshot, assert, setTestCase } from './helpers.mjs';

const MARKER = 'UNSAVED_GUARD_TEST';

async function requestNewDocument(page) {
  await page.evaluate(() => window.__eventBus?.emit('create-new-document'));
}

async function hasUnsavedModal(page) {
  return await page.evaluate(() => {
    const dialog = document.querySelector('.modal-overlay .dialog-wrap');
    return Boolean(dialog?.textContent?.includes('저장하지 않은 변경사항'));
  });
}

/** 자동저장 복구본 저장소를 열어 콜백을 실행한다(이전 실행의 복구본과 섞이지 않게 하는 용도). */
async function withDraftStore(page, mode) {
  return await page.evaluate(async (txMode) => await new Promise((resolve, reject) => {
    const open = indexedDB.open('rhwpStudioAutosave');
    open.onerror = () => reject(open.error);
    open.onsuccess = () => {
      const db = open.result;
      const names = [...db.objectStoreNames];
      if (names.length === 0) { db.close(); resolve([]); return; }
      const tx = db.transaction(names[0], txMode === 'clear' ? 'readwrite' : 'readonly');
      const store = tx.objectStore(names[0]);
      const req = txMode === 'clear' ? store.clear() : store.getAll();
      req.onsuccess = () => {
        const rows = txMode === 'clear' ? [] : req.result.map((d) => ({ id: d.id, savedAt: d.savedAt }));
        db.close();
        resolve(rows);
      };
      req.onerror = () => reject(req.error);
    };
  }), mode);
}

async function currentText(page) {
  return await page.evaluate(() => {
    try {
      return window.__wasm?.getTextRange(0, 0, 0, 200) ?? '';
    } catch {
      return '';
    }
  });
}

runTest('저장되지 않은 변경사항 — 확인 창 없이 복구본으로 보존', async ({ page }) => {
  setTestCase('TC-1: dirty 상태에서 새 문서 시도 시 확인 창 없이 전환');
  await createNewDocument(page);
  await withDraftStore(page, 'clear');
  await typeText(page, MARKER);
  assert(await page.evaluate(() => window.__documentState.isDirty()), '입력 뒤 dirty 상태');

  await requestNewDocument(page);
  await page.waitForFunction(
    (marker) => !(window.__wasm?.getTextRange(0, 0, 0, 200) ?? '').includes(marker),
    { timeout: 5000 },
    MARKER,
  );
  assert(!await hasUnsavedModal(page), '저장 확인 창이 뜨지 않음');
  assert(!(await currentText(page)).includes(MARKER), '새 문서로 바로 전환');
  await screenshot(page, 'unsaved-guard-no-modal');

  setTestCase('TC-2: 이전 변경분은 복구본으로 남는다');
  await page.waitForSelector('.toast', { timeout: 3000 }).catch(() => null);
  const drafts = await withDraftStore(page, 'read')
    .catch((error) => { throw new Error(`복구본 저장소 조회 실패: ${error}`); });
  assert(drafts.length >= 1, `복구본이 1개 이상 남아 있음 (count=${drafts.length})`);
  // 시작 시 저장소를 비웠으므로 가장 최근 복구본이 방금 보존한 문서다.
  const preservedId = drafts.reduce((a, b) => (b.savedAt > a.savedAt ? b : a)).id;

  setTestCase('TC-3: [파일 → 복구본 열기]로 되살린다');
  await page.evaluate(() => window.__eventBus?.emit('open-autosave-recovery'));
  await page.waitForSelector('.recovery-dialog-body', { timeout: 5000 });
  await screenshot(page, 'unsaved-guard-recovery-dialog');
  const picked = await page.evaluate((id) => {
    const body = document.querySelector('.recovery-dialog-body');
    const radio = body?.querySelector(`input[name="autosave-recovery-draft"][value="${CSS.escape(id)}"]`);
    if (!radio) return false;
    radio.click();
    body.closest('.dialog-wrap')?.querySelector('.dialog-btn-primary')?.click();
    return true;
  }, preservedId);
  assert(picked, '보존한 복구본이 복구 목록에 표시됨');
  await page.waitForFunction(
    (marker) => (window.__wasm?.getTextRange(0, 0, 0, 200) ?? '').includes(marker),
    { timeout: 10000 },
    MARKER,
  );
  assert((await currentText(page)).includes(MARKER), '복구본에서 이전 입력을 되살림');
  await screenshot(page, 'unsaved-guard-restored');
});

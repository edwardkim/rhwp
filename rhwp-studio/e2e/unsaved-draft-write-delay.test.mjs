/**
 * E2E 테스트: 복구본 기록이 지연되는 동안 들어온 입력도 문서 교체 전에 보존한다.
 *
 * 저장 확인 창 없이 다른 문서로 바꿀 때는 현재 변경분을 자동저장 복구본으로 남긴다.
 * IndexedDB 기록이 느린 동안 글을 더 입력하면, 예전에는 첫 입력만 담긴 복구본을
 * "보존 성공"으로 처리해 마지막 입력을 잃었다. 이 테스트는 기록 완료를 늦춘 채
 * 입력 → 새 문서 → [파일 → 복구본 열기]로 마지막 입력까지 되살아나는지 확인한다.
 */
import { runTest, createNewDocument, typeText, screenshot, assert, setTestCase } from './helpers.mjs';

const FIRST = 'DELAY_FIRST_';
const SECOND = 'DELAY_SECOND';

/** 쓰기 트랜잭션의 완료 알림을 `window.__draftWriteDelayMs` 만큼 늦춘다(느린 저장소 흉내). */
async function installDraftWriteDelay(page) {
  await page.evaluate(() => {
    if (window.__draftWriteDelayInstalled) return;
    const proto = IDBTransaction.prototype;
    const desc = Object.getOwnPropertyDescriptor(proto, 'oncomplete');
    Object.defineProperty(proto, 'oncomplete', {
      configurable: true,
      get() { return desc.get.call(this); },
      set(handler) {
        const delay = window.__draftWriteDelayMs ?? 0;
        if (typeof handler !== 'function' || this.mode !== 'readwrite' || delay <= 0) {
          desc.set.call(this, handler);
          return;
        }
        window.__draftWritesDelayed = (window.__draftWritesDelayed ?? 0) + 1;
        desc.set.call(this, function (event) {
          setTimeout(() => handler.call(this, event), delay);
        });
      },
    });
    window.__draftWriteDelayInstalled = true;
  });
}

async function clearDrafts(page) {
  await page.evaluate(async () => await new Promise((resolve, reject) => {
    const open = indexedDB.open('rhwpStudioAutosave');
    open.onerror = () => reject(open.error);
    open.onsuccess = () => {
      const db = open.result;
      const names = [...db.objectStoreNames];
      if (names.length === 0) { db.close(); resolve(); return; }
      const tx = db.transaction(names[0], 'readwrite');
      tx.objectStore(names[0]).clear();
      tx.oncomplete = () => { db.close(); resolve(); };
      tx.onerror = () => reject(tx.error);
    };
  }));
}

async function newestDraftId(page) {
  return await page.evaluate(async () => await new Promise((resolve, reject) => {
    const open = indexedDB.open('rhwpStudioAutosave');
    open.onerror = () => reject(open.error);
    open.onsuccess = () => {
      const db = open.result;
      const tx = db.transaction(db.objectStoreNames[0], 'readonly');
      const req = tx.objectStore(db.objectStoreNames[0]).getAll();
      req.onsuccess = () => {
        db.close();
        const rows = req.result;
        resolve(rows.length ? rows.reduce((a, b) => (b.savedAt > a.savedAt ? b : a)).id : null);
      };
      req.onerror = () => reject(req.error);
    };
  }));
}

function currentText(page) {
  return page.evaluate(() => {
    try { return window.__wasm?.getTextRange(0, 0, 0, 200) ?? ''; } catch { return ''; }
  });
}

runTest('복구본 기록 지연 중 입력 — 마지막 입력까지 보존', async ({ page }) => {
  await createNewDocument(page);
  await installDraftWriteDelay(page);
  await clearDrafts(page);

  setTestCase('TC-1: 첫 입력 뒤 복구본 기록을 늦춘 채 새 문서를 요청한다');
  await typeText(page, FIRST);
  await page.evaluate(() => { window.__draftWriteDelayMs = 1200; window.__draftWritesDelayed = 0; });
  await page.evaluate(() => window.__eventBus?.emit('create-new-document'));
  await page.waitForFunction(() => (window.__draftWritesDelayed ?? 0) > 0, { timeout: 5000 });

  setTestCase('TC-2: 기록이 끝나기 전에 글을 더 입력한다');
  await typeText(page, SECOND);
  assert((await currentText(page)).includes(FIRST + SECOND), '교체 전 문서에 두 입력이 모두 있음');

  await page.waitForFunction(
    (marker) => !(window.__wasm?.getTextRange(0, 0, 0, 200) ?? '').includes(marker),
    { timeout: 15000 },
    FIRST,
  );
  await page.evaluate(() => { window.__draftWriteDelayMs = 0; });
  await screenshot(page, 'draft-delay-switched');

  setTestCase('TC-3: [파일 → 복구본 열기]로 마지막 입력까지 되살린다');
  // 보존 뒤 지연된 마지막 기록까지 끝날 시간을 준다.
  await new Promise((resolve) => setTimeout(resolve, 1500));
  const draftId = await newestDraftId(page);
  assert(draftId, '복구본이 남아 있음');
  await page.evaluate(() => window.__eventBus?.emit('open-autosave-recovery'));
  await page.waitForSelector('.recovery-dialog-body', { timeout: 5000 });
  const picked = await page.evaluate((id) => {
    const body = document.querySelector('.recovery-dialog-body');
    const radio = body?.querySelector(`input[name="autosave-recovery-draft"][value="${CSS.escape(id)}"]`);
    if (!radio) return false;
    radio.click();
    body.closest('.dialog-wrap')?.querySelector('.dialog-btn-primary')?.click();
    return true;
  }, draftId);
  assert(picked, '보존한 복구본이 목록에 있음');
  await page.waitForFunction(
    (marker) => (window.__wasm?.getTextRange(0, 0, 0, 200) ?? '').includes(marker),
    { timeout: 10000 },
    FIRST,
  );
  const restored = await currentText(page);
  await screenshot(page, 'draft-delay-restored');
  assert(restored.includes(FIRST + SECOND), `복구본에 마지막 입력까지 있음 (복원 텍스트: ${JSON.stringify(restored.slice(0, 60))})`);
});

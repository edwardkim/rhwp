/**
 * '다른 이름으로 저장'의 저장 위치 선택을 취소하거나 쓰기에 실패해도 편집이 남고,
 * 다시 저장할 수 있으며, 두 차례 저장·다시 열기에서 내용이 유지되는지 확인한다.
 *
 * 실제 제품 경로를 쓴다: [파일 → 열기](showOpenFilePicker) → 편집 → [다른 이름으로 저장]
 * (showSaveFilePicker) → [파일 → 열기]로 다시 열기 → 편집 → [저장](같은 파일 핸들) →
 * 다시 열기. 운영체제 파일 창 대신 메모리 속 가짜 디스크를 쓴다.
 *
 * 실행: node e2e/run-with-vite.mjs -- node e2e/save-as-location-recovery.test.mjs --mode=headless
 */
import {
  runTest,
  assert,
  setTestCase,
  screenshot,
  typeText,
  clickEditArea,
  moveCursorToStart,
  chooseSaveAsFormat,
  autoDismissLocalFontPrompt,
} from './helpers.mjs';

/** 가짜 디스크와 파일 창을 설치한다. `window.__pickerMode` 로 저장 창 동작을 고른다. */
async function installFakeDisk(page) {
  await page.evaluate(() => {
    window.__disk = new Map();
    window.__alerts = [];
    window.__pickerCalls = 0;
    window.__pickerMode = 'ok';
    window.alert = (m) => { window.__alerts.push(String(m)); };
    const makeHandle = (name) => ({
      kind: 'file',
      name,
      async getFile() {
        const bytes = window.__disk.get(name);
        if (!bytes) throw new DOMException(`${name} 없음`, 'NotFoundError');
        return new File([bytes], name);
      },
      async createWritable() {
        if (window.__pickerMode === 'fail-write') {
          throw new DOMException('디스크가 가득 찼습니다(테스트 주입).', 'QuotaExceededError');
        }
        const chunks = [];
        return {
          async write(data) { chunks.push(new Uint8Array(await new Blob([data]).arrayBuffer())); },
          async close() {
            const size = chunks.reduce((n, c) => n + c.length, 0);
            const out = new Uint8Array(size);
            let at = 0;
            for (const c of chunks) { out.set(c, at); at += c.length; }
            window.__disk.set(name, out);
          },
        };
      },
      async queryPermission() { return 'granted'; },
      async requestPermission() { return 'granted'; },
      async isSameEntry(other) { return other?.name === name; },
    });
    window.__makeHandle = makeHandle;
    window.__openName = null;
    window.showOpenFilePicker = async () => [makeHandle(window.__openName)];
    window.showSaveFilePicker = async (options) => {
      window.__pickerCalls += 1;
      if (window.__pickerMode === 'cancel') throw new DOMException('사용자 취소', 'AbortError');
      return makeHandle(window.__saveName || options?.suggestedName || 'saved.bin');
    };
    // 폴백 다운로드로 새어 나가면 잡아서 실패로 드러낸다.
    window.__downloads = 0;
    HTMLAnchorElement.prototype.click = function () { window.__downloads += 1; };
  });
}

async function runFileCommand(page, cmd) {
  await page.evaluate((id) => {
    const title = document.querySelector('#menu-bar .menu-item[data-menu="file"] .menu-title');
    title?.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true }));
    const item = document.querySelector(`.md-item[data-cmd="${id}"]`);
    if (!item) throw new Error(`메뉴 없음: ${id}`);
    if (item.classList.contains('disabled')) throw new Error(`메뉴 비활성: ${id}`);
    item.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
  }, cmd);
}

/** 다시 연 문서에 입력할 수 있도록 편집 영역에 초점을 주고 문서 처음으로 간다. */
async function focusDocumentStart(page) {
  await clickEditArea(page);
  await moveCursorToStart(page);
}

async function openFromDisk(page, name) {
  await page.evaluate((n) => { window.__openName = n; }, name);
  await runFileCommand(page, 'file:open');
  await page.waitForFunction((n) => window.__wasm?.fileName === n && (window.__wasm?.pageCount ?? 0) > 0,
    { timeout: 30000 }, name);
  await page.evaluate(() => new Promise((r) => setTimeout(r, 800)));
}

const state = (page) => page.evaluate(() => ({
  dirty: window.__documentState.isDirty(),
  fileName: window.__wasm?.fileName,
  // 첫 구역의 앞쪽 문단들을 이어 붙인다(첫 문단이 표·빈 문단인 문서가 있다).
  text: (() => {
    const w = window.__wasm;
    const n = Math.min(w.getParagraphCount(0), 40);
    let out = '';
    for (let i = 0; i < n; i += 1) { try { out += w.getTextRange(0, i, 0, 200) + '\n'; } catch { /* 표 등 */ } }
    return out;
  })(),
  pickerCalls: window.__pickerCalls,
  downloads: window.__downloads,
  alerts: window.__alerts.slice(),
  disk: [...window.__disk.keys()],
}));

async function scenario(page, { format, sample, magic }) {
  const ext = `.${format}`;
  const source = `source${ext}`;
  const saved = `saved${ext}`;
  const M1 = `LOC1${format.toUpperCase()}`;
  const M2 = `LOC2${format.toUpperCase()}`;

  await autoDismissLocalFontPrompt(page);
  await installFakeDisk(page);
  await page.evaluate(async ({ url, name }) => {
    const buf = new Uint8Array(await (await fetch(url)).arrayBuffer());
    window.__disk.set(name, buf);
  }, { url: `/samples/${sample}`, name: source });

  setTestCase(`${format}: 열기 → 편집`);
  await openFromDisk(page, source);
  await focusDocumentStart(page);
  await typeText(page, M1);
  let s = await state(page);
  assert(s.dirty && s.text.includes(M1), `${format}: 편집 뒤 dirty (text=${JSON.stringify(s.text.slice(0, 30))})`);

  setTestCase(`${format}: 저장 위치 선택 취소`);
  await page.evaluate(() => { window.__pickerMode = 'cancel'; window.__saveName = null; });
  await chooseSaveAsFormat(page, format, { confirm: true });
  await page.waitForFunction(() => window.__pickerCalls >= 1, { timeout: 10000 });
  await page.evaluate(() => new Promise((r) => setTimeout(r, 800)));
  s = await state(page);
  assert(s.dirty, `${format}: 취소 뒤에도 편집이 저장 안 된 상태로 남음`);
  assert(s.fileName === source, `${format}: 취소 뒤 문서 이름 유지 (${s.fileName})`);
  assert(s.downloads === 0 && s.alerts.length === 0, `${format}: 취소는 다운로드·오류 없이 끝남`);

  setTestCase(`${format}: 쓰기 실패`);
  await page.evaluate((n) => { window.__pickerMode = 'fail-write'; window.__saveName = n; }, saved);
  await chooseSaveAsFormat(page, format, { confirm: true });
  await page.waitForFunction(() => window.__pickerCalls >= 2, { timeout: 10000 });
  // 쓰기에 실패하면 다운로드로 대신 저장할지 묻는다. 안내가 실패를 알려야 한다.
  await page.waitForFunction(() => [...document.querySelectorAll('.save-as-location-hint')]
    .some((el) => el.offsetParent !== null && el.textContent.includes('저장하지 못했습니다')), { timeout: 10000 });
  await screenshot(page, `save-as-location-${format}-write-failed`);
  s = await state(page);
  assert(s.dirty, `${format}: 쓰기 실패 뒤에도 편집이 저장 안 된 상태로 남음`);
  assert(!s.disk.includes(saved), `${format}: 실패한 쓰기는 파일을 남기지 않음`);
  // 다운로드로 대신 저장하지 않고 취소한다 → 편집은 그대로, 다시 저장할 수 있어야 한다.
  await page.evaluate(() => {
    const hint = [...document.querySelectorAll('.save-as-location-hint')].find((el) => el.offsetParent !== null);
    const buttons = [...(hint?.closest('.dialog-wrap')?.querySelectorAll('button') ?? [])];
    buttons.find((b) => b.textContent.trim() === '취소')?.click();
  });
  await page.waitForFunction(() => ![...document.querySelectorAll('.dialog-wrap')].some((el) => el.offsetParent !== null),
    { timeout: 5000 });
  s = await state(page);
  assert(s.dirty && s.downloads === 0 && s.fileName === source,
    `${format}: 다운로드 취소 뒤 편집·문서 이름 유지 (dirty=${s.dirty}, downloads=${s.downloads}, name=${s.fileName})`);

  setTestCase(`${format}: 다시 저장 → 다시 열기 (1회차)`);
  await page.evaluate((n) => { window.__pickerMode = 'ok'; window.__saveName = n; window.__alerts = []; }, saved);
  await chooseSaveAsFormat(page, format, { confirm: true });
  await page.waitForFunction((n) => window.__disk.has(n) && !window.__documentState.isDirty(),
    { timeout: 20000 }, saved);
  s = await state(page);
  assert(s.fileName === saved, `${format}: 저장 뒤 문서가 새 파일을 가리킴 (${s.fileName})`);
  const head = await page.evaluate((n) => Array.from(window.__disk.get(n).slice(0, 4)), saved);
  assert(magic(head), `${format}: 저장 바이트 형식 (${head})`);
  await openFromDisk(page, saved);
  s = await state(page);
  assert(s.text.includes(M1), `${format}: 다시 연 문서에 첫 편집 유지`);

  setTestCase(`${format}: 편집 → [저장] → 다시 열기 (2회차)`);
  await focusDocumentStart(page);
  await typeText(page, M2);
  s = await state(page);
  assert(s.dirty && s.text.includes(M2), `${format}: 다시 연 문서에서 두 번째 편집 뒤 dirty`);
  const callsBefore = s.pickerCalls;
  await runFileCommand(page, 'file:save');
  await page.waitForFunction(() => !window.__documentState.isDirty(), { timeout: 20000 });
  s = await state(page);
  assert(s.pickerCalls === callsBefore, `${format}: [저장]은 같은 파일에 덮어씀(저장 위치 창 없음)`);
  await openFromDisk(page, saved);
  s = await state(page);
  assert(s.text.includes(M1) && s.text.includes(M2),
    `${format}: 두 번째 저장·다시 열기 뒤 두 편집 모두 유지 (text=${JSON.stringify(s.text.slice(0, 40))})`);
  await screenshot(page, `save-as-location-${format}`);
}

await runTest('HWP: 저장 위치 취소·쓰기 실패 뒤 다시 저장하고 두 번 다시 연다', async ({ page }) => {
  await scenario(page, {
    format: 'hwp',
    sample: 'biz_plan.hwp',
    magic: (h) => h[0] === 0xd0 && h[1] === 0xcf && h[2] === 0x11 && h[3] === 0xe0,
  });
});

await runTest('HWPX: 저장 위치 취소·쓰기 실패 뒤 다시 저장하고 두 번 다시 연다', async ({ page }) => {
  await scenario(page, {
    format: 'hwpx',
    sample: 'hwpx/footnote-01.hwpx',
    magic: (h) => h[0] === 0x50 && h[1] === 0x4b,
  });
});

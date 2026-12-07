/**
 * DOCX 내보내기 전후로 원본 HWP·HWPX 의 저장 위치·문서 이름·미저장 상태가 유지되고,
 * 변환에서 빠진 내용(WMF 그림 등)을 완료 안내로 알리는지 확인한다.
 *
 * 실제 제품 경로: [파일 → 열기](showOpenFilePicker) → 편집 → [Word 문서(.docx)로 내보내기]
 * (showSaveFilePicker) → [저장]이 원본 파일 핸들에 그대로 쓰는지 → 다시 열기.
 * 운영체제 파일 창 대신 메모리 속 가짜 디스크를 쓴다.
 *
 * 실행: node e2e/run-with-vite.mjs -- node e2e/docx-export-state.test.mjs --mode=headless
 */
import {
  runTest,
  assert,
  setTestCase,
  screenshot,
  typeText,
  clickEditArea,
  moveCursorToStart,
  waitForCanvas,
} from './helpers.mjs';

/** 글꼴이 없는 headless 환경의 '로컬 글꼴 감지' 안내를 '대체 글꼴로 보기'로 닫는다. */
async function dismissLocalFontPrompt(page) {
  await page.evaluate(() => {
    if (window.__fontPromptWatcher) return;
    const dismiss = () => {
      const dialog = [...document.querySelectorAll('.dialog-wrap')].find((el) =>
        el.querySelector('.dialog-title')?.textContent.includes('로컬 글꼴 감지'));
      [...(dialog?.querySelectorAll('button') ?? [])]
        .find((el) => el.textContent.trim() === '대체 글꼴로 보기')?.click();
    };
    window.__fontPromptWatcher = new MutationObserver(dismiss);
    window.__fontPromptWatcher.observe(document.body, { childList: true, subtree: true });
    dismiss();
  });
}

async function installFakeDisk(page) {
  await page.evaluate(() => {
    window.__disk = new Map();
    window.__alerts = [];
    window.__pickerCalls = [];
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
        const chunks = [];
        return {
          async write(data) { chunks.push(new Uint8Array(await new Blob([data]).arrayBuffer())); },
          async close() {
            const out = new Uint8Array(chunks.reduce((n, c) => n + c.length, 0));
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
    window.__openName = null;
    window.showOpenFilePicker = async () => [makeHandle(window.__openName)];
    window.showSaveFilePicker = async (options) => {
      window.__pickerCalls.push(options?.suggestedName ?? '');
      if (window.__pickerMode === 'cancel') throw new DOMException('사용자 취소', 'AbortError');
      return makeHandle(window.__saveName || options?.suggestedName || 'saved.bin');
    };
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

async function openFromDisk(page, name) {
  await page.evaluate((n) => { window.__openName = n; }, name);
  await runFileCommand(page, 'file:open');
  await page.waitForFunction((n) => window.__wasm?.fileName === n && (window.__wasm?.pageCount ?? 0) > 0,
    { timeout: 30000 }, name);
  await waitForCanvas(page, 30000);
  await page.evaluate(() => new Promise((r) => setTimeout(r, 800)));
}

const settle = (page, ms = 800) => page.evaluate((t) => new Promise((r) => setTimeout(r, t)), ms);

const state = (page) => page.evaluate(() => ({
  dirty: window.__documentState.isDirty(),
  fileName: window.__wasm?.fileName,
  text: (() => {
    const w = window.__wasm;
    const n = Math.min(w.getParagraphCount(0), 40);
    let out = '';
    for (let i = 0; i < n; i += 1) { try { out += w.getTextRange(0, i, 0, 200) + '\n'; } catch { /* 표 등 */ } }
    return out;
  })(),
  pickerCalls: window.__pickerCalls.slice(),
  downloads: window.__downloads,
  alerts: window.__alerts.slice(),
  toasts: [...document.querySelectorAll('#rhwp-toast-container *')]
    .map((el) => el.textContent || '').join('\n'),
}));

/** 가짜 디스크 파일의 앞 4바이트와, ZIP 안에 특정 이름이 있는지. */
const diskInfo = (page, name, needle) => page.evaluate(({ n, s }) => {
  const b = window.__disk.get(n);
  if (!b) return null;
  const head = [...b.slice(0, 4)].map((x) => x.toString(16).padStart(2, '0')).join(' ');
  const text = new TextDecoder('latin1').decode(b);
  return { head, size: b.length, has: s ? text.includes(s) : false };
}, { n: name, s: needle });

async function scenario(page, { format, sample, expectLoss }) {
  const source = `source.${format}`;
  const out = `out-${format}.docx`;
  const M1 = `DOCX1${format.toUpperCase()}`;
  const M2 = `DOCX2${format.toUpperCase()}`;

  await dismissLocalFontPrompt(page);
  await installFakeDisk(page);
  await page.evaluate(async ({ url, name }) => {
    window.__disk.set(name, new Uint8Array(await (await fetch(url)).arrayBuffer()));
  }, { url: `/samples/${sample}`, name: source });
  const originalBytes = await diskInfo(page, source);

  setTestCase(`${format}: 열기 → 편집`);
  await openFromDisk(page, source);
  await clickEditArea(page);
  await moveCursorToStart(page);
  await typeText(page, M1);
  let s = await state(page);
  assert(s.dirty && s.text.includes(M1), `${format}: 편집 뒤 미저장 상태`);

  setTestCase(`${format}: DOCX 저장 위치 취소`);
  await page.evaluate(() => { window.__pickerMode = 'cancel'; window.__saveName = null; });
  await runFileCommand(page, 'file:export-docx');
  await page.waitForFunction(() => window.__pickerCalls.length >= 1, { timeout: 30000 });
  await settle(page);
  s = await state(page);
  assert(s.pickerCalls[0] === 'source.docx', `${format}: 기본 이름은 원본 이름의 .docx (${s.pickerCalls[0]})`);
  assert(s.dirty && s.fileName === source, `${format}: 취소 뒤 미저장 상태·문서 이름 유지`);
  assert(s.downloads === 0 && s.alerts.length === 0, `${format}: 취소는 다운로드·오류 없이 끝남`);

  setTestCase(`${format}: DOCX 내보내기`);
  await page.evaluate((n) => { window.__pickerMode = 'ok'; window.__saveName = n; }, out);
  await runFileCommand(page, 'file:export-docx');
  await page.waitForFunction((n) => window.__disk.has(n), { timeout: 30000 }, out);
  await settle(page);
  const docx = await diskInfo(page, out, 'word/document.xml');
  assert(docx?.head === '50 4b 03 04' && docx.has, `${format}: DOCX 는 word/document.xml 을 담은 ZIP (${docx?.head})`);
  s = await state(page);
  assert(s.dirty, `${format}: DOCX 내보내기 뒤에도 원본은 미저장 상태`);
  assert(s.fileName === source, `${format}: DOCX 내보내기 뒤 문서 이름 유지 (${s.fileName})`);
  const sourceAfterExport = await diskInfo(page, source);
  assert(sourceAfterExport.size === originalBytes.size, `${format}: 원본 파일은 DOCX 내보내기로 바뀌지 않음`);
  assert(s.downloads === 0 && s.alerts.length === 0, `${format}: 다운로드·오류 없음`);
  if (expectLoss) {
    assert(s.toasts.includes('DOCX 파일은 저장되었지만 변환하지 못한 내용이 빠졌습니다'),
      `${format}: 빠진 내용 안내 표시`);
    for (const kind of [].concat(expectLoss)) {
      assert(s.toasts.includes(kind), `${format}: 안내에 "${kind}" 포함 (${JSON.stringify(s.toasts.slice(0, 300))})`);
    }
  } else {
    assert(s.toasts.includes(`Word 문서로 내보냈습니다: ${out}`), `${format}: 완료 안내 표시`);
  }
  await screenshot(page, `docx-export-${format}-notice`);

  setTestCase(`${format}: [저장]은 원본 위치에 그대로`);
  await clickEditArea(page);
  await moveCursorToStart(page);
  await typeText(page, M2);
  const pickerBefore = (await state(page)).pickerCalls.length;
  await runFileCommand(page, 'file:save');
  await page.waitForFunction(() => !window.__documentState.isDirty(), { timeout: 30000 });
  await settle(page);
  s = await state(page);
  assert(s.pickerCalls.length === pickerBefore, `${format}: [저장]이 저장 위치 창을 다시 열지 않음`);
  assert(s.fileName === source, `${format}: [저장] 뒤 문서 이름 유지`);
  assert(s.downloads === 0, `${format}: [저장]은 다운로드로 새지 않음`);

  setTestCase(`${format}: 원본 다시 열기`);
  await openFromDisk(page, source);
  s = await state(page);
  assert(s.text.includes(M2) && s.text.includes(M1), `${format}: 다시 연 원본에 두 편집 보존`);
  assert(!s.dirty, `${format}: 다시 연 원본은 저장된 상태`);
}

await runTest('HWPX: DOCX 내보내기 전후 원본 저장 위치·상태 유지와 빠진 내용 안내', async ({ page }) => {
  await scenario(page, {
    format: 'hwpx', sample: 'issue6469/wmf_fill_shapes.hwpx', expectLoss: [
      '1구역 그림(WMF 형식은 변환할 수 없음) 5건',
      '1구역 그림(BMP 데이터를 읽을 수 없음) 5건',
      '1구역 글상자 테두리·배경(글은 본문 문단으로 옮김)',
    ],
  });
});

await runTest('HWP: DOCX 내보내기 전후 원본 저장 위치·상태 유지', async ({ page }) => {
  await scenario(page, { format: 'hwp', sample: 'biz_plan.hwp', expectLoss: null });
});

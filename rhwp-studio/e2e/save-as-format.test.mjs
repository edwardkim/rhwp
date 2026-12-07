/**
 * 저장 출력 포맷 선택 (통합 '다른 이름으로 저장'의 파일 형식) E2E — #1613
 *
 * 검증:
 *   1. HWP 문서 → "HWPX 형식으로 저장" → application/hwp+zip blob(PK 매직) 생성.
 *   2. HWPX 문서 → "HWP 형식으로 저장" → application/x-hwp blob(CFB 매직 D0CF11E0) 생성.
 *   3. 산출 blob 을 다시 loadDocument 했을 때 정상 재오픈(페이지 수 1 이상).
 *
 * 실행: node e2e/save-as-format.test.mjs --mode=headless
 */
import { runTest, assert, loadHwpFile, chooseSaveAsFormat } from './helpers.mjs';

// blob 캡처 훅 — showSaveFilePicker 를 모킹해 FS Access 경로로 blob 을 잡는다(폴백 다이얼로그 우회).
async function installSaveHooks(page) {
  await page.evaluate(() => {
    window.__alerts = [];
    window.alert = (m) => { window.__alerts.push(String(m)); };
    window.__savedBlob = null;
    // FS Access picker 를 가짜 핸들로 모킹: createWritable().write(blob) 에서 blob 캡처.
    window.showSaveFilePicker = async (options) => ({
      name: options?.suggestedName || 'saved.hwp',
      async createWritable() {
        return {
          async write(blob) { window.__savedBlob = blob; },
          async close() {},
        };
      },
    });
    // 폴백 download 경로도 혹시 모를 대비로 캡처.
    URL.createObjectURL = (blob) => { window.__savedBlob = blob; return 'blob:captured'; };
    HTMLAnchorElement.prototype.click = function () { /* no-op */ };
  });
}

async function capturedBlobInfo(page) {
  return page.evaluate(async () => {
    const blob = window.__savedBlob;
    if (!blob) return { captured: false };
    const buf = new Uint8Array(await blob.arrayBuffer());
    const head = Array.from(buf.slice(0, 4));
    const info = window.__wasm?.loadDocument(buf, 'saved.bin');
    return { captured: true, type: blob.type, len: buf.length, head, reopenPages: info?.pageCount };
  });
}

await runTest('HWP 문서 → HWPX 형식으로 저장 (다른 이름으로 저장 → HWPX)', async ({ page }) => {
  await loadHwpFile(page, 'biz_plan.hwp');
  const fmt = await page.evaluate(() => window.__wasm?.getSourceFormat?.());
  assert(fmt === 'hwp', `HWP 출처여야 함 (current: ${fmt})`);

  await installSaveHooks(page);
  const t = await chooseSaveAsFormat(page, 'hwpx', { confirm: true });
  assert(t.ok, '다른 이름으로 저장에서 HWPX 형식 선택');

  await page.waitForFunction(() => window.__savedBlob !== null, { timeout: 8000 });
  const r = await capturedBlobInfo(page);
  assert(r.captured, '저장 blob 캡처');
  assert(r.type === 'application/hwp+zip', `MIME application/hwp+zip (current: ${r.type})`);
  // PK 매직 (ZIP): 0x50 0x4B
  assert(r.head[0] === 0x50 && r.head[1] === 0x4B, `PK(ZIP) 매직 (head: ${r.head})`);
  assert((r.reopenPages ?? 0) >= 1, `재오픈 페이지 1 이상 (current: ${r.reopenPages})`);
});

await runTest('HWPX 문서 → HWP 형식으로 저장 (다른 이름으로 저장 → HWP)', async ({ page }) => {
  await loadHwpFile(page, 'hwpx/footnote-01.hwpx');
  const fmt = await page.evaluate(() => window.__wasm?.getSourceFormat?.());
  assert(fmt === 'hwpx', `HWPX 출처여야 함 (current: ${fmt})`);

  await installSaveHooks(page);
  const t = await chooseSaveAsFormat(page, 'hwp', { confirm: true });
  assert(t.ok, '다른 이름으로 저장에서 HWP 형식 선택');

  await page.waitForFunction(() => window.__savedBlob !== null, { timeout: 8000 });
  const r = await capturedBlobInfo(page);
  assert(r.captured, '저장 blob 캡처');
  assert(r.type === 'application/x-hwp', `MIME application/x-hwp (current: ${r.type})`);
  // CFB(OLE) 매직: D0 CF 11 E0
  assert(r.head[0] === 0xd0 && r.head[1] === 0xcf && r.head[2] === 0x11 && r.head[3] === 0xe0,
    `CFB(OLE) 매직 D0CF11E0 (head: ${r.head})`);
  assert((r.reopenPages ?? 0) >= 1, `재오픈 페이지 1 이상 (current: ${r.reopenPages})`);
});

await runTest('저장 위치 창이 막히면 다시 눌러 저장 위치를 고른다', async ({ page }) => {
  await loadHwpFile(page, 'biz_plan.hwp');
  await installSaveHooks(page);
  // 변환이 길어 브라우저가 첫 저장 위치 창을 막은 상황(사용자 동작 만료)을 재현한다.
  await page.evaluate(() => {
    const realPicker = window.showSaveFilePicker;
    window.__pickerCalls = 0;
    window.showSaveFilePicker = async (options) => {
      window.__pickerCalls += 1;
      if (window.__pickerCalls === 1) {
        throw new DOMException('Must be handling a user gesture to show a file picker.', 'SecurityError');
      }
      return realPicker(options);
    };
  });

  const t = await chooseSaveAsFormat(page, 'hwpx', { confirm: true });
  assert(t.ok, '다른 이름으로 저장에서 HWPX 형식 선택');

  await page.waitForFunction(() => [...document.querySelectorAll('.dialog-wrap')]
    .some((el) => el.textContent?.includes('저장 위치 선택')), { timeout: 8000 });
  assert(await page.evaluate(() => window.__savedBlob === null), '막힌 뒤 다운로드로 몰래 저장하지 않음');
  await page.evaluate(() => {
    const dialog = [...document.querySelectorAll('.dialog-wrap')]
      .find((el) => el.textContent?.includes('저장 위치 선택'));
    dialog?.querySelector('.dialog-btn-primary')?.click();
  });
  await page.waitForFunction(() => window.__savedBlob !== null, { timeout: 8000 });
  const calls = await page.evaluate(() => window.__pickerCalls);
  assert(calls === 2, `확인을 누르면 저장 위치 창을 다시 연다 (calls: ${calls})`);
  const r = await capturedBlobInfo(page);
  assert(r.head[0] === 0x50 && r.head[1] === 0x4B, `고른 위치에 HWPX 저장 (head: ${r.head})`);
});

import { resolve } from 'path';

import { runTest, assert } from './helpers.mjs';

// Windows 절대 경로(D:\...)도 Vite /@fs URL로 변환되도록 정규화한다
const EDITOR_MODULE_PATH = resolve(import.meta.dirname, '../../npm/editor/index.js').replace(/\\/g, '/');
const EDITOR_MODULE_URL = EDITOR_MODULE_PATH.startsWith('/')
  ? `/@fs${EDITOR_MODULE_PATH}`
  : `/@fs/${EDITOR_MODULE_PATH}`;
const VITE_URL = process.env.VITE_URL || 'http://localhost:7700';

runTest('@rhwp/editor가 Studio WASM 초기화 실패의 원인을 createEditor에서 알린다', async ({ page }) => {
  await page.setRequestInterception(true);
  page.on('request', (request) => {
    if (request.url().includes('rhwp_bg.wasm')) request.abort('failed');
    else request.continue();
  });
  await page.goto(`${VITE_URL}/@vite/client`, { waitUntil: 'domcontentloaded' });
  const result = await page.evaluate(async (editorModuleUrl) => {
    const { createEditor } = await import(editorModuleUrl);
    const host = document.createElement('div');
    document.body.appendChild(host);
    try {
      await createEditor(host, { studioUrl: `${location.origin}/`, handshakeTimeoutMs: 20_000 });
      return { resolved: true };
    } catch (error) {
      return { code: error.code, message: error.message, iframes: host.querySelectorAll('iframe').length };
    }
  }, EDITOR_MODULE_URL);
  console.log(JSON.stringify(result));
  assert(result.code === 'STUDIO_INIT_FAILED', `초기화 실패 코드로 거절한다: ${result.code}`);
  assert(/^Studio initialization failed: .+/.test(result.message ?? ''), `원인을 담는다: ${result.message}`);
  assert(result.iframes === 0, '실패한 iframe을 남기지 않는다');
}, { skipLoadApp: true });

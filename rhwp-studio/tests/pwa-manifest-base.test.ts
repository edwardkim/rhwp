// 비시각 검사. [#10821] PWA manifest의 앱 주소(start_url·scope·file_handlers의 action)는 빌드 base를 따른다.
// 기대값은 빌드에 준 `--base` 그 자체다. Pages 배포가 쓰는 `/rhwp/`의 결과는 고치기 전과 같아야 한다.
import assert from 'node:assert/strict';
import { isolatedPwa, type IsolatedPwaOptions } from '../build/isolated-pwa.ts';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test, { type TestContext } from 'node:test';

const studio = resolve(import.meta.dirname, '..');

/** Studio의 Vite 설정으로 빈 페이지를 빌드해 manifest를 읽는다. `base`가 없으면 Vite 기본값이다. */
function builtManifest(t: TestContext, base?: string) {
  const root = mkdtempSync(join(tmpdir(), 'rhwp-pwa-base-test-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  writeFileSync(join(root, 'index.html'), '<!doctype html><html><head><title>test</title></head><body></body></html>');
  mkdirSync(join(root, 'public'));
  const env: NodeJS.ProcessEnv = { ...process.env, NODE_DISABLE_COMPILE_CACHE: '1' };
  delete env.RHWP_DESKTOP_PUBLIC_DIR;
  delete env.NODE_TEST_CONTEXT;
  const build = spawnSync(process.execPath, [
    'node_modules/vite/bin/vite.js', 'build', root, '--config', join(studio, 'vite.config.ts'),
    ...(base === undefined ? [] : [`--base=${base}`]),
  ], { cwd: studio, env, encoding: 'utf8' });
  assert.equal(build.status, 0, build.stderr);
  const html = readFileSync(join(root, 'dist', 'index.html'), 'utf8');
  const manifest = JSON.parse(readFileSync(join(root, 'dist', 'manifest.webmanifest'), 'utf8'));
  return { html, manifest };
}

function appUrls(manifest: any) {
  return {
    start_url: manifest.start_url,
    scope: manifest.scope,
    actions: manifest.file_handlers.map((handler: { action: string }) => handler.action),
  };
}

test('PWA manifest app URLs follow the build base', t => {
  for (const base of ['/hwp/', '/docs/editor/']) {
    const { html, manifest } = builtManifest(t, base);
    assert.deepEqual(appUrls(manifest), { start_url: base, scope: base, actions: [base] }, base);
    // 페이지가 manifest를 같은 base에서 찾는다.
    assert.ok(html.includes(`href="${base}manifest.webmanifest"`), html);
    // 파일 연결의 나머지 내용은 base와 무관하다.
    assert.deepEqual(Object.keys(manifest.file_handlers[0].accept), [
      'application/x-hwp', 'application/hwp+zip', 'application/xml', 'text/xml',
    ]);
  }
});

test('the Pages base keeps the deployed PWA manifest app URLs', t => {
  const { manifest } = builtManifest(t, '/rhwp/');
  assert.deepEqual(appUrls(manifest), { start_url: '/rhwp/', scope: '/rhwp/', actions: ['/rhwp/'] });
});

test('a build without a base uses the root for the PWA manifest app URLs', t => {
  const { manifest } = builtManifest(t);
  assert.deepEqual(appUrls(manifest), { start_url: '/', scope: '/', actions: ['/'] });
});

test('resolving the same PWA twice keeps only explicit handler actions', () => {
  const manifest: NonNullable<IsolatedPwaOptions['manifest']> = {
    file_handlers: [
      { accept: { 'application/x-hwp': ['.hwp'] } },
      { action: '/manual/', accept: { 'application/x-hwpx': ['.hwpx'] } },
    ],
  };
  const plugin = isolatedPwa({ manifest }).find(p => p.name === 'rhwp:pwa-base-file-handlers');
  assert.ok(plugin && typeof plugin.configResolved === 'function');
  for (const base of ['/first/', '/second/']) {
    Reflect.apply(plugin.configResolved, plugin, [{ base }]);
    assert.deepEqual(manifest.file_handlers?.map(handler => handler.action), [base, '/manual/']);
  }
});

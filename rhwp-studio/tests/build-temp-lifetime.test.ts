// 비시각 검사. 빌드·컴파일 직후 임시 출력이 없어야 하며, 기존 잠금과 배포 파일은 보존한다.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test, { type TestContext } from 'node:test';

const studio = resolve(import.meta.dirname, '..');

function sandbox(t: TestContext) {
  const root = mkdtempSync(join(tmpdir(), 'rhwp-build-test-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const temp = join(root, 'tmp');
  mkdirSync(temp);
  const existing = join(temp, 'keep.lock');
  writeFileSync(existing, 'existing');
  const inode = statSync(existing).ino;
  const env: NodeJS.ProcessEnv = { ...process.env, TMPDIR: temp, TMP: temp, TEMP: temp, NODE_DISABLE_COMPILE_CACHE: '1' };
  delete env.RHWP_DESKTOP_PUBLIC_DIR;
  delete env.NODE_TEST_CONTEXT;
  function checkTemp() {
    assert.deepEqual(readdirSync(temp), ['keep.lock']);
    assert.equal(statSync(existing).ino, inode);
    assert.equal(readFileSync(existing, 'utf8'), 'existing');
  }
  return { root, env, checkTemp };
}

test('Studio compilation failures release the output directory before tests start', t => {
  const { root, env, checkTemp } = sandbox(t);
  for (const name of ['cell-flow-boundary', 'deferred-pagination-runner']) {
    const child = spawnSync(process.execPath, [`tests/${name}.test.ts`], {
      cwd: studio,
      env: { ...env, RHWP_STUDIO_TSC: join(root, 'missing-compiler') },
      encoding: 'utf8',
    });
    assert.equal(child.status, 1, child.stderr);
    assert.match(child.stderr, /compile failed/);
    checkTemp();
  }
});

test('Vite releases Workbox temporary files after success and failed SW writes', t => {
  const { root, env, checkTemp } = sandbox(t);
  writeFileSync(join(root, 'index.html'), '<!doctype html><title>test</title>');
  mkdirSync(join(root, 'public'));
  const build = () => spawnSync(process.execPath, [
    'node_modules/vite/bin/vite.js', 'build', root, '--config', join(studio, 'vite.config.ts'),
    '--base=/rhwp/',
  ], { cwd: studio, env, encoding: 'utf8' });

  const success = build();
  assert.equal(success.status, 0, success.stderr);
  assert.match(readFileSync(join(root, 'dist', 'sw.js'), 'utf8'), /index\.html/);
  assert.ok(readdirSync(join(root, 'dist')).some(name => /^workbox-.*\.js$/.test(name)));
  checkTemp();

  // public 폴더의 동명 디렉터리를 복사해 SW 번들 생성 뒤 쓰기 단계에서 실패시킨다.
  mkdirSync(join(root, 'public', 'sw.js'));
  writeFileSync(join(root, 'public', 'sw.js', 'keep'), 'existing');
  const failure = build();
  assert.equal(failure.status, 1, failure.stderr);
  assert.match(failure.stderr, /sw\.js/);
  checkTemp();
});

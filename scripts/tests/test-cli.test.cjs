'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');

function fixture(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'rhwp test-cli-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const names = ['rhwp', 'rhwp-q', 'rhwp-agent'];
  const pkg = {
    id: 'path+file:///repo/crates/rhwp-cli#0.9.3',
    targets: names.map(name => ({ name, src_path: `src/${name}.rs`, kind: ['bin'] })),
  };
  const messages = pkg.targets.map(target => {
    const executable = path.join(dir, target.name + (process.platform === 'win32' ? '.exe' : ''));
    fs.writeFileSync(executable, target.name, { mode: 0o755 });
    return {
      reason: 'compiler-artifact', package_id: pkg.id, profile: { test: false }, target, executable,
    };
  });
  return { dir, names, pkg, messages };
}

test('nextest profile is independent of cargo profile and test arguments', async () => {
  const { buildArgs, buildTargets } = await import('../with-test-cli.mjs');
  assert.deepEqual(
    buildTargets(['nextest', 'run', '--test', 'suite_3', '--test', 'suite_1'], 'rhwp-cli'),
    ['-p', 'rhwp-cli', '--bins', '-p', 'rhwp', '--test', 'suite_3'],
  );
  assert.deepEqual(
    buildTargets(['test', '--tests', '--', '--test', 'not-a-target'], 'rhwp'),
    ['-p', 'rhwp', '--bins', '--test', 'cli_exit_codes'],
  );
  assert.deepEqual(
    buildArgs(['nextest', 'run', '--profile', 'ci', '--cargo-profile=release-test', '--target-dir', 'out']),
    ['--profile', 'release-test', '--target-dir', 'out'],
  );
  assert.deepEqual(
    buildArgs(['test', '--release', '--features', 'native-skia', '--', '--target=unrelated']),
    ['--profile', 'release', '--features', 'native-skia'],
  );
});

test('only a unique compiler output of the requested package, bin and profile is eligible', async t => {
  const { selectBinaries } = await import('../with-test-cli.mjs');
  const { dir, names, pkg, messages } = fixture(t);
  const select = entries => selectBinaries(entries, pkg, dir);
  const [primary, ...rest] = messages;
  const other = { ...primary, package_id: 'unrelated' };
  assert.deepEqual(Object.keys(select([other, ...messages])), names);
  assert.throws(() => select([other, ...rest]), /실행 파일 없음/);
  assert.throws(() => select([...messages, primary]), /중복/);
  for (const invalid of [
    { profile: { test: true } },
    { executable: rest[0].executable },
    { executable: null },
    { target: { ...primary.target, src_path: 'unrelated.rs' } },
  ]) {
    assert.throws(() => select([{ ...primary, ...invalid }, ...rest]), /잘못된 실행 파일/);
  }
  fs.unlinkSync(primary.executable);
  assert.throws(() => select(messages), /ENOENT/);
});

test('the relocated CLI set must match the archive and each original executable', async t => {
  const { saveBundle, loadBundle, selectBinaries } = await import('../with-test-cli.mjs');
  const { dir, names, pkg, messages } = fixture(t);
  const archive = path.join(dir, 'suite.tar.zst');
  const dest = path.join(dir, 'worker.tar.zst');
  fs.writeFileSync(archive, 'archive');
  saveBundle(archive, selectBinaries(messages, pkg, dir));
  fs.renameSync(archive, dest);
  fs.renameSync(archive + '.cli', dest + '.cli');
  for (const message of messages) fs.unlinkSync(message.executable);
  const relocated = loadBundle(dest);
  for (const name of names) assert.equal(fs.readFileSync(relocated[name], 'utf8'), name);
  fs.writeFileSync(relocated.rhwp, 'stale');
  assert.throws(() => loadBundle(dest), /실행 파일 불일치/);
  fs.writeFileSync(dest, 'different');
  assert.throws(() => loadBundle(dest), /아카이브 불일치/);
});

test('local CLI copies reject a replacement hard link even with identical bytes', async t => {
  const { withReviewBinaries, selectBinaries } = await import('../with-test-cli.mjs');
  const { dir, pkg, messages } = fixture(t);
  const paths = selectBinaries(messages, pkg, dir);
  assert.throws(() => withReviewBinaries(paths, pinned => {
    fs.unlinkSync(pinned.rhwp);
    fs.linkSync(paths.rhwp, pinned.rhwp);
    return 0;
  }, dir), /검토용 실행 파일/);
  assert.equal(fs.readFileSync(paths.rhwp, 'utf8'), 'rhwp');
});

test('a local review pins three executable files and cleans up after a failed test', async t => {
  const { withReviewBinaries, selectBinaries } = await import('../with-test-cli.mjs');
  const { dir, pkg, messages } = fixture(t);
  const original = selectBinaries(messages, pkg, dir);
  const initial = fs.readdirSync(dir);
  assert.throws(() => withReviewBinaries(original, pinned => {
    for (const [name, file] of Object.entries(pinned)) {
      assert.notEqual(file, original[name]);
      assert.equal(fs.readFileSync(file, 'utf8'), name);
      fs.accessSync(file, fs.constants.X_OK);
    }
    throw new Error('fixture failure');
  }, dir), /fixture failure/);
  assert.deepEqual(fs.readdirSync(dir), initial);
  fs.unlinkSync(original.rhwp);
  assert.throws(() => withReviewBinaries(original, () => assert.fail('must not run'), dir), /ENOENT/);
});

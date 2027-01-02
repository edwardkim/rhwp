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

test('the review runner preserves Cargo build inputs, nextest options and arguments after --', async () => {
  const { reviewNextestPlan } = await import('../with-test-cli.mjs');
  const build = ['--locked', '--cargo-profile=release-test', '--target-dir', 'a b', '--tests',
    '--features', 'native-skia', '-p', 'rhwp'];
  const run = ['--profile', 'ci', '--no-fail-fast', '--test-threads', '5', '-E', 'test(=my_case)'];
  const trailing = ['--', '--target-dir', 'unchanged'];
  const command = ['nextest', 'run', ...build, ...run, ...trailing];
  assert.deepEqual(reviewNextestPlan(command), {
    build: ['nextest', 'list', '--list-type', 'binaries-only', '--message-format', 'json', ...build],
    workspace: ['metadata', '--format-version', '1', '--locked', '--features', 'native-skia'],
    run: ['nextest', 'run', ...run],
    trailing,
  });
  assert.deepEqual(reviewNextestPlan(['nextest', 'run', '--locked', '--tests', '-j', '3']).run,
    ['nextest', 'run', '-j', '3']);
  assert.equal(reviewNextestPlan(['nextest', 'run', '--locked', '--', '--tests']), null);
  assert.equal(reviewNextestPlan(['nextest', 'run', '--archive-file', 'a', '--locked', '--tests']), null);
  assert.equal(reviewNextestPlan(['test', '--locked', '--tests']), null);
});

function testInventory(t) {
  const { dir, messages } = fixture(t);
  const folder = fs.mkdtempSync(path.join(dir, 'copies-'));
  const args = ['nextest', 'run', '--locked', '--target-dir', dir, '--tests', '--no-fail-fast'];
  const metadata = {
    'rust-build-meta': { 'target-directory': dir, 'linked-paths': ['keep'] },
    'rust-binaries': Object.fromEntries(messages.map(({ executable }, i) =>
      [`suite${i}`, { 'binary-id': `suite${i}`, 'binary-path': executable, kind: 'test' }])),
  };
  return { folder, args, metadata };
}

test('the pinned nextest inventory survives replacement of every shared executable', async t => {
  const { reviewNextestPlan, runReviewNextest } = await import('../with-test-cli.mjs');
  const { folder, args, metadata } = testInventory(t);
  const plan = reviewNextestPlan(args);
  const code = runReviewNextest(plan, folder, command => {
    const pinned = JSON.parse(fs.readFileSync(command.at(-1)));
    assert.deepEqual(command.slice(0, -1), ['nextest', 'run', '--no-fail-fast',
      '--cargo-metadata', path.join(folder, 'workspace.json'), '--binaries-metadata']);
    assert.deepEqual(pinned['rust-build-meta'], metadata['rust-build-meta']);
    assert.deepEqual(Object.keys(pinned['rust-binaries']), Object.keys(metadata['rust-binaries']));
    for (const [id, before] of Object.entries(metadata['rust-binaries'])) {
      const original = before['binary-path'];
      const file = pinned['rust-binaries'][id]['binary-path'];
      assert.deepEqual(pinned['rust-binaries'][id], { ...before, 'binary-path': file });
      const bytes = fs.readFileSync(original);
      fs.writeFileSync(original, 'changed in place');
      fs.unlinkSync(original);
      assert.equal(fs.statSync(file).nlink, 1);
      assert.deepEqual(fs.readFileSync(file), bytes);
    }
    return 0;
  }, build => {
    if (build === plan.workspace) return '{}';
    assert.deepEqual(build, plan.build);
    return JSON.stringify(metadata);
  });
  assert.equal(code, 0);
});

test('a repeat run checks fresh Cargo bytes and only moves matching executables into the new run', async t => {
  const { reviewNextestPlan, runReviewNextest } = await import('../with-test-cli.mjs');
  const { folder, args, metadata } = testInventory(t);
  const plan = reviewNextestPlan(args);
  const cache = path.join(folder, '.review-nextest.noindex');
  const seen = [];
  let builds = 0;
  const run = status => runReviewNextest(plan, fs.mkdtempSync(path.join(folder, 'run-')), command => {
    const actual = JSON.parse(fs.readFileSync(command.at(-1)))['rust-binaries'];
    assert.deepEqual(fs.readdirSync(cache), []);
    const files = Object.values(actual).map(r => r['binary-path']);
    for (const [id, record] of Object.entries(actual)) {
      const file = record['binary-path'];
      assert.equal(fs.statSync(file).nlink, 1);
      assert.deepEqual(fs.readFileSync(file), fs.readFileSync(metadata['rust-binaries'][id]['binary-path']));
    }
    seen.push(files.map(file => ({ file, ino: fs.statSync(file, { bigint: true }).ino })));
    return status;
  }, command => {
    if (command === plan.workspace) return '{}';
    builds++;
    return JSON.stringify(metadata);
  });
  assert.equal(run(0), 0);
  assert.equal(fs.readdirSync(cache).length, 3);
  // Same path, ID and size, different bytes. Also corrupt one stored copy.
  fs.writeFileSync(metadata['rust-binaries'].suite0['binary-path'], 'RHWP');
  const cached = fs.readdirSync(cache).map(name => path.join(cache, name));
  fs.writeFileSync(cached.find(file => fs.readFileSync(file, 'utf8') === 'rhwp-q'), 'stale!');
  assert.equal(run(0), 0);
  assert.equal(seen[0][2].ino, seen[1][2].ino);
  assert.notEqual(seen[0][2].file, seen[1][2].file);
  assert.equal(run(100), 100);
  assert.equal(fs.readdirSync(cache).length, 0);
  assert.equal(run(0), 0);
  assert.equal(builds, 4);
  assert.equal(seen.length, 4);
});

test('a stored nextest executable cannot alias a shared file or mask a mid-run change', async t => {
  const { reviewNextestPlan, runReviewNextest } = await import('../with-test-cli.mjs');
  const { folder, args, metadata } = testInventory(t);
  const cache = path.join(folder, '.review-nextest.noindex');
  const run = execute => runReviewNextest(reviewNextestPlan(args), fs.mkdtempSync(path.join(folder, 'run-')),
    execute, () => JSON.stringify(metadata));
  assert.equal(run(() => 0), 0);
  assert.throws(() => run(command => {
    const saved = JSON.parse(fs.readFileSync(command.at(-1)))['rust-binaries'].suite0['binary-path'];
    fs.writeFileSync(saved, 'changed');
    return 0;
  }), /검토 사본이 바뀌었습니다/);
  assert.equal(fs.readdirSync(cache).length, 0);
  assert.equal(run(() => 0), 0);
  const file = path.join(cache, fs.readdirSync(cache)[0]);
  fs.unlinkSync(file);
  fs.linkSync(metadata['rust-binaries'].suite0['binary-path'], file);
  assert.throws(() => run(() => assert.fail('must not run')), /잘못된 nextest 보관 파일/);
});

test('reject duplicate destination names even on a cache hit', async t => {
  const { reviewNextestPlan, runReviewNextest } = await import('../with-test-cli.mjs');
  const { folder, args, metadata } = testInventory(t);
  const run = execute => runReviewNextest(reviewNextestPlan(args), fs.mkdtempSync(path.join(folder, 'run-')),
    execute, () => JSON.stringify(metadata));
  assert.equal(run(() => 0), 0);
  metadata['rust-binaries'].suite1['binary-path'] = metadata['rust-binaries'].suite0['binary-path'];
  assert.throws(() => run(() => assert.fail('must not run')), /중복 nextest 실행 파일/);
});

test('rejects an empty, unexpected or changed review test executable set', async t => {
  const { reviewNextestPlan, runReviewNextest } = await import('../with-test-cli.mjs');
  const { folder, args, metadata } = testInventory(t);
  const run = (meta, command = () => assert.fail('must not run')) =>
    runReviewNextest(reviewNextestPlan(args), fs.mkdtempSync(path.join(folder, 'run-')),
      command, () => JSON.stringify(meta));
  assert.throws(() => run({ ...metadata, 'rust-binaries': {} }), /실행 파일이 없습니다/);
  const bad = structuredClone(metadata);
  bad['rust-binaries'].suite0['binary-id'] = 'wrong';
  assert.throws(() => run(bad), /잘못된 nextest/);
  bad['rust-binaries'].suite0 = { 'binary-id': 'suite0', 'binary-path': __filename };
  assert.throws(() => run(bad), /잘못된 nextest/);
  assert.equal(run(metadata, () => 100), 100);
  assert.throws(() => run(metadata, command => {
    const pinned = JSON.parse(fs.readFileSync(command.at(-1)));
    fs.appendFileSync(pinned['rust-binaries'].suite2['binary-path'], 'changed');
    return 0;
  }), /검토 사본이 바뀌었습니다/);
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

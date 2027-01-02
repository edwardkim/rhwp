#!/usr/bin/env node
// 통합 시험 한 번에 필요한 CLI를 한 번만 빌드한다. cargo nextest의 --profile은
// nextest 설정 이름이고, Cargo의 빌드 프로필은 --cargo-profile이다.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const bins = ['rhwp', 'rhwp-q', 'rhwp-agent'];
const filename = name => name + (process.platform === 'win32' ? '.exe' : '');

function option(args, flag) {
  const i = args.indexOf(flag);
  return i >= 0 ? args[i + 1] : args.find(arg => arg.startsWith(flag + '='))?.slice(flag.length + 1);
}

export function buildArgs(args) {
  const end = args.indexOf('--');
  const flags = end < 0 ? args : args.slice(0, end);
  const profile = option(flags, flags[0] === 'nextest' ? '--cargo-profile' : '--profile');
  const result = ['--profile', profile || (flags.includes('--release') ? 'release' : 'dev')];
  for (const flag of ['--target-dir', '--target']) {
    const value = option(flags, flag);
    if (value) result.push(flag, value);
  }
  for (const [i, arg] of flags.entries()) {
    if (arg === '--features' || arg === '-F') result.push('--features', flags[i + 1]);
    if (arg.startsWith('--features=')) result.push('--features', arg.slice('--features='.length));
  }
  if (flags.includes('--no-default-features')) result.push('--no-default-features');
  return result;
}

function cargo(args) {
  const result = spawnSync('cargo', args, {
    cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'], maxBuffer: 64 * 1024 * 1024,
  });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`cargo ${args[0]} 실패 (${result.status})`);
  return result.stdout;
}

export function selectBinaries(messages, pkg, directory) {
  const paths = {};
  for (const item of messages) {
    if (item.reason !== 'compiler-artifact' || item.package_id !== pkg.id
        || !item.target.kind.includes('bin') || !bins.includes(item.target.name)) continue;
    const name = item.target.name;
    if (Object.hasOwn(paths, name)) throw new Error(`중복 실행 파일: ${name}`);
    const expected = path.join(directory, filename(name));
    if (!item.executable || path.resolve(item.executable) !== expected
        || !pkg.targets.some(t => t.name === name && t.src_path === item.target.src_path && t.kind.includes('bin'))
        || item.profile.test || !fs.lstatSync(expected).isFile()) {
      throw new Error(`잘못된 실행 파일: ${name}`);
    }
    fs.accessSync(expected, fs.constants.X_OK);
    paths[name] = expected;
  }
  for (const name of bins) {
    if (!paths[name]) throw new Error(`실행 파일 없음: ${name}`);
  }
  return paths;
}

// 같은 target에서 bin만 따로 빌드하면 통합 검사의 dev-dependency와 기능 집합이
// 달라져 rhwp의 cdylib와 rlib를 매번 두 번 컴파일한다. 선택된 대상 하나를
// 함께 빌드해 Cargo의 기능 해석을 일치시킨다. 실행 목록은 원래 명령이 결정한다.
export function buildTargets(args, cliPackage) {
  const flags = args.includes('--') ? args.slice(0, args.indexOf('--')) : args;
  const targets = ['-p', cliPackage, '--bins'];
  const selected = option(flags, '--test') || (flags.includes('--tests') && 'cli_exit_codes');
  if (selected) {
    if (cliPackage !== 'rhwp') targets.push('-p', 'rhwp');
    targets.push('--test', selected);
  }
  return targets;
}

export function buildBinaries(args) {
  const flags = buildArgs(args);
  const metadata = JSON.parse(cargo(['metadata', '--format-version', '1', '--no-deps', '--locked']));
  const pkg = metadata.packages.find(p => p.name === 'rhwp-cli');
  if (!pkg) throw new Error('rhwp-cli 패키지가 없습니다');
  const profile = option(flags, '--profile');
  const directory = path.resolve(root, option(flags, '--target-dir') || metadata.target_directory,
    option(flags, '--target') || process.env.CARGO_BUILD_TARGET || '',
    profile === 'dev' ? 'debug' : profile);
  const output = cargo(['build', '--locked', ...buildTargets(args, pkg.name), ...flags, '--message-format=json-render-diagnostics']);
  return selectBinaries(output.trim().split('\n').map(line => JSON.parse(line)), pkg, directory);
}

// nextest는 별도 패키지의 bin을 루트 테스트 아카이브에 넣지 않는다.
// 이동 시 같은 이름의 이전 실행 파일이 섞이지 않도록 아카이브와 세 파일의 해시를 함께 검사한다.
function digest(file) {
  const hash = createHash('sha256');
  const fd = fs.openSync(file, 'r');
  const buffer = Buffer.alloc(1024 * 1024);
  try {
    for (let n; (n = fs.readSync(fd, buffer)) > 0;) hash.update(buffer.subarray(0, n));
  } finally {
    fs.closeSync(fd);
  }
  return hash.digest('hex');
}

function binaryIdentity(file) {
  const stat = fs.lstatSync(file, { bigint: true });
  if (!stat.isFile()) throw new Error(`잘못된 실행 파일: ${file}`);
  return [stat.dev, stat.ino, stat.size, stat.mtimeNs, stat.ctimeNs].join(':');
}

// On macOS, Node can silently fall back to a byte copy for COPYFILE_FICLONE.
// The system cp can request a copy-on-write clone on the same volume.
function copyReviewExecutable(source, destination) {
  if (process.platform === 'darwin') {
    if (fs.lstatSync(destination, { throwIfNoEntry: false })) {
      throw new Error(`이미 존재하는 검토용 경로: ${destination}`);
    }
    const copy = spawnSync('/bin/cp', ['-c', '-n', path.resolve(source), path.resolve(destination)]);
    if (!copy.error && copy.status === 0) return;
  }
  // EXCL also rejects partial files left by an interrupted cp.
  fs.copyFileSync(source, destination, fs.constants.COPYFILE_EXCL | fs.constants.COPYFILE_FICLONE);
}

// 대기열을 거치지 않은 다른 checkout의 cargo install도 공용 bin을 교체할 수 있다.
// 한 번의 검토에만 쓰는 독립 실행 파일을 준비하고 테스트 뒤에도 내용을 대조한다.
export function withReviewBinaries(paths, execute, parent = path.join(root, 'output', 'pr-review')) {
  fs.mkdirSync(parent, { recursive: true });
  const dir = fs.mkdtempSync(path.join(parent, '.review-cli-'));
  try {
    const originals = bins.map(name => [name, binaryIdentity(paths[name])]);
    const pinned = {};
    const hashes = {};
    for (const name of bins) {
      const file = path.join(dir, filename(name));
      hashes[name] = digest(paths[name]);
      copyReviewExecutable(paths[name], file);
      pinned[name] = file;
    }
    function verify() {
      for (const name of bins) {
        const stat = fs.lstatSync(pinned[name]);
        if (!stat.isFile() || stat.nlink !== 1 || digest(pinned[name]) !== hashes[name]) {
          throw new Error(`검토용 실행 파일이 바뀌었습니다: ${name}`);
        }
        fs.accessSync(pinned[name], fs.constants.X_OK);
      }
    }
    for (const [name, expected] of originals) {
      if (binaryIdentity(paths[name]) !== expected) throw new Error(`복사 중 실행 파일이 바뀌었습니다: ${name}`);
    }
    verify();
    const code = execute(pinned);
    if (code === 0) verify();
    return code;
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

export function saveBundle(archive, paths) {
  const dir = archive + '.cli';
  fs.mkdirSync(dir);
  const hashes = { archive: digest(archive) };
  for (const name of bins) {
    fs.copyFileSync(paths[name], path.join(dir, filename(name)));
    hashes[name] = digest(paths[name]);
  }
  fs.writeFileSync(path.join(dir, 'sha256.json'), JSON.stringify(hashes) + '\n');
}

export function loadBundle(archive) {
  const dir = path.resolve(archive + '.cli');
  const hashes = JSON.parse(fs.readFileSync(path.join(dir, 'sha256.json'), 'utf8'));
  if (digest(archive) !== hashes.archive) throw new Error('nextest 아카이브 불일치');
  return Object.fromEntries(bins.map(name => {
    const file = path.join(dir, filename(name));
    if (!fs.lstatSync(file).isFile() || digest(file) !== hashes[name]) throw new Error(`실행 파일 불일치: ${name}`);
    fs.accessSync(file, fs.constants.X_OK);
    return [name, file];
  }));
}

// Cargo releases its build lock before nextest finishes. Pin the test binaries as
// well as the CLI, since another checkout can overwrite target/*/deps mid-run.
export function reviewNextestPlan(args) {
  const end = args.indexOf('--');
  const options = end === -1 ? args : args.slice(0, end);
  if (options[0] !== 'nextest' || options[1] !== 'run' ||
      !options.includes('--locked') || !options.includes('--tests') ||
      ['--archive-file', '--cargo-metadata', '--binaries-metadata'].some(key => option(options, key))) {
    return null;
  }
  // --binaries-metadata conflicts with Cargo build flags. Apply them to nextest's
  // own build step, leaving selection filters and scheduling to the original run.
  const build = ['nextest', 'list', '--list-type', 'binaries-only', '--message-format', 'json'];
  const workspace = ['metadata', '--format-version', '1'];
  const run = ['nextest', 'run'];
  const common = new Set(['--locked', '--offline', '--frozen', '--no-default-features', '--all-features',
    '--features', '-F', '--manifest-path', '--config']);
  const switches = new Set(['--tests', '--workspace', '--all', '--release', '-r', '--lib', '--bins',
    '--all-targets', '--examples', '--benches', '--ignore-rust-version']);
  const params = new Set(['--cargo-profile', '--target-dir', '--target', '--build-jobs', '--example',
    '--manifest-path', '--package', '-p', '--exclude', '--features', '-F', '--test', '--bin', '--bench', '--config']);
  for (let i = 2; i < options.length; i++) {
    const arg = options[i];
    const flag = /^-[pF].+/.test(arg) ? arg.slice(0, 2) : arg.split('=', 1)[0];
    if (!params.has(flag) && !switches.has(flag) && !common.has(flag)) {
      run.push(arg);
      continue;
    }
    const part = [arg];
    if (params.has(flag) && arg === flag) {
      if (++i === options.length) throw new Error(`${arg} 값이 없습니다.`);
      part.push(options[i]);
    }
    build.push(...part);
    if (common.has(flag)) workspace.push(...part);
  }
  return { build, workspace, run, trailing: args.slice(options.length) };
}

export function runReviewNextest(plan, dir, execute, prepare = cargo) {
  const workspace = path.join(dir, 'workspace.json');
  fs.writeFileSync(workspace, prepare(plan.workspace), { flag: 'wx' });
  const metadata = JSON.parse(prepare(plan.build));
  const target = fs.realpathSync(metadata['rust-build-meta']['target-directory']);
  const requested = option(plan.build, '--target-dir') || process.env.CARGO_TARGET_DIR;
  if (requested && fs.realpathSync(path.resolve(root, requested)) !== target) {
    throw new Error('nextest의 빌드 경로가 검토 대상과 다릅니다.');
  }
  const sources = Object.entries(metadata['rust-binaries']).map(([id, record]) => {
    const source = record['binary-path'];
    const relative = path.relative(target, fs.realpathSync(source));
    if (record['binary-id'] !== id || path.isAbsolute(relative) || relative.split(path.sep)[0] === '..') {
      throw new Error(`잘못된 nextest 실행 파일: ${id}`);
    }
    return { record, source, original: binaryIdentity(source) };
  });
  if (!sources.length) throw new Error('nextest 실행 파일이 없습니다.');
  const folder = path.join(dir, 'tests');
  fs.mkdirSync(folder);
  // Keep one independent copy per target and binary ID, never a test result.
  // Take it into the new command directory so a later invocation cannot replace
  // a running executable. A failed run never returns its copies to the cache.
  const cache = path.join(path.dirname(dir), '.review-nextest.noindex');
  fs.mkdirSync(cache, { recursive: true, mode: 0o700 });
  if (!fs.lstatSync(cache).isDirectory()) throw new Error(`잘못된 nextest 보관 경로: ${cache}`);
  const pinned = new Map();
  const copies = new Map();
  let reused = 0;
  for (const { record, source } of sources) {
    const file = path.join(folder, path.basename(source));
    if (fs.existsSync(file)) throw new Error(`중복 nextest 실행 파일: ${file}`);
    const key = createHash('sha256').update(JSON.stringify([target, record['binary-id']])).digest('hex');
    const saved = path.join(cache, key);
    fs.accessSync(source, fs.constants.X_OK);
    const expected = digest(source);
    const previous = fs.lstatSync(saved, { throwIfNoEntry: false });
    if (previous) {
      if (!previous.isFile() || previous.nlink !== 1) throw new Error(`잘못된 nextest 보관 파일: ${saved}`);
      fs.renameSync(saved, file);
    }
    let identity = previous && binaryIdentity(file);
    if (previous && digest(file) === expected) {
      reused++;
    } else {
      if (previous) fs.unlinkSync(file);
      copyReviewExecutable(source, file);
      identity = binaryIdentity(file);
      if (digest(file) !== expected) throw new Error(`nextest 실행 파일 복사 불일치: ${source}`);
    }
    if (fs.lstatSync(file).nlink !== 1) throw new Error(`독립된 nextest 사본이 아닙니다: ${file}`);
    fs.accessSync(file, fs.constants.X_OK);
    pinned.set(file, identity);
    copies.set(file, saved);
    record['binary-path'] = file;
  }
  for (const { source, original } of sources) {
    if (binaryIdentity(source) !== original) throw new Error(`복사 중 실행 파일이 바뀌었습니다: ${source}`);
  }
  const manifest = path.join(dir, 'binaries.json');
  fs.writeFileSync(manifest, JSON.stringify(metadata), { flag: 'wx' });
  pinned.set(workspace, binaryIdentity(workspace));
  pinned.set(manifest, binaryIdentity(manifest));
  process.stderr.write(`[Review] nextest 실행 파일 ${sources.length}개 고정 (동일 사본 ${reused}개)\n`);
  const code = execute([...plan.run, '--cargo-metadata', workspace, '--binaries-metadata', manifest, ...plan.trailing]);
  if (code === 0) {
    for (const [file, identity] of pinned) {
      if (binaryIdentity(file) !== identity) throw new Error(`nextest 검토 사본이 바뀌었습니다: ${file}`);
    }
    for (const [file, saved] of copies) fs.renameSync(file, saved);
  }
  return code;
}

export function runWithCli(args) {
  const options = args.includes('--') ? args.slice(0, args.indexOf('--')) : args;
  const archive = args[0] === 'nextest' && option(options, '--archive-file');
  const packing = args[0] === 'nextest' && args[1] === 'archive';
  if (packing && !archive) throw new Error('nextest archive에는 --archive-file이 필요합니다');
  if (packing && fs.existsSync(archive + '.cli')) {
    throw new Error(`기존 실행 파일 묶음이 있습니다: ${archive}.cli`);
  }
  const paths = archive && !packing ? loadBundle(archive) : buildBinaries(args);
  const review = process.env.RHWP_REVIEW_GUARD_ACTIVE === '1' && !packing;
  const plan = review && reviewNextestPlan(args);
  const execute = binaries => {
    const run = command => {
      const result = spawnSync('cargo', command, {
        cwd: root, stdio: 'inherit', env: { ...process.env, RHWP_TEST_CLI: JSON.stringify(binaries) },
      });
      if (result.error) throw result.error;
      if (packing && result.status === 0) saveBundle(archive, binaries);
      return result.status ?? 1;
    };
    return plan ? runReviewNextest(plan, path.dirname(binaries.rhwp), run) : run(args);
  };
  return review ? withReviewBinaries(paths, execute) : execute(paths);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [cmd, ...args] = process.argv.slice(2);
  if (cmd !== 'cargo' || !['test', 'nextest'].includes(args[0])) {
    throw new Error('사용법: node scripts/with-test-cli.mjs cargo [test | nextest run | nextest archive] ...');
  }
  process.exitCode = runWithCli(args);
}

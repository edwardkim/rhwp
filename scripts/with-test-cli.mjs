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
  const pkg = metadata.packages.find(p => p.name === 'rhwp-cli')
    ?? metadata.packages.find(p => p.name === 'rhwp');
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

export function runWithCli(args) {
  const options = args.includes('--') ? args.slice(0, args.indexOf('--')) : args;
  const archive = args[0] === 'nextest' && option(options, '--archive-file');
  const packing = args[0] === 'nextest' && args[1] === 'archive';
  if (packing && !archive) throw new Error('nextest archive에는 --archive-file이 필요합니다');
  if (packing && fs.existsSync(archive + '.cli')) {
    throw new Error(`기존 실행 파일 묶음이 있습니다: ${archive}.cli`);
  }
  const paths = archive && !packing ? loadBundle(archive) : buildBinaries(args);
  const result = spawnSync('cargo', args, {
    cwd: root, stdio: 'inherit', env: { ...process.env, RHWP_TEST_CLI: JSON.stringify(paths) },
  });
  if (result.error) throw result.error;
  if (packing && result.status === 0) saveBundle(archive, paths);
  return result.status ?? 1;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [cmd, ...args] = process.argv.slice(2);
  if (cmd !== 'cargo' || !['test', 'nextest'].includes(args[0])) {
    throw new Error('사용법: node scripts/with-test-cli.mjs cargo [test | nextest run | nextest archive] ...');
  }
  process.exitCode = runWithCli(args);
}

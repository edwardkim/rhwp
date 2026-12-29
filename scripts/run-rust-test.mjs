#!/usr/bin/env node

import { spawnSync } from 'node:child_process';
import { lstatSync } from 'node:fs';
import { stripVTControlCharacters } from 'node:util';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { buildBinaries, runWithCli } from './with-test-cli.mjs';
import {
  buildCaseIndex,
  deriveManifest,
  ROOT,
} from './rust-test-suite-manifest.mjs';

const SCRIPT_PATH = fileURLToPath(import.meta.url);
const CASE_NAME = /^[a-z][a-z0-9_]*$/;

export function resolveCasePlans(caseNames, root = ROOT) {
  if (!caseNames.length || new Set(caseNames).size !== caseNames.length) {
    throw new Error('중복 없는 Rust test case 목록이 필요합니다.');
  }
  for (const name of caseNames) {
    if (!CASE_NAME.test(name)) throw new Error(`잘못된 Rust test case 이름: ${name}`);
  }
  const manifest = deriveManifest(root);
  const index = buildCaseIndex(manifest);
  return caseNames.map(caseName => {
    const target = index.get(caseName);
    if (!target) throw new Error(`suite manifest에서 case를 찾을 수 없습니다: ${caseName}`);
    return { caseName, target, grouped: Object.hasOwn(manifest.suites, target) };
  });
}

export function resolveCasePlan(caseName, root = ROOT) {
  return resolveCasePlans([caseName], root)[0];
}

export function resolveCase(caseName, root = ROOT) {
  return resolveCasePlan(caseName, root).target;
}

export function nextestArguments(plan, extraArguments = []) {
  const locked = extraArguments.includes('--locked') ? [] : ['--locked'];
  const arguments_ = ['nextest', 'run', ...locked, '--test', plan.target];
  if (plan.grouped) {
    arguments_.push('-E', `test(/(^|::)${plan.caseName}::/)`);
  }
  return [...arguments_, ...extraArguments];
}

export function cargoTestArguments(plan, extraArguments = []) {
  const locked = extraArguments.includes('--locked') ? [] : ['--locked'];
  const arguments_ = ['test', ...locked, ...extraArguments, '--test', plan.target];
  if (plan.grouped) {
    arguments_.push(`${plan.caseName}::`);
  }
  return arguments_;
}

// 대기열 밖에서 실행한 Cargo가 공용 target의 CLI를 바꾸면 결과를 채택하지 않는다.
function binaryIdentity(file) {
  const stat = lstatSync(file, { bigint: true });
  if (!stat.isFile()) throw new Error(`잘못된 실행 파일: ${file}`);
  return [stat.dev, stat.ino, stat.size, stat.mtimeNs, stat.ctimeNs].join(':');
}

// 같은 작업 사본과 옵션에서 CLI 준비만 공유한다. 모듈마다 원래 cargo test 필터를 실행한다.
export function runReviewBatch(plans, extraArguments, prepare = buildBinaries, run = spawnSync) {
  if (process.env.RHWP_REVIEW_GUARD_ACTIVE !== '1') {
    throw new Error('--review-batch는 scripts/review_guard.py로 실행하세요.');
  }
  const commands = plans.map(plan => cargoTestArguments(plan, extraArguments));
  const paths = prepare(commands[0]);
  const identities = Object.values(paths).map(file => [file, binaryIdentity(file)]);
  const env = { ...process.env, RHWP_TEST_CLI: JSON.stringify(paths) };
  for (const [i, args] of commands.entries()) {
    const { caseName, target } = plans[i];
    process.stdout.write(`[RustTestSuite] ${caseName} -> ${target}\n`);
    const result = run('cargo', args, {
      cwd: ROOT, env, stdio: ['inherit', 'pipe', 'inherit'], maxBuffer: 64 * 1024 * 1024,
    });
    if (result.stdout) process.stdout.write(result.stdout);
    if (result.error) throw result.error;
    if (result.status !== 0) return result.status ?? 1;
    for (const [file, expected] of identities) {
      if (binaryIdentity(file) !== expected) throw new Error(`검사 중 실행 파일이 바뀌었습니다: ${file}`);
    }
    const output = stripVTControlCharacters(result.stdout.toString('utf8'));
    const summaries = output.split(/\r?\n/).filter(line => line.startsWith('test result:'));
    const passed = /^test result: ok\. (\d+) passed; 0 failed;/.exec(summaries[0]);
    if (summaries.length !== 1 || !passed || Number(passed[1]) === 0) {
      throw new Error(`${caseName}의 실행 건수를 확인할 수 없습니다.`);
    }
  }
  return 0;
}

function usage() {
  return (
    '사용법: node scripts/run-rust-test.mjs [--print] [--cargo-test] <case> ' +
    '[-- <cargo 인자>]\n' +
    '로컬 묶음: --cargo-test --review-batch <case>... -- --profile release-test [--features native-skia]\n'
  );
}

if (process.argv[1] && path.resolve(process.argv[1]) === SCRIPT_PATH) {
  try {
    const arguments_ = process.argv.slice(2);
    let printOnly = false;
    let cargoTest = false;
    while (arguments_[0] === '--print' || arguments_[0] === '--cargo-test') {
      const option = arguments_.shift();
      printOnly ||= option === '--print';
      cargoTest ||= option === '--cargo-test';
    }

    if (cargoTest && !printOnly && arguments_[0] === '--review-batch') {
      const end = arguments_.indexOf('--');
      if (end < 2) throw new Error(usage().trim());
      const plans = resolveCasePlans(arguments_.slice(1, end));
      process.exitCode = runReviewBatch(plans, arguments_.slice(end + 1));
    } else {
      const caseName = arguments_.shift();
      if (!caseName) {
        throw new Error(usage().trim());
      }
      if (arguments_.length > 0 && arguments_[0] !== '--') {
        throw new Error(usage().trim());
      }
      if (arguments_[0] === '--') {
        arguments_.shift();
      }

      const plan = resolveCasePlan(caseName);
      const cargoArguments = cargoTest
        ? cargoTestArguments(plan, arguments_)
        : nextestArguments(plan, arguments_);
      process.stdout.write(
        `[RustTestSuite] ${caseName} -> ${plan.target}` +
          `${plan.grouped ? `::${caseName}` : ''}\n` +
          `[RustTestSuite] node scripts/with-test-cli.mjs cargo ${cargoArguments.join(' ')}\n`,
      );

      if (!printOnly) {
        process.exitCode = runWithCli(cargoArguments);
      }
    }
  } catch (error) {
    process.stderr.write(
      `[RustTestSuite] 오류: ${error instanceof Error ? error.message : String(error)}\n`,
    );
    process.exitCode = 1;
  }
}

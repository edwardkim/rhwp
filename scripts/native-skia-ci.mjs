import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import classifier from './ci-impact-classifier.cjs';
import { buildCaseIndex, deriveManifest } from './rust-test-suite-manifest.mjs';

export function nativePlan(files, manifest) {
  const index = buildCaseIndex(manifest);
  const plan = new Map();
  for (const file of files) {
    const name = path.basename(file, '.rs');
    const target = index.get(name);
    if (!target || plan.has(name)) throw new Error(`Missing or duplicate Native Skia module: ${file}`);
    plan.set(name, target);
  }
  if (!plan.size) throw new Error('No Native Skia modules');
  return plan;
}

export function buildArguments(profile, plan) {
  if (!['release', 'release-test'].includes(profile)) throw new Error(`Unknown profile: ${profile}`);
  // Deduplicate Cargo targets only. Each module still runs separately in ci.yml.
  const tests = [...new Set(plan.values())].flatMap((target) => ['--test', target]);
  return ['test', '--locked', '--profile', profile, '--features', 'native-skia',
    '--no-run', '--lib', ...tests];
}

export function verifyResults(log, plan) {
  const pending = new Map(plan);
  // --lib applies the skia filter to each workspace crate, including crates with no matches.
  let libraryPassed = false;
  let inLibrary = true;
  let current = null;
  for (const line of log.split(/\r?\n/)) {
    const start = /^\[RustTestSuite\] (\w+) -> (\w+)/.exec(line);
    if (start) {
      const [, name, target] = start;
      inLibrary = false;
      if (!libraryPassed || current || pending.get(name) !== target) throw new Error(`Unexpected Native Skia module: ${line}`);
      pending.delete(name);
      current = name;
    }
    if (line.startsWith('test result:')) {
      const result = /^test result: ok\. (\d+) passed; 0 failed;/.exec(line);
      if (inLibrary && result) {
        libraryPassed ||= Number(result[1]) > 0;
        continue;
      }
      if (!current || !result || Number(result[1]) === 0) {
        throw new Error(`Invalid Native Skia result for ${current}: ${line}`);
      }
      current = null;
    }
  }
  if (current || pending.size) {
    throw new Error(`Missing Native Skia results: ${[current, ...pending.keys()].filter(Boolean).join(', ')}`);
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [, , command, value] = process.argv;
  const plan = nativePlan(classifier.nativeSkiaTests, deriveManifest());
  if (command === 'build') {
    const result = spawnSync('cargo', buildArguments(value, plan), { stdio: 'inherit' });
    if (result.error) throw result.error;
    process.exitCode = result.status ?? 1;
  } else if (command === 'verify') {
    verifyResults(readFileSync(value, 'utf8'), plan);
  } else {
    throw new Error('Expected build <profile> or verify <log>');
  }
}

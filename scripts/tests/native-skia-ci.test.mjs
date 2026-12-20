import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

import classifier from '../ci-impact-classifier.cjs';
import { buildArguments, nativePlan, verifyResults } from '../native-skia-ci.mjs';
import { deriveManifest } from '../rust-test-suite-manifest.mjs';

test('both profiles build exactly the original Cargo targets for all registered modules', () => {
  const plan = nativePlan(classifier.nativeSkiaTests, deriveManifest());
  const step = readFileSync('.github/workflows/ci.yml', 'utf8')
    .split('      - name: Native Skia tests\n')[1].split('      - name: ')[0];
  assert.match(step, /node scripts\/native-skia-ci.mjs build "\$TEST_PROFILE"/);
  assert.match(step, /esac \| tee "\$RUNNER_TEMP\/native-skia-results.log"/);
  assert.match(step, /node scripts\/native-skia-ci.mjs verify "\$RUNNER_TEMP\/native-skia-results.log"/);
  for (const profile of ['release', 'release-test']) {
    const flag = profile === 'release' ? '--release' : '--profile release-test';
    const modules = step.split('\n').filter(line => line.includes(flag))
      .flatMap(line => [...line.matchAll(/--cargo-test (\w+)/g)].map(m => m[1]));
    assert.deepEqual(modules.sort(), [...plan.keys()].sort());
    const args = buildArguments(profile, plan);
    assert.deepEqual(args.slice(0, 8), ['test', '--locked', '--profile', profile,
      '--features', 'native-skia', '--no-run', '--lib']);
    assert.deepEqual(args.slice(8), [...new Set(plan.values())].flatMap(t => ['--test', t]));
  }
});

test('new modules in an existing harness are counted independently', () => {
  const files = ['tests/cases/existing.rs', 'tests/cases/added.rs'];
  const manifest = { suites: { suite: files }, exceptions: [] };
  const plan = nativePlan(files, manifest);
  assert.throws(() => nativePlan([...files, files[0]], manifest));
  assert.throws(() => nativePlan(['tests/unknown.rs'], manifest));
  assert.throws(() => buildArguments('unknown', plan));
  const pass = 'test result: ok. 1 passed; 0 failed; 0 ignored;\n';
  const first = pass + '[RustTestSuite] existing -> suite::existing\n' + pass;
  const last = '[RustTestSuite] added -> suite::added\n' + pass;
  verifyResults(first + last, plan);
  const filtered = pass.replace('1 passed', '0 passed');
  verifyResults(filtered + pass + filtered + first.slice(pass.length) + last, plan);
  assert.throws(() => verifyResults(filtered + first.slice(pass.length) + last, plan));
  for (const bad of [first, first + last + last, first + last.replace('1 passed', '0 passed'),
    first + last.replace('ok.', 'FAILED.'), first + last.replace('suite', 'wrong'),
    first + last.replace(pass, ''), first.replace(pass, '') + last]) {
    assert.throws(() => verifyResults(bad, plan));
  }
});

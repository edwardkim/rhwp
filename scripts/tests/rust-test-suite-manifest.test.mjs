import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  utimesSync,
  writeFileSync,
} from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

import {
  cargoTestArguments,
  nextestArguments,
  resolveCase,
  resolveCasePlan,
  resolveCasePlans,
  runReviewBatch,
} from '../run-rust-test.mjs';
import {
  assignSources,
  deriveManifest,
  generateArtifacts,
  loadManifest,
  prepareManifest,
  renderCargoTestBlock,
  renderHarness,
  validateAddedSourcePlacement,
  validateDerivedArtifactChanges,
  validateSourcePlacementAgainstBase,
  validateRepository,
} from '../rust-test-suite-manifest.mjs';

const ROOT = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  '../..',
);

function runGit(root, args) {
  execFileSync('git', args, { cwd: root, stdio: 'pipe' });
}

function writeRepositoryFixture(root) {
  const manifest = {
    version: 2,
    minimumNextestCases: 1,
    sharding: {
      suitePrefix: 'regression_suite_',
      suiteCount: 1,
      testAttributeWeight: 4096,
      maximumIntegrationTargets: 1,
    },
    nextestPriorities: [],
    sourceRoots: [{ path: 'tests/cases', recursive: true }],
    exceptions: [],
    suites: {
      regression_suite_001: ['tests/cases/existing.rs'],
    },
  };
  const policy = { ...manifest };
  delete policy.suites;
  mkdirSync(path.join(root, 'tests', 'cases'), { recursive: true });
  mkdirSync(path.join(root, 'tests', 'generated'), { recursive: true });
  mkdirSync(path.join(root, 'tests', 'suites'), { recursive: true });
  writeFileSync(
    path.join(root, 'tests', 'cases', 'existing.rs'),
    '#[test]\nfn existing_case() {}\n',
  );
  writeFileSync(
    path.join(root, 'tests', 'suites', 'manifest.json'),
    `${JSON.stringify(manifest, null, 2)}\n`,
  );
  writeFileSync(
    path.join(root, 'tests', 'suites', 'suite-policy.json'),
    `${JSON.stringify(policy, null, 2)}\n`,
  );
  writeFileSync(
    path.join(root, 'tests', 'generated', 'regression_suite_001.rs'),
    renderHarness('regression_suite_001', manifest.suites.regression_suite_001),
  );
  writeFileSync(
    path.join(root, 'Cargo.toml'),
    [
      '[package]',
      'name = "suite-fixture"',
      'version = "0.0.0"',
      'edition = "2021"',
      'autotests = false',
      '',
      renderCargoTestBlock(manifest),
      '',
    ].join('\n'),
  );
  runGit(root, ['init', '--quiet']);
  runGit(root, ['config', 'user.email', 'tests@example.invalid']);
  runGit(root, ['config', 'user.name', 'Rust suite test']);
  runGit(root, ['add', '.']);
  runGit(root, ['commit', '--quiet', '-m', 'base']);
  return manifest;
}

function prepareSuiteFixture(root) {
  const manifest = prepareManifest(loadManifest(root), root, { report: false });
  generateArtifacts(manifest, root);
  const result = validateRepository(root);
  assert.deepEqual(result.errors, []);
  return result;
}

test('같은 suite를 다시 준비해도 파생 파일의 수정 시각과 바이트를 유지한다', t => {
  const root = mkdtempSync(path.join(os.tmpdir(), 'rhwp-suite-repeat-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  writeRepositoryFixture(root);
  prepareSuiteFixture(root);
  const paths = [
    path.join(root, 'tests/generated/regression_suite_001.rs'),
    path.join(root, 'tests/suites/manifest.json'),
    path.join(root, 'Cargo.toml'),
  ];
  for (const p of paths) utimesSync(p, 1000000000, 1000000000);
  const snapshot = () => paths.map(p => [statSync(p, { bigint: true }).mtimeNs, readFileSync(p)]);
  const first = snapshot();
  assert.equal(prepareSuiteFixture(root).sourceCount, 1);
  assert.deepEqual(snapshot(), first);
});

test('파생 파일 갱신은 오염과 누락을 복구하고 추가·삭제한 source를 반영한다', t => {
  const root = mkdtempSync(path.join(os.tmpdir(), 'rhwp-suite-refresh-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  writeRepositoryFixture(root);
  prepareSuiteFixture(root);
  const harness = path.join(root, 'tests/generated/regression_suite_001.rs');
  const manifest = path.join(root, 'tests/suites/manifest.json');
  const original = [readFileSync(harness), readFileSync(manifest)];
  const stale = path.join(root, 'tests/generated/regression_suite_999.rs');
  writeFileSync(stale, 'obsolete');
  const broken = Buffer.from(original[0]);
  broken[0] ^= 1;
  writeFileSync(harness, broken);
  rmSync(manifest);
  prepareSuiteFixture(root);
  assert.deepEqual([readFileSync(harness), readFileSync(manifest)], original);
  assert.throws(() => readFileSync(stale), /ENOENT/);

  const added = path.join(root, 'tests/cases/added.rs');
  writeFileSync(added, '#[test]\nfn added() {}\n');
  assert.equal(prepareSuiteFixture(root).sourceCount, 2);
  assert.match(readFileSync(harness, 'utf8'), /mod added;/);
  assert.match(readFileSync(manifest, 'utf8'), /added\.rs/);
  rmSync(added);
  rmSync(harness);
  writeFileSync(manifest, 'invalid');
  assert.equal(prepareSuiteFixture(root).sourceCount, 1);
  assert.deepEqual([readFileSync(harness), readFileSync(manifest)], original);
});

test('Cargo CRLF 블록은 허용하지만 실제 target drift는 거절한다', () => {
  const root = mkdtempSync(path.join(os.tmpdir(), 'rhwp-cargo-crlf-'));
  try {
    writeRepositoryFixture(root);
    const cargoPath = path.join(root, 'Cargo.toml');
    const original = readFileSync(cargoPath, 'utf8');
    for (const eol of ['\n', '\r\n']) {
      const contents = original.replace(/\r?\n/g, eol);
      writeFileSync(cargoPath, contents);
      assert.deepEqual(validateRepository(root).errors, []);
      assert.equal(readFileSync(cargoPath, 'utf8'), contents, '검사는 파일을 쓰지 않는다');
      writeFileSync(cargoPath, contents.replace('name = "regression_suite_001"', 'name = "wrong_target"'));
      assert.ok(validateRepository(root).errors.some(
        (error) => error.includes('Cargo.toml generated test target block drift'),
      ));
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('Cargo checkout은 core.autocrlf=true여도 저장소 속성에 따라 LF를 유지한다', () => {
  const root = mkdtempSync(path.join(os.tmpdir(), 'rhwp-cargo-checkout-'));
  try {
    writeRepositoryFixture(root);
    writeFileSync(path.join(root, '.gitattributes'), readFileSync(path.join(ROOT, '.gitattributes')));
    runGit(root, ['add', '.gitattributes']);
    runGit(root, ['-c', 'core.autocrlf=true', 'checkout-index', '-f', '--', 'Cargo.toml']);
    assert.ok(!readFileSync(path.join(root, 'Cargo.toml'), 'utf8').includes('\r'));
    assert.deepEqual(validateRepository(root).errors, []);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('전체 integration source는 파생 산출물을 쓰지 않고 검증한다', () => {
  const policyPath = path.join(ROOT, 'tests', 'suites', 'suite-policy.json');
  const policyBefore = readFileSync(policyPath, 'utf8');
  const manifest = deriveManifest();
  const validation = validateRepository(ROOT, { derive: true });
  assert.deepEqual(validation.errors, []);
  assert.equal(readFileSync(policyPath, 'utf8'), policyBefore);
  assert.equal(validation.sourceCount, validation.caseModuleCount);
  assert.equal(validation.suiteCount, manifest.sharding.suiteCount);
  assert.equal(
    validation.integrationTargetCount,
    validation.suiteCount + validation.exceptionCount,
  );
  assert.ok(
    validation.integrationTargetCount <= manifest.sharding.maximumIntegrationTargets,
  );
  assert.equal(validation.minimumNextestCases, manifest.minimumNextestCases);
});

test('일반 case는 weighted suite로 해석한다', () => {
  const root = mkdtempSync(path.join(os.tmpdir(), 'rhwp-suite-resolver-'));
  try {
    writeRepositoryFixture(root);
    const target = resolveCase('existing', root);
    assert.match(target, /^regression_suite_\d{3}$/);
    const plan = resolveCasePlan('existing', root);
    assert.equal(plan.grouped, true);
    assert.match(nextestArguments(plan).join(' '), /existing::/);
    assert.match(cargoTestArguments(plan).at(-1), /existing::/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('경로 의존 case는 기존 target 이름을 유지한다', () => {
  const plan = resolveCasePlan('issue_4100_chart_data_edit');
  assert.deepEqual(plan, {
    caseName: 'issue_4100_chart_data_edit',
    target: 'issue_4100_chart_data_edit',
    grouped: false,
  });
  assert.equal(nextestArguments(plan).includes('-E'), false);
});

test('명시적으로 허용한 CLI module blocker는 generated suite에 배정한다', () => {
  for (const caseName of ['cli_json_contract', 'cli_catalog_contract']) {
    const plan = resolveCasePlan(caseName);
    assert.equal(plan.grouped, true, caseName);
    assert.match(plan.target, /^regression_suite_\d{3}$/);
  }
});

test('Native Skia 함수 게이트 case는 generated suite에서 feature별로 실행한다', () => {
  const plan = resolveCasePlan('issue_2225_missing_picture_placeholder');
  assert.equal(plan.grouped, true);
  assert.match(plan.target, /^regression_suite_\d{3}$/);
  assert.match(
    nextestArguments(plan).join(' '),
    /issue_2225_missing_picture_placeholder::/,
  );
});

test('#6308 전역 카운터·벽시계 테스트는 generated suite가 아니라 독립 target이다', () => {
  for (const caseName of [
    'issue_2833_hml_adapter_row_sizes',
    'issue_4126_cursor_rect_empty_para_pages',
    'issue_4128_cell_cursor_page_narrowing',
    'issue_4179_cursor_rect_text_host_para_pages',
  ]) {
    const plan = resolveCasePlan(caseName);
    assert.equal(plan.grouped, false, caseName);
    assert.equal(plan.target, caseName, caseName);
    const exception = loadManifest().exceptions.find(
      (entry) => entry.target === caseName,
    );
    assert.equal(exception?.manual, true, caseName);
    assert.deepEqual(exception?.reasons, ['manual_isolation'], caseName);
  }
});

test('CI slow archive case는 독립 target과 nextest 우선순위를 함께 유지한다', () => {
  const manifest = loadManifest();
  assert.deepEqual(manifest.nextestPriorities, [
    { case: 'overflow_cell_baseline', priority: 100 },
  ]);
  assert.equal(resolveCase('overflow_cell_baseline'), 'overflow_cell_baseline');
  const exception = manifest.exceptions.find(
    (entry) => entry.target === 'overflow_cell_baseline',
  );
  assert.deepEqual(exception, {
    target: 'overflow_cell_baseline',
    path: 'tests/overflow_cell_baseline.rs',
    manual: true,
    reasons: ['manual_isolation'],
  });
});

test('harness와 Cargo target 렌더링은 입력 순서와 무관하다', () => {
  const manifest = loadManifest();
  const [suite] = Object.keys(manifest.suites).sort();
  const sources = manifest.suites[suite];
  assert.equal(
    renderHarness(suite, [...sources].reverse()),
    renderHarness(suite, sources),
  );
  assert.match(renderCargoTestBlock(manifest), /\[\[test\]\]/);
});

test('공용 helper는 소비 검사가 함께 또는 따로 배정돼도 harness마다 한 번 공급한다', () => {
  const shadowConsumers = [
    'tests/cases/issue_8856_legacy_continuous_shadow.rs',
    'tests/cases/skia_native_glyph_replay.rs',
  ];
  for (const sources of [shadowConsumers, ...shadowConsumers.map((source) => [source])]) {
    const harness = renderHarness('regression_suite_001', sources);
    assert.equal((harness.match(/^mod legacy_shadow_fixture;$/gm) ?? []).length, 1);
    assert.match(harness, /#\[path = "\.\.\/common\/legacy_shadow_fixture\.rs"\]/);
    for (const source of sources) {
      const name = path.basename(source, '.rs');
      assert.ok(harness.includes(`mod ${name};`));
    }
  }
  const symbol = renderHarness('regression_suite_001', ['tests/cases/issue_8153_symbol_coverage.rs']);
  assert.match(symbol, /#\[path = "\.\.\/\.\.\/src\/renderer\/font_symbol_coverage\/bitmap\.rs"\]/);
  assert.equal((symbol.match(/^mod font_symbol_bitmap;$/gm) ?? []).length, 1);
  assert.doesNotMatch(symbol, /symbol_font_program/);
  for (const source of [
    'tests/cases/legacy_centered_bar_glyph_fit.rs',
    'tests/cases/issue_7733_legacy_bullet_program_order.rs',
    'tests/cases/issue_8153_symbol_fallback.rs',
    'tests/cases/skia_native_glyph_replay.rs',
    'tests/cases/unrelated.rs',
  ]) {
    const harness = renderHarness('regression_suite_001', [source]);
    assert.doesNotMatch(harness, /font_symbol_bitmap|symbol_font_program/);
  }
});

test('신규 source는 선택된 suite에 정확히 한 번만 배정한다', (t) => {
  const root = mkdtempSync(path.join(os.tmpdir(), 'rhwp-suite-assign-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(path.join(root, 'tests', 'suites'), { recursive: true });
  writeFileSync(path.join(root, 'tests', 'first.rs'), '#[test] fn first() {}');
  writeFileSync(path.join(root, 'tests', 'second.rs'), '#[test] fn second() {}');
  const manifest = {
    version: 2,
    minimumNextestCases: 1,
    sharding: {
      suitePrefix: 'regression_suite_',
      suiteCount: 2,
      testAttributeWeight: 4096,
      maximumIntegrationTargets: 2,
    },
    nextestPriorities: [],
    sourceRoots: [{ path: 'tests', recursive: false }],
    exceptions: [],
    suites: {
      regression_suite_001: [],
      regression_suite_002: [],
    },
  };
  assignSources(manifest, ['tests/first.rs', 'tests/second.rs'], root);
  const assigned = Object.values(manifest.suites).flat();
  assert.equal(assigned.filter((source) => source === 'tests/first.rs').length, 1);
  assert.equal(assigned.filter((source) => source === 'tests/second.rs').length, 1);
});

test('개별 testcase에서 합산한 source 시간으로 suite를 재배정한다', async (t) => {
  const {
    generateArtifacts,
    rebalanceManifest,
    validateManifest,
  } = await import('../rust-test-suite-manifest.mjs');
  const root = mkdtempSync(path.join(os.tmpdir(), 'rhwp-duration-rebalance-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(path.join(root, 'tests', 'cases'), { recursive: true });
  mkdirSync(path.join(root, 'tests', 'suites'), { recursive: true });
  writeFileSync(path.join(root, 'tests', 'cases', 'heavy.rs'), '#[test]\nfn heavy() {}\n');
  writeFileSync(path.join(root, 'tests', 'cases', 'light.rs'), '#[test]\nfn light() {}\n');
  const manifest = {
    sharding: {
      suitePrefix: 'regression_suite_',
      suiteCount: 2,
      testAttributeWeight: 1,
      maximumIntegrationTargets: 2,
    },
    minimumNextestCases: 1,
    nextestPriorities: [],
    sourceRoots: [{ path: 'tests/cases', recursive: false }],
    moduleIntegrationOverrides: [],
    exceptions: [],
    suites: {},
  };
  const rebalanced = rebalanceManifest(manifest, root, {
    durationPolicy: {
      fallbackSecondsPerTest: 60,
      cases: new Map([['heavy', 800], ['light', 5]]),
    },
  });
  assert.deepEqual(rebalanced.suites.regression_suite_001, ['tests/cases/heavy.rs']);
  assert.deepEqual(rebalanced.suites.regression_suite_002, ['tests/cases/light.rs']);
  generateArtifacts(rebalanced, root);
  assert.deepEqual(
    validateManifest(rebalanced, root, { checkCargo: false }).errors,
    [],
  );
});

test('PR base에 없던 integration source는 tests/cases 밖에서 거부한다', () => {
  const baseManifest = {
    exceptions: [{ path: 'tests/legacy.rs' }],
    suites: { regression_suite_001: ['tests/cases/existing.rs'] },
  };
  const errors = validateSourcePlacementAgainstBase(
    [
      'tests/legacy.rs',
      'tests/new_top_level.rs',
      'tests/cases/new_nested.rs',
    ],
    baseManifest,
  );
  assert.deepEqual(errors, [
    'PR base에 없는 신규 integration source는 tests/cases/ 아래에 두어야 합니다: tests/new_top_level.rs',
  ]);
});

test('PR base에서 새로 추가된 integration source만 tests/cases 경로를 강제한다', () => {
  const errors = validateAddedSourcePlacement(
    [
      'tests/new_top_level.rs',
      'tests/cases/new_nested.rs',
      'mydocs/working/task.md',
    ],
    ['tests/existing.rs', 'tests/new_top_level.rs', 'tests/cases/new_nested.rs'],
  );
  assert.deepEqual(errors, [
    'PR base에 없는 신규 integration source는 tests/cases/ 아래에 두어야 합니다: tests/new_top_level.rs',
  ]);
});

test('PR은 파생 suite 산출물과 Cargo generated target 블록을 커밋할 수 없다', () => {
  const baseCargoToml = [
    '# BEGIN RHWP GENERATED TEST TARGETS',
    '[[test]]',
    'name = "regression_suite_001"',
    '# END RHWP GENERATED TEST TARGETS',
  ].join('\n');
  const headCargoToml = [
    '# BEGIN RHWP GENERATED TEST TARGETS',
    '[[test]]',
    'name = "regression_suite_002"',
    '# END RHWP GENERATED TEST TARGETS',
  ].join('\n');
  const errors = validateDerivedArtifactChanges(
    [
      'tests/cases/issue_5177_derived_suite_policy.rs',
      'tests/generated/regression_suite_012.rs',
      'tests/suites/manifest.json',
    ],
    { baseCargoToml, headCargoToml },
  );
  assert.equal(errors.length, 3);
  assert.match(errors[0], /tests\/generated\/regression_suite_012\.rs/);
  assert.match(errors[1], /tests\/suites\/manifest\.json/);
  assert.match(errors[2], /Cargo\.toml/);
});

test('PR base 검사도 커밋된 manifest 산출물을 실제 Git diff에서 거부한다', (t) => {
  const root = mkdtempSync(path.join(os.tmpdir(), 'rhwp-suite-base-diff-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const manifest = writeRepositoryFixture(root);
  writeFileSync(
    path.join(root, 'tests', 'suites', 'manifest.json'),
    `${JSON.stringify(manifest, null, 4)}\n`,
  );
  runGit(root, ['add', 'tests/suites/manifest.json']);
  runGit(root, ['commit', '--quiet', '-m', 'commit derived manifest']);

  const validation = validateRepository(root, { baseRef: 'HEAD~1' });
  assert.ok(
    validation.errors.some((error) => /PR에는 파생 Rust test 산출물을 커밋하지 마세요/.test(error)),
    validation.errors.join('\n'),
  );
});

test('PR base 검사는 manifest와 맞지 않는 Cargo generated target registry를 거부한다', (t) => {
  const root = mkdtempSync(path.join(os.tmpdir(), 'rhwp-suite-base-cargo-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  writeRepositoryFixture(root);
  const cargoPath = path.join(root, 'Cargo.toml');
  writeFileSync(
    cargoPath,
    readFileSync(cargoPath, 'utf8').replace(
      'name = "regression_suite_001"',
      'name = "regression_suite_999"',
    ),
  );
  runGit(root, ['add', 'Cargo.toml']);
  runGit(root, ['commit', '--quiet', '-m', 'commit generated target']);

  const validation = validateRepository(root, { baseRef: 'HEAD~1' });
  assert.ok(
    validation.errors.some((error) => /Cargo\.toml generated test target block drift/.test(error)),
    validation.errors.join('\n'),
  );
});

test('CI가 삭제된 파생 산출물을 재생성해도 PR base 검사가 통과한다', (t) => {
  const root = mkdtempSync(path.join(os.tmpdir(), 'rhwp-suite-regenerated-output-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const manifest = writeRepositoryFixture(root);
  const generatedPath = path.join(
    root,
    'tests',
    'generated',
    'regression_suite_001.rs',
  );
  const manifestPath = path.join(root, 'tests', 'suites', 'manifest.json');

  runGit(root, ['rm', generatedPath, manifestPath]);
  runGit(root, ['commit', '--quiet', '-m', 'remove derived outputs']);

  // CI의 --prepare가 하는 일: HEAD에는 삭제로 남기되 작업 폴더에는 다시 생성한다.
  mkdirSync(path.dirname(generatedPath), { recursive: true });
  writeFileSync(generatedPath, renderHarness('regression_suite_001', manifest.suites.regression_suite_001));
  writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`);

  const validation = validateRepository(root, { baseRef: 'HEAD~1' });
  assert.deepEqual(validation.errors, []);
});

test('기여자 가이드는 원본-only 제출을 안내한다', () => {
  const guide = readFileSync(path.join(ROOT, 'CONTRIBUTING.md'), 'utf8');
  for (const expected of [/tests\/cases/, /PR review|CI/, /tests\/generated/]) {
    assert.match(guide, expected);
  }
});

test('검토·개발 가이드는 파생 suite 준비 경로를 안내한다', () => {
  const reviewGuides = [
    'mydocs/manual/pr_review/local_validation.md',
    'mydocs/manual/dev_environment_guide.md',
  ].map((relativePath) => readFileSync(path.join(ROOT, relativePath), 'utf8'));
  for (const guide of reviewGuides) {
    assert.match(guide, /tests\/cases/);
    assert.match(guide, /PR review|PR 검토|CI/);
    assert.match(guide, /rust-test-suite-manifest\.mjs --prepare/);
    assert.match(guide, /tests\/generated/);
  }
});

test('CI가 일반 PR base를 integration과 source unit 정책 검사에 전달한다', () => {
  const workflow = readFileSync(path.join(ROOT, '.github/workflows/ci.yml'), 'utf8');
  assert.match(
    workflow,
    /RHWP_TEST_POLICY_BASE_SHA: \$\{\{ github\.event\.pull_request\.base\.sha \|\| '' \}\}/,
  );
  assert.match(
    workflow,
    /policy_base_ref="\$RHWP_TEST_POLICY_BASE_SHA"/,
  );
  assert.match(
    workflow,
    /rust-test-suite-manifest\.mjs --prepare/,
  );
  assert.match(
    workflow,
    /rust-test-suite-manifest\.mjs --check "\$\{base_args\[@\]\}"/,
  );
  assert.match(
    workflow,
    /rust-unit-test-tiers\.mjs --check "\$\{base_args\[@\]\}"/,
  );
});

test('CI는 same-repository devel-to-main exact promotion에서만 head를 정책 기준으로 쓴다', () => {
  const workflow = readFileSync(path.join(ROOT, '.github/workflows/ci.yml'), 'utf8');
  for (const expected of [
    /RHWP_TEST_POLICY_BASE_BRANCH: \$\{\{ github\.event\.pull_request\.base\.ref \|\| '' \}\}/,
    /RHWP_TEST_POLICY_HEAD_SHA: \$\{\{ github\.event\.pull_request\.head\.sha \|\| '' \}\}/,
    /RHWP_TEST_POLICY_HEAD_BRANCH: \$\{\{ github\.event\.pull_request\.head\.ref \|\| '' \}\}/,
    /RHWP_TEST_POLICY_HEAD_REPOSITORY: \$\{\{ github\.event\.pull_request\.head\.repo\.full_name \|\| '' \}\}/,
    /RHWP_REPOSITORY: \$\{\{ github\.repository \}\}/,
    /"\$RHWP_TEST_POLICY_BASE_BRANCH" == "main"/,
    /"\$RHWP_TEST_POLICY_HEAD_BRANCH" == "devel"/,
    /"\$RHWP_TEST_POLICY_HEAD_REPOSITORY" == "\$RHWP_REPOSITORY"/,
    /git merge-base --is-ancestor/,
    /checkout_tree="\$\(git rev-parse 'HEAD\^\{tree\}'\)"/,
    /head_tree="\$\(git rev-parse "\$\{RHWP_TEST_POLICY_HEAD_SHA\}\^\{tree\}"\)"/,
    /if \[\[ "\$checkout_tree" != "\$head_tree" \]\]/,
    /policy_base_ref="\$RHWP_TEST_POLICY_HEAD_SHA"/,
  ]) {
    assert.match(workflow, expected);
  }
});

test('CI lint checkout은 PR base 3-way diff를 위해 전체 Git 계보를 가져온다', () => {
  const workflow = readFileSync(path.join(ROOT, '.github/workflows/ci.yml'), 'utf8');
  assert.match(
    workflow,
    /\n  lint:\n[\s\S]*?fetch-depth: 0\n/,
  );
  assert.doesNotMatch(
    workflow,
    /git fetch --no-tags --depth=1 origin "\$RHWP_TEST_POLICY_BASE_REF"/,
  );
});

test('로컬 묶음은 중복이나 누락된 모듈을 빌드 전에 거절한다', () => {
  assert.throws(() => resolveCasePlans([]), /목록/);
  assert.throws(() => resolveCasePlans(['a', 'a']), /중복/);
  assert.throws(() => resolveCasePlans(['../case']), /이름/);
  assert.throws(() => resolveCasePlans(['no_such_rhwp_test_case']), /찾을 수 없습니다/);
});

test('묶음은 CLI만 한 번 준비하고 기존 cargo test의 대상과 필터를 모두 유지한다', t => {
  const before = process.env.RHWP_REVIEW_GUARD_ACTIVE;
  t.after(() => {
    if (before === undefined) delete process.env.RHWP_REVIEW_GUARD_ACTIVE;
    else process.env.RHWP_REVIEW_GUARD_ACTIVE = before;
  });
  delete process.env.RHWP_REVIEW_GUARD_ACTIVE;
  const plans = [
    { target: 'regression_suite_001', caseName: 'issue_8160_all_pages', grouped: true },
    { target: 'cli_exit_codes', caseName: 'cli_exit_codes', grouped: false },
  ];
  const extra = ['--profile', 'release-test', '--features', 'native-skia'];
  const prepared = [];
  const executed = [];
  const dir = mkdtempSync(path.join(os.tmpdir(), 'rhwp-batch-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const cli = {};
  for (const name of ['rhwp', 'rhwp-q', 'rhwp-agent']) {
    cli[name] = path.join(dir, name);
    writeFileSync(cli[name], name, { mode: 0o755 });
  }
  const prepare = args => { prepared.push(args); return cli; };
  const batch = run => runReviewBatch(plans, extra, prepare, run, dir);
  const ok = { status: 0, stdout: Buffer.from('test result: ok. 1 passed; 0 failed; 0 ignored;\n') };
  let first;
  const run = (cmd, args, options) => {
    assert.equal(cmd, 'cargo');
    const pinned = JSON.parse(options.env.RHWP_TEST_CLI);
    assert.deepEqual(Object.keys(pinned), Object.keys(cli));
    if (!first) first = pinned;
    assert.deepEqual(pinned, first);
    // 다른 checkout에서 첫 모듈 실행 중 공용 CLI를 바꿔도 두 모듈 모두 기존 바이트를 사용한다.
    writeFileSync(cli.rhwp, 'replacement');
    for (const name of Object.keys(cli)) {
      assert.notEqual(pinned[name], cli[name]);
      assert.equal(readFileSync(pinned[name], 'utf8'), name);
    }
    executed.push(args);
    return ok;
  };
  assert.throws(() => batch(run), /review_guard/);
  process.env.RHWP_REVIEW_GUARD_ACTIVE = '1';
  assert.equal(batch(run), 0);
  assert.throws(() => readFileSync(first.rhwp), /ENOENT/);
  const expected = plans.map(plan => cargoTestArguments(plan, extra));
  assert.deepEqual(prepared, [expected[0]]);
  assert.deepEqual(executed, expected);
  assert.equal(batch(() => ({ status: 101 })), 101);
  for (const stdout of ['', 'test result: ok. 0 passed; 0 failed; 1 ignored;',
    'test result: ok. 1 passed; 0 failed;\ntest result: ok. 1 passed; 0 failed;']) {
    assert.throws(() => batch(() => ({ status: 0, stdout })), /건수/);
  }
  assert.throws(() => batch((cmd, args, { env }) => {
    writeFileSync(JSON.parse(env.RHWP_TEST_CLI).rhwp, 'changed binary');
    return ok;
  }), /실행 파일/);
});

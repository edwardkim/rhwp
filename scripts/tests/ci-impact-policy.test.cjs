'use strict';

const assert = require('node:assert/strict');
const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');
require('./ci-impact-policy-pr-association-contract.cjs');

const { classifyChanges } = require('../ci-impact-classifier.cjs');
const {
  CI_AUDITED_JOB_IDS,
  CI_FRONTEND_JOBS,
  CI_JOB_ALIASES,
  CI_NATIVE_JOB,
  CI_PUSH_PATHS_IGNORE,
  CI_PULL_REQUEST_PATHS_IGNORE,
  CI_RUST_JOBS,
  CODEQL_JOBS,
  CODEQL_PUSH_PATHS_IGNORE,
  CODEQL_PULL_REQUEST_PATHS_IGNORE,
  DEPLOY_PAGES_PUSH_PATHS_IGNORE,
  RENDER_DIFF_PULL_REQUEST_PATHS,
  WORKFLOW_ORDER,
  WORKFLOW_PATHS,
  auditPolicyRuns,
  determinePolicy,
  parseStatusDescription,
  runCli,
  selectLatestWorkflowRun,
  selectReviewOnlyCandidate,
  workflowRunExpected,
} = require('../ci-impact-policy.cjs');

const CI_WORKFLOW = fs.readFileSync(
  path.join(__dirname, '../../.github/workflows/ci.yml'),
  'utf8',
);
const REPOSITORY_ROOT = path.join(__dirname, '..', '..');

const HEAD_SHA = 'a'.repeat(40);
const BASE_SHA = 'b'.repeat(40);
const HEAD_BRANCH = 'topic';

function classificationFor(files) {
  return classifyChanges({ eventName: 'pull_request', files });
}

function policyInput(overrides = {}) {
  const files = overrides.files || [
    // [#6330] 기본 예시는 unit 레인을 유지해야 한다 — 이 기본값을 쓰는 테스트들이
    // frontendExpected 의 unit 분기(['success','skipped'])를 커버한다. src/command
    // 경로는 studio-undo-package 로 package 레인이 되므로 tests/ 파일을 쓴다.
    { filename: 'rhwp-studio/tests/shortcut-map.test.ts', status: 'modified' },
  ];
  return {
    repository: 'edwardkim/rhwp',
    pullRequest: {
      number: 123,
      baseRef: 'devel',
      baseSha: BASE_SHA,
      headSha: HEAD_SHA,
      headBranch: HEAD_BRANCH,
      headRepository: 'edwardkim/rhwp',
      authorPermission: 'write',
      createdAt: '2026-08-15T00:00:00Z',
    },
    files,
    classification: classificationFor(files),
    controllerAvailable: true,
    ...overrides,
  };
}

function job(name, conclusion, steps = []) {
  return { name, status: 'completed', conclusion, steps };
}

function step(name, conclusion) {
  return { name, status: 'completed', conclusion };
}

function workflowRun(name, status = 'completed', conclusion = 'success') {
  return {
    name,
    path: WORKFLOW_PATHS[name],
    event: 'pull_request',
    status,
    conclusion,
    headSha: HEAD_SHA,
    headBranch: HEAD_BRANCH,
    headRepository: 'edwardkim/rhwp',
    pullNumbers: [123],
    baseShas: [BASE_SHA],
    createdAt: '2026-08-15T01:00:00Z',
  };
}

function apiWorkflowRun(overrides = {}) {
  return {
    id: 1,
    name: 'CI',
    path: '.github/workflows/ci.yml',
    event: 'pull_request',
    head_sha: HEAD_SHA,
    head_branch: HEAD_BRANCH,
    head_repository: { full_name: 'external/rhwp' },
    run_attempt: 1,
    run_started_at: '2026-08-12T10:00:00Z',
    pull_requests: [],
    ...overrides,
  };
}

function workflowRunIdentity(overrides = {}) {
  return {
    name: 'CI',
    path: '.github/workflows/ci.yml',
    pullNumber: 123,
    baseRef: 'devel',
    baseSha: BASE_SHA,
    headSha: HEAD_SHA,
    headBranch: HEAD_BRANCH,
    headRepository: 'external/rhwp',
    ...overrides,
  };
}

function ciJobs(classification, fastPass = false) {
  const checkout = fastPass ? 'skipped' : 'success';
  const jobs = [
    job('CI preflight', 'success', [step('Check out trusted CI impact classifier', checkout)]),
    job('Build & Test', 'success'),
  ];
  if (fastPass) {
    return jobs.concat(
      [...CI_RUST_JOBS, CI_NATIVE_JOB, ...CI_FRONTEND_JOBS]
        .map((name) => job(name, 'skipped')),
    );
  }
  const rust = classification.rust_required === 'true' ? 'success' : 'skipped';
  jobs.push(...CI_RUST_JOBS.map((name) => {
    const aliases = CI_JOB_ALIASES[name] || [name];
    return job(rust === 'success' ? aliases.at(-1) : aliases[0], rust);
  }));
  jobs.push(job(
    CI_NATIVE_JOB,
    classification.native_skia_required === 'true' ? 'success' : 'skipped',
  ));
  const frontend = {
    none: ['skipped', 'skipped'],
    unit: ['success', 'skipped'],
    package: ['skipped', 'success'],
  }[classification.frontend_mode];
  jobs.push(job(CI_FRONTEND_JOBS[0], frontend[0]));
  jobs.push(job(CI_FRONTEND_JOBS[1], frontend[1], classification.frontend_canvas_required === 'true' ? [
    step('Build optimized WASM for frontend Canvas gates', 'success'),
    step('Run frontend Canvas gates', 'success'),
  ] : []));
  return jobs;
}

function codeqlJobs(classification, fastPass = false) {
  const jobs = [job('CodeQL preflight', 'success', [
    step('Check out trusted CodeQL impact classifier', fastPass ? 'skipped' : 'success'),
  ])];
  if (fastPass) {
    jobs.push(job('Analyze (${{ matrix.language }})', 'skipped'));
    return jobs;
  }
  const selected = new Set(
    classification.codeql_languages === 'none'
      ? []
      : classification.codeql_languages.split(','),
  );
  for (const [language, name] of Object.entries(CODEQL_JOBS)) {
    jobs.push(job(name, 'success', [
      step('Skip unselected language', selected.has(language) ? 'skipped' : 'success'),
      step('Perform CodeQL Analysis', selected.has(language) ? 'success' : 'skipped'),
    ]));
  }
  return jobs;
}

function renderJobs(classification, fastPass = false) {
  return [
    job('Render Diff preflight', 'success', [
      step('Check out trusted CI impact classifier', fastPass ? 'skipped' : 'success'),
    ]),
    job(
      'Canvas visual diff',
      fastPass || classification.render_required !== 'true' ? 'skipped' : 'success',
    ),
  ];
}

function workflowEvidence(policy, options = {}) {
  const evidence = {};
  if (policy.expected_workflows.CI === 'true' && !options.omitCi) {
    evidence.CI = {
      run: workflowRun('CI'),
      jobsCollected: true,
      jobs: ciJobs(policy.classification, options.fastPass === true),
    };
  }
  if (policy.expected_workflows.CodeQL === 'true' && !options.omitCodeql) {
    evidence.CodeQL = {
      run: workflowRun('CodeQL'),
      jobsCollected: true,
      jobs: codeqlJobs(policy.classification, options.fastPass === true),
    };
  }
  if (policy.expected_workflows['Render Diff'] === 'true' && !options.omitRender) {
    evidence['Render Diff'] = {
      run: workflowRun('Render Diff'),
      jobsCollected: true,
      jobs: renderJobs(policy.classification, options.fastPass === true),
    };
  }
  return evidence;
}

function reviewReuseEvidence(policy, candidateSha, options = {}) {
  const evidence = workflowEvidence(policy);
  for (const [name, entry] of Object.entries(evidence)) {
    entry.run.headSha = candidateSha;
    entry.run.baseShas = ['d'.repeat(40)];
    entry.run.runStartedAt = '2026-08-15T01:00:00Z';
    if (name === 'CodeQL') {
      entry.securityCheck = {
        appSlug: 'github-advanced-security',
        name: 'CodeQL',
        headSha: candidateSha,
        status: 'completed',
        conclusion: options.securityConclusion || 'success',
        startedAt: '2026-08-15T01:01:00Z',
      };
    }
  }
  if (options.fastPass === true && evidence.CI) {
    evidence.CI.jobs = ciJobs(policy.classification, true);
  }
  return evidence;
}

test('same-repository Studio unit PR gets selective three-workflow policy', () => {
  const policy = determinePolicy(policyInput());
  assert.equal(policy.decision, 'selective');
  assert.equal(policy.head_trust, 'same-repository');
  assert.deepEqual(policy.expected_workflows, {
    CI: 'true',
    CodeQL: 'true',
    'Render Diff': 'true',
  });
  assert.equal(policy.classification.frontend_mode, 'unit');
  assert.equal(policy.classification.codeql_languages, 'javascript-typescript');
});

test('new sample document PR runs targeted security sweep without render workers', () => {
  for (const filename of [
    'samples/new-reference.hwp',
    'samples/new-reference.hwpx',
    'samples/hml/new-reference.hml',
  ]) {
    const files = [{ filename, status: 'added' }];
    const policy = determinePolicy(policyInput({ files, classification: classificationFor(files) }));
    assert.equal(policy.decision, 'selective', filename);
    assert.deepEqual(policy.expected_workflows, {
      CI: 'true',
      CodeQL: 'true',
      'Render Diff': 'false',
    }, filename);
    assert.equal(policy.classification.rust_required, 'true', filename);
    assert.equal(policy.classification.frontend_mode, 'none', filename);
    assert.equal(policy.classification.render_required, 'false', filename);
    assert.equal(policy.classification.native_skia_required, 'false', filename);
    assert.equal(policy.classification.codeql_languages, 'none', filename);
    assert.equal(policy.classification.reason, 'classified:sample-security-sweep', filename);
  }
});

test('new review reference PR keeps required aggregates without product workers', () => {
  for (const filename of [
    'pdf/new-reference.pdf',
  ]) {
    const files = [{ filename, status: 'added' }];
    const policy = determinePolicy(policyInput({ files }));
    assert.equal(policy.decision, 'selective', filename);
    assert.deepEqual(policy.expected_workflows, {
      CI: 'true',
      CodeQL: 'true',
      'Render Diff': 'false',
    }, filename);
    assert.equal(policy.classification.rust_required, 'false', filename);
    assert.equal(policy.classification.frontend_mode, 'none', filename);
    assert.equal(policy.classification.render_required, 'false', filename);
    assert.equal(policy.classification.native_skia_required, 'false', filename);
    assert.equal(policy.classification.codeql_languages, 'none', filename);
    assert.equal(policy.classification.reason, 'classified:review-only', filename);
  }
});

test('retiring Gym and moving the CLI benchmark both require full CI', () => {
  for (const file of [
    { filename: 'gym/packs/work-receipt/tasks/WR13.json', status: 'removed' },
    { filename: 'scripts/tests/test_gym_work_receipt_pack.py', status: 'removed' },
    { filename: 'tools/competitive_bench.py', status: 'added' },
  ]) {
    const policy = determinePolicy(policyInput({ files: [file] }));
    assert.equal(policy.decision, 'full', file.filename);
    assert.equal(policy.expected_workflows.CI, 'true', file.filename);
    assert.equal(policy.classification.reason, 'fail-closed:unclassified-path', file.filename);
  }
});

test('existing PDF reference PR keeps required aggregates without product workers', () => {
  for (const filename of [
    'pdf/existing-reference.pdf',
  ]) {
    const files = [{ filename, status: 'modified' }];
    const policy = determinePolicy(policyInput({ files, classification: classificationFor(files) }));
    assert.equal(policy.decision, 'selective', filename);
    assert.deepEqual(policy.expected_workflows, {
      CI: 'true',
      CodeQL: 'true',
      'Render Diff': 'false',
    }, filename);
    assert.equal(policy.classification.rust_required, 'false', filename);
    assert.equal(policy.classification.frontend_mode, 'none', filename);
    assert.equal(policy.classification.render_required, 'false', filename);
    assert.equal(policy.classification.native_skia_required, 'false', filename);
    assert.equal(policy.classification.codeql_languages, 'none', filename);
    assert.equal(policy.classification.reason, 'classified:review-only', filename);
  }
});

test('retired PDF roots stay on the fail-closed full policy', () => {
  for (const filename of [
    'pdf-2020/new-reference.pdf',
    'pdf-large/nested/new-reference.pdf',
  ]) {
    const files = [{ filename, status: 'added' }];
    const policy = determinePolicy(policyInput({
      files,
      classification: classificationFor(files),
    }));
    assert.equal(policy.decision, 'full', filename);
    assert.equal(policy.classification.classification_status, 'full', filename);
    assert.equal(policy.classification.reason, 'fail-closed:unclassified-path', filename);
  }
});

test('existing sample reference changes and removed PDFs remain full policy', () => {
  for (const file of [
    { filename: 'samples/existing-reference.hwp', status: 'modified' },
    { filename: 'pdf/existing-reference.pdf', status: 'removed' },
  ]) {
    const files = [file];
    const policy = determinePolicy(policyInput({ files, classification: classificationFor(files) }));
    assert.equal(policy.decision, 'full', file.filename);
    assert.equal(policy.classification.classification_status, 'full', file.filename);
    assert.equal(policy.classification.reason, 'fail-closed:unclassified-path', file.filename);
  }
});

test('external fork is mediated unless it changes the enforcement surface', () => {
  const input = policyInput();
  input.pullRequest = {
    ...input.pullRequest,
    headRepository: 'external/rhwp',
    authorPermission: 'read',
  };
  assert.equal(determinePolicy(input).decision, 'selective');

  const files = [{ filename: '.github/workflows/ci.yml', status: 'modified' }];
  const blocked = determinePolicy(policyInput({
    files,
    classification: classificationFor(files),
    pullRequest: input.pullRequest,
  }));
  assert.equal(blocked.decision, 'blocked');
  assert.equal(blocked.reason, 'fail-closed:untrusted-enforcement-change');
});

test('external fork is blocked when the changed-file list is incomplete', () => {
  const pullRequest = {
    ...policyInput().pullRequest,
    headRepository: 'external/rhwp',
    authorPermission: 'read',
  };
  for (const forceFullReason of [
    'collection-error',
    'pull_request-file-list-boundary',
    'file-list-empty',
  ]) {
    const blocked = determinePolicy(policyInput({
      files: [],
      forceFullReason,
      pullRequest,
    }));
    assert.equal(blocked.head_trust, 'controller-mediated-fork');
    assert.equal(blocked.enforcement_surface_changed, 'false');
    assert.equal(blocked.decision, 'blocked');
    assert.equal(
      blocked.reason,
      `fail-closed:untrusted-incomplete-file-list:${forceFullReason}`,
    );
    assert.deepEqual(blocked.expected_workflows, Object.fromEntries(
      WORKFLOW_ORDER.map((workflow) => [workflow, 'true']),
    ));
  }
});

test('collaborator workflow change is full and requires CI plus CodeQL', () => {
  const files = [{ filename: '.github/workflows/ci.yml', status: 'modified' }];
  const policy = determinePolicy(policyInput({ files, classification: classificationFor(files) }));
  assert.equal(policy.decision, 'full');
  assert.equal(policy.enforcement_surface_changed, 'true');
  assert.deepEqual(policy.expected_workflows, {
    CI: 'true',
    CodeQL: 'true',
    'Render Diff': 'false',
  });
});

test('invalid classifier output and API collection failure both close to full', () => {
  const missing = determinePolicy(policyInput({ classification: null }));
  assert.equal(missing.decision, 'full');
  assert.equal(missing.reason, 'fail-closed:classifier-unavailable');

  const invalid = determinePolicy(policyInput({
    classification: {
      ...classificationFor([{ filename: 'src/lib.rs', status: 'modified' }]),
      codeql_languages: 'rust,javascript-typescript',
    },
  }));
  assert.equal(invalid.reason, 'fail-closed:classifier-output-invalid');

  const weakFull = determinePolicy(policyInput({
    classification: {
      ...classificationFor([{ filename: 'src/lib.rs', status: 'modified' }]),
      classification_status: 'full',
      rust_required: 'false',
      reason: 'fail-closed:forged-weak-full',
    },
  }));
  assert.equal(weakFull.reason, 'fail-closed:classifier-output-invalid');

  const failed = determinePolicy(policyInput({ forceFullReason: 'collection-error', files: [] }));
  assert.equal(failed.decision, 'full');
  assert.deepEqual(failed.expected_workflows, Object.fromEntries(
    WORKFLOW_ORDER.map((workflow) => [workflow, 'true']),
  ));
});

test('frontend Canvas steps must actually complete even when their package job is green', () => {
  const files = [{ filename: 'rhwp-studio/src/core/font-substitution.ts', status: 'modified' }];
  const input = policyInput({ files, classification: classificationFor(files) });
  const policy = determinePolicy(input);
  assert.equal(policy.classification.frontend_canvas_required, 'true');
  assert.equal(policy.classification.render_required, 'false');
  const audit = workflows => auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
  assert.equal(audit(workflowEvidence(policy)).conclusion, 'success');
  for (const name of ['Build optimized WASM for frontend Canvas gates', 'Run frontend Canvas gates']) {
    for (const mutation of ['missing', 'duplicate', 'skipped', 'failure', 'pending']) {
      const workflows = workflowEvidence(policy);
      const frontend = workflows.CI.jobs.find(j => j.name === CI_FRONTEND_JOBS[1]);
      const selected = frontend.steps.find(s => s.name === name);
      if (mutation === 'missing') frontend.steps = frontend.steps.filter(s => s !== selected);
      else if (mutation === 'duplicate') frontend.steps.push({ ...selected });
      else if (mutation === 'pending') Object.assign(selected, { status: 'in_progress', conclusion: '' });
      else selected.conclusion = mutation;
      const result = audit(workflows);
      assert.equal(result.conclusion, mutation === 'pending' ? 'pending' : 'failure', `${name}: ${mutation}`);
      assert.match(result.reason, /frontend-canvas-step-not-success|pending-step/);
    }
  }
});

test('missing or inconsistent Canvas classification fails closed', () => {
  for (const value of [undefined, 'unknown', 'true']) {
    const classification = { ...classificationFor([{ filename: 'rhwp-studio/tests/a.test.ts' }]),
      frontend_canvas_required: value };
    const policy = determinePolicy(policyInput({ classification }));
    assert.equal(policy.classification.classification_status, 'full');
    assert.equal(policy.classification.render_required, 'true');
    assert.equal(policy.classification.frontend_canvas_required, 'true');
  }
});

test('compact status description round-trips workflow and impact axes', () => {
  const policy = determinePolicy(policyInput());
  assert.ok(policy.status_description.length <= 140);
  assert.deepEqual(parseStatusDescription(policy.status_description), {
    v: '9',
    cv: '9',
    mode: 'selective',
    rfp: '0',
    wf: '111',
    rust: '0',
    fe: 'unit',
    fc: '0',
    render: '0',
    skia: '0',
    ql: 'js',
    b: BASE_SHA,
  });
  assert.throws(
    () => parseStatusDescription(`${policy.status_description};rust=1`),
    /duplicate policy status field|incomplete/,
  );
});

test('mirrored trigger contracts match CI, CodeQL, and Render Diff workflows', () => {
  const workflows = path.join(__dirname, '..', '..', '.github', 'workflows');
  function triggerItems(filename, start, end) {
    const workflow = fs.readFileSync(path.join(workflows, filename), 'utf8');
    const block = (workflow.split(start, 2)[1] || '').split(end, 1)[0];
    return Array.from(
      block.matchAll(/^      - ['"]?([^'"\n]+)['"]?$/gm),
      (match) => match[1],
    );
  }
  assert.deepEqual(
    triggerItems('ci.yml', '  push:\n', '  pull_request:\n'),
    CI_PUSH_PATHS_IGNORE,
  );
  assert.deepEqual(
    triggerItems('ci.yml', '  pull_request:\n', '  workflow_dispatch:\n'),
    CI_PULL_REQUEST_PATHS_IGNORE,
  );
  assert.deepEqual(
    triggerItems('codeql.yml', '  push:\n', '  pull_request:\n'),
    CODEQL_PUSH_PATHS_IGNORE,
  );
  assert.deepEqual(
    triggerItems('codeql.yml', '  pull_request:\n', '  schedule:\n'),
    CODEQL_PULL_REQUEST_PATHS_IGNORE,
  );
  assert.deepEqual(
    triggerItems('deploy-pages.yml', '  push:\n', '  workflow_dispatch:\n'),
    DEPLOY_PAGES_PUSH_PATHS_IGNORE,
  );
  assert.deepEqual(
    triggerItems('render-diff.yml', '  pull_request:\n', '  workflow_dispatch:\n'),
    RENDER_DIFF_PULL_REQUEST_PATHS,
  );
  assert.equal(workflowRunExpected('CI', [{ filename: 'README.md' }]), true);
  assert.equal(workflowRunExpected('CI', [{ filename: 'README_EN.md' }]), true);
  assert.equal(workflowRunExpected('CodeQL', [{ filename: 'assets/logo/icon.svg' }]), false);
  assert.equal(workflowRunExpected('CI', [{ filename: 'samples/new-reference.hwp' }]), true);
  assert.equal(workflowRunExpected('CodeQL', [{ filename: 'samples/new-reference.hwp' }]), true);
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'rhwp-studio/tests/a.ts' }]), true);
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'scripts/generate_exact_face_collection_fixture.py' }]), true);
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'scripts/generate_exact_kerning_fixture.py' }]), true);
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'src/cli/document_io.rs' }]), true);
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'src/cli/commands/caption_validation.rs' }]), false);
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'src/cli/outputs/mod.rs' }]), true);
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'src/cli/outputs/pdf.rs' }]), true);
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'src/cli/outputs/raster.rs' }]), false);
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'src/cli/outputs/vector.rs' }]), false);
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'src/cli/queries/structure.rs' }]), false);
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'src/main.rs' }]), false);
});

test('CLI package moves preserve Rust, Native Skia and Render Diff selection', () => {
  for (const [source, render, native] of [
    ['src/cli/document_io.rs', true, true],
    ['src/cli/outputs/mod.rs', true, true],
    ['src/cli/outputs/pdf.rs', true, true],
    ['src/cli/outputs/kitty.rs', false, true],
    ['src/cli/outputs/raster.rs', false, true],
    ['src/cli/outputs/sixel.rs', false, true],
    ['src/cli/outputs/vector.rs', false, false],
    ['src/main.rs', false, false],
    ['src/bin/rhwp-q/main.rs', false, false],
  ]) {
    const moved = `crates/rhwp-cli/${source}`;
    for (const status of ['added', 'modified', 'removed']) {
      const files = [{ filename: moved, status }];
      const result = classificationFor(files);
      assert.deepEqual(result, classificationFor([{ filename: source, status }]), moved);
      assert.equal(result.native_skia_required, String(native), moved);
      assert.equal(result.render_required, String(render), moved);
      assert.equal(workflowRunExpected('Render Diff', files), render, moved);
    }
    const rename = [{ filename: moved, previous_filename: source, status: 'renamed' }];
    assert.equal(classificationFor(rename).classification_status, 'full', moved);
  }
});

test('the CLI manifest triggers Render Diff just like the engine manifest', () => {
  for (const filename of ['Cargo.toml', 'crates/rhwp-cli/Cargo.toml']) {
    const files = [{ filename, status: 'modified' }];
    assert.equal(classificationFor(files).native_skia_required, 'true');
    assert.equal(workflowRunExpected('Render Diff', files), true, filename);
  }
  assert.equal(workflowRunExpected('Render Diff', [{ filename: 'tools/font-metric-gen/Cargo.toml' }]), false);
});

test('every classified render-impacting tracked path starts Render Diff', () => {
  const trackedFiles = execFileSync('git', ['ls-files', '-z'], {
    cwd: REPOSITORY_ROOT,
    encoding: 'utf8',
    maxBuffer: 16 * 1024 * 1024,
  }).split('\0').filter(Boolean);
  const missing = trackedFiles.filter((filename) => {
    const files = [{ filename, status: 'modified' }];
    const classification = classificationFor(files);
    return classification.classification_status === 'classified'
      && classification.render_required === 'true'
      && !workflowRunExpected('Render Diff', files);
  });

  assert.deepEqual(
    missing,
    [],
    'classified render paths must be covered by the Render Diff trigger',
  );
});

test('every impact-conditioned CI job is covered by the audit allowlist', () => {
  const conditioned = [...CI_WORKFLOW.matchAll(
    /^  ([A-Za-z0-9_-]+):\n([\s\S]*?)(?=^  [A-Za-z0-9_-]+:\n|\Z)/gm,
  )].filter(([, , body]) => (
    /needs\.preflight\.outputs\.(?:rust_required|native_skia_required|frontend_mode)/.test(body)
  )).map(([, jobId]) => jobId).sort();
  assert.deepEqual(conditioned, Object.keys(CI_AUDITED_JOB_IDS).sort());

  const auditedNames = new Set([
    ...CI_RUST_JOBS,
    CI_NATIVE_JOB,
    ...CI_FRONTEND_JOBS,
    'Build & Test',
    'resolve-nextest-duration-policy',
  ]);
  assert.deepEqual(
    [...new Set(Object.values(CI_AUDITED_JOB_IDS))].sort(),
    [...auditedNames].sort(),
  );
});

test('workflow selection accepts fork runs without PR associations but keeps exact head identity', () => {
  const matching = apiWorkflowRun();
  const wrongBranch = apiWorkflowRun({ id: 2, head_branch: 'other' });
  const wrongRepository = apiWorkflowRun({
    id: 3,
    head_repository: { full_name: 'another/rhwp' },
  });
  assert.equal(
    selectLatestWorkflowRun([wrongBranch, wrongRepository, matching], workflowRunIdentity()),
    matching,
  );
});

test('workflow selection prefers the newest run and rejects a mismatched PR association', () => {
  const olderRerun = apiWorkflowRun({
    id: 10,
    run_attempt: 2,
    run_started_at: '2026-08-12T10:00:00Z',
  });
  const newerRun = apiWorkflowRun({
    id: 11,
    run_attempt: 1,
    run_started_at: '2026-08-12T11:00:00Z',
  });
  const wrongPull = apiWorkflowRun({
    id: 12,
    run_started_at: '2026-08-12T12:00:00Z',
    pull_requests: [{
      number: 999,
      base: { ref: 'devel', sha: BASE_SHA },
      head: { ref: HEAD_BRANCH, sha: HEAD_SHA },
    }],
  });
  const staleBase = apiWorkflowRun({
    id: 13,
    run_started_at: '2026-08-12T13:00:00Z',
    pull_requests: [{
      number: 123,
      base: { ref: 'devel', sha: 'c'.repeat(40) },
      head: { ref: HEAD_BRANCH, sha: HEAD_SHA },
    }],
  });
  assert.equal(
    selectLatestWorkflowRun(
      [olderRerun, newerRun, wrongPull, staleBase],
      workflowRunIdentity(),
    ),
    newerRun,
  );
});

test('diagnostic run/job/step metadata does not change policy verdicts', () => {
  const input = policyInput();
  const policy = determinePolicy(input);
  for (const conclusion of ['success', 'failure', 'cancelled', 'timed_out']) {
    const workflows = workflowEvidence(policy);
    workflows.CI.run.conclusion = conclusion;
    const original = { ...input, policy, currentHeadSha: HEAD_SHA, workflows };
    const enriched = structuredClone(original);
    for (const evidence of Object.values(enriched.workflows)) {
      Object.assign(evidence.run, { id: 12345, attempt: 2 });
      for (const [index, item] of evidence.jobs.entries()) {
        Object.assign(item, { id: 23456 + index, runId: 12345, attempt: 2 });
        for (const [number, entry] of item.steps.entries()) entry.number = number + 1;
      }
    }
    assert.deepEqual(auditPolicyRuns(enriched), auditPolicyRuns(original));
  }
});

test('status description binds the same head policy to its evaluated base generation', () => {
  const movedBase = 'c'.repeat(40);
  const firstPolicy = determinePolicy(policyInput());
  const movedInput = policyInput({
    pullRequest: { ...policyInput().pullRequest, baseSha: movedBase },
  });
  const movedPolicy = determinePolicy(movedInput);
  assert.equal(parseStatusDescription(firstPolicy.status_description).b, BASE_SHA);
  assert.equal(parseStatusDescription(movedPolicy.status_description).b, movedBase);
  assert.notEqual(firstPolicy.status_description, movedPolicy.status_description);
});

test('workflow selection uses run id before attempt when timestamps tie', () => {
  const olderRerun = apiWorkflowRun({ id: 10, run_attempt: 2 });
  const newerRun = apiWorkflowRun({ id: 11, run_attempt: 1 });
  assert.equal(
    selectLatestWorkflowRun([olderRerun, newerRun], workflowRunIdentity()),
    newerRun,
  );
});

test('aggregate audit accepts Stage 3-5 selective truth table', () => {
  const input = policyInput();
  const policy = determinePolicy(input);
  assert.deepEqual(auditPolicyRuns({
    ...input,
    policy,
    currentHeadSha: HEAD_SHA,
    workflows: workflowEvidence(policy),
  }), {
    publish: 'true',
    conclusion: 'success',
    reason: 'audit:stage3-5-truth-table',
  });
});

test('aggregate audit accepts executed reusable-workflow REST aliases', () => {
  const files = [{ filename: 'src/lib.rs', status: 'modified' }];
  const input = policyInput({ files, classification: classificationFor(files) });
  const policy = determinePolicy(input);
  const audit = auditPolicyRuns({
    ...input,
    policy,
    currentHeadSha: HEAD_SHA,
    workflows: workflowEvidence(policy),
  });
  assert.equal(audit.conclusion, 'success');
});

test('aggregate audit rejects duplicate reusable-workflow aliases', () => {
  const files = [{ filename: 'src/lib.rs', status: 'modified' }];
  const input = policyInput({ files, classification: classificationFor(files) });
  const policy = determinePolicy(input);
  const workflows = workflowEvidence(policy);
  workflows.CI.jobs.push(job('build-test-archive-a', 'skipped'));
  const audit = auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
  assert.equal(audit.conclusion, 'failure');
  assert.match(audit.reason, /duplicate-job:build-test-archive-a/);
});

test('aggregate audit stays pending until every expected workflow is present', () => {
  const input = policyInput();
  const policy = determinePolicy(input);
  const audit = auditPolicyRuns({
    ...input,
    policy,
    currentHeadSha: HEAD_SHA,
    workflows: workflowEvidence(policy, { omitRender: true }),
  });
  assert.equal(audit.conclusion, 'pending');
  assert.equal(audit.reason, 'missing-workflow:Render Diff');
});

test('aggregate audit stays pending when job evidence collection is unavailable', () => {
  const input = policyInput();
  const policy = determinePolicy(input);
  const workflows = workflowEvidence(policy);
  workflows.CI.jobsCollected = false;
  workflows.CI.jobs = [];
  const audit = auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
  assert.deepEqual(audit, {
    publish: 'true',
    conclusion: 'pending',
    reason: 'job-evidence-unavailable:CI',
  });
});

test('aggregate audit rejects missing jobs after successful evidence collection', () => {
  const input = policyInput();
  const policy = determinePolicy(input);
  const workflows = workflowEvidence(policy);
  workflows.CI.jobs = [];
  const audit = auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
  assert.equal(audit.conclusion, 'failure');
  assert.equal(audit.reason, 'CI:missing-job:CI preflight');
});

test('aggregate audit rejects a skipped required Rust job despite green aggregate', () => {
  const files = [{ filename: 'src/lib.rs', status: 'modified' }];
  const input = policyInput({ files, classification: classificationFor(files) });
  const policy = determinePolicy(input);
  const workflows = workflowEvidence(policy);
  workflows.CI.jobs.find((entry) => entry.name === CI_RUST_JOBS[0]).conclusion = 'skipped';
  const audit = auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
  assert.equal(audit.conclusion, 'failure');
  assert.match(audit.reason, /CI:job-not-success:Lint/);
});

test('aggregate audit accepts safe full execution when worker classification degrades', () => {
  const input = policyInput();
  const policy = determinePolicy(input);
  const workflows = workflowEvidence(policy);

  for (const evidence of Object.values(workflows)) {
    const preflight = evidence.jobs.find((entry) => entry.name.endsWith('preflight'));
    preflight.steps.find((entry) => entry.name.startsWith('Check out trusted')).conclusion = 'failure';
  }
  for (const name of [...CI_RUST_JOBS, CI_NATIVE_JOB, ...CI_FRONTEND_JOBS]) {
    const aliases = CI_JOB_ALIASES[name] || [name];
    const lane = workflows.CI.jobs.find((entry) => aliases.includes(entry.name));
    lane.conclusion = 'success';
  }
  for (const [language, name] of Object.entries(CODEQL_JOBS)) {
    if (policy.classification.codeql_languages.split(',').includes(language)) continue;
    const lane = workflows.CodeQL.jobs.find((entry) => entry.name === name);
    lane.steps.find((entry) => entry.name === 'Skip unselected language').conclusion = 'skipped';
    lane.steps.find((entry) => entry.name === 'Perform CodeQL Analysis').conclusion = 'success';
  }
  workflows['Render Diff'].jobs.find(
    (entry) => entry.name === 'Canvas visual diff',
  ).conclusion = 'success';

  const audit = auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
  assert.equal(audit.conclusion, 'success');
});

test('safe supersets do not permit failed optional lanes or skipped required analysis', () => {
  const input = policyInput();
  const policy = determinePolicy(input);

  const failedOptional = workflowEvidence(policy);
  failedOptional.CI.jobs.find((entry) => entry.name === CI_RUST_JOBS[0]).conclusion = 'failure';
  const failedCiAudit = auditPolicyRuns({
    ...input,
    policy,
    currentHeadSha: HEAD_SHA,
    workflows: failedOptional,
  });
  assert.equal(failedCiAudit.conclusion, 'failure');
  assert.match(failedCiAudit.reason, /job-not-skipped-or-success:Lint/);

  const skippedRequired = workflowEvidence(policy);
  const javascript = skippedRequired.CodeQL.jobs.find(
    (entry) => entry.name === CODEQL_JOBS['javascript-typescript'],
  );
  javascript.steps.find(
    (entry) => entry.name === 'Perform CodeQL Analysis',
  ).conclusion = 'skipped';
  const failedCodeqlAudit = auditPolicyRuns({
    ...input,
    policy,
    currentHeadSha: HEAD_SHA,
    workflows: skippedRequired,
  });
  assert.equal(failedCodeqlAudit.conclusion, 'failure');
  assert.match(failedCodeqlAudit.reason, /step-not-success:Perform CodeQL Analysis/);

  const failedRender = workflowEvidence(policy);
  failedRender['Render Diff'].jobs.find(
    (entry) => entry.name === 'Canvas visual diff',
  ).conclusion = 'failure';
  const failedRenderAudit = auditPolicyRuns({
    ...input,
    policy,
    currentHeadSha: HEAD_SHA,
    workflows: failedRender,
  });
  assert.equal(failedRenderAudit.conclusion, 'failure');
  assert.match(failedRenderAudit.reason, /job-not-skipped-or-success:Canvas visual diff/);
});

test('CodeQL audit accepts safe unselected analysis but rejects inconsistent step pairs', () => {
  const input = policyInput();
  const policy = determinePolicy(input);
  const workflows = workflowEvidence(policy);
  const rust = workflows.CodeQL.jobs.find((entry) => entry.name === CODEQL_JOBS.rust);
  rust.steps.find((entry) => entry.name === 'Skip unselected language').conclusion = 'skipped';
  rust.steps.find((entry) => entry.name === 'Perform CodeQL Analysis').conclusion = 'success';
  const safeFull = auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
  assert.equal(safeFull.conclusion, 'success');

  rust.steps.find((entry) => entry.name === 'Skip unselected language').conclusion = 'success';
  const inconsistent = auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
  assert.equal(inconsistent.conclusion, 'failure');
  assert.match(inconsistent.reason, /Analyze \(rust\).*unsafe-unselected-execution/);
});

test('trailing review-only fast pass is accepted only on unchanged enforcement surface', () => {
  const input = policyInput();
  const policy = determinePolicy(input);
  const success = auditPolicyRuns({
    ...input,
    policy,
    currentHeadSha: HEAD_SHA,
    workflows: workflowEvidence(policy, { fastPass: true }),
  });
  assert.equal(success.conclusion, 'success');

  const files = [{ filename: '.github/workflows/ci.yml', status: 'modified' }];
  const changedInput = policyInput({ files, classification: classificationFor(files) });
  const changedPolicy = determinePolicy(changedInput);
  const failure = auditPolicyRuns({
    ...changedInput,
    policy: changedPolicy,
    currentHeadSha: HEAD_SHA,
    workflows: workflowEvidence(changedPolicy, { fastPass: true }),
  });
  assert.equal(failure.conclusion, 'failure');
  assert.match(failure.reason, /fast-pass-with-enforcement-change/);
});

test('trusted full candidate permits enforcement-change review-only fast pass', () => {
  const candidateSha = 'c'.repeat(40);
  const files = [
    { filename: '.github/workflows/ci.yml', status: 'modified' },
    { filename: 'mydocs/pr/pr_4819_review.md', status: 'added' },
  ];
  const baselineInput = policyInput({ files, classification: classificationFor(files) });
  const baselinePolicy = determinePolicy(baselineInput);
  const reviewReuse = {
    lineageEligible: true,
    reason: 'candidate-with-review-tail',
    candidateSha,
    trailingCount: 1,
    baseMergeBridge: null,
    mergeTreeVerified: true,
    workflows: reviewReuseEvidence(baselinePolicy, candidateSha),
  };
  const input = { ...baselineInput, reviewReuse };
  const policy = determinePolicy(input);
  assert.equal(policy.trusted_review_fast_pass, 'true');
  assert.equal(policy.review_candidate_sha, candidateSha);
  assert.equal(parseStatusDescription(policy.status_description).rfp, '1');

  const audit = auditPolicyRuns({
    ...input,
    policy,
    currentHeadSha: HEAD_SHA,
    workflows: workflowEvidence(policy, { fastPass: true }),
  });
  assert.equal(audit.conclusion, 'success');

  const fastCandidateInput = {
    ...baselineInput,
    reviewReuse: {
      ...reviewReuse,
      workflows: reviewReuseEvidence(baselinePolicy, candidateSha, { fastPass: true }),
    },
  };
  assert.equal(determinePolicy(fastCandidateInput).trusted_review_fast_pass, 'false');
});

test('trusted review reuse fails closed on missing, pending, or mismatched candidate evidence', () => {
  const candidateSha = 'c'.repeat(40);
  const files = [{ filename: '.github/workflows/ci.yml', status: 'modified' }];
  const baselineInput = policyInput({ files, classification: classificationFor(files) });
  const baselinePolicy = determinePolicy(baselineInput);
  const validEvidence = reviewReuseEvidence(baselinePolicy, candidateSha);
  function reviewed(overrides = {}) {
    return determinePolicy({
      ...baselineInput,
      reviewReuse: {
        lineageEligible: true,
        candidateSha,
        mergeTreeVerified: true,
        workflows: validEvidence,
        ...overrides,
      },
    });
  }

  const missing = structuredClone(validEvidence);
  delete missing.CodeQL;
  assert.equal(reviewed({ workflows: missing }).trusted_review_fast_pass, 'false');

  const pending = structuredClone(validEvidence);
  pending.CI.run.status = 'in_progress';
  pending.CI.run.conclusion = '';
  assert.equal(reviewed({ workflows: pending }).trusted_review_fast_pass, 'false');

  const mismatch = structuredClone(validEvidence);
  mismatch.CodeQL.run.headRepository = 'external/rhwp';
  assert.equal(reviewed({ workflows: mismatch }).trusted_review_fast_pass, 'false');

  const missingSecurity = structuredClone(validEvidence);
  delete missingSecurity.CodeQL.securityCheck;
  assert.equal(reviewed({ workflows: missingSecurity }).trusted_review_fast_pass, 'false');

  assert.equal(reviewed({ baseMergeBridge: { mergeSha: 'f'.repeat(40) }, mergeTreeVerified: false })
    .trusted_review_fast_pass, 'false');
  assert.equal(determinePolicy({
    ...baselineInput,
    forceFullReason: 'collection-error',
    reviewReuse: {
      lineageEligible: true,
      candidateSha,
      mergeTreeVerified: true,
      workflows: validEvidence,
    },
  }).trusted_review_fast_pass, 'false');
});

test('#9197: trusted policy can read a complete evidence commit over 300 files', () => {
  const codeSha = 'c'.repeat(40);
  const evidenceSha = 'd'.repeat(40);
  const tailSha = 'e'.repeat(40);
  const baseSha = 'f'.repeat(40);
  const code = { sha: codeSha, parents: [baseSha], files: [{ filename: 'src/wasm_api.rs' }] };
  const evidence = {
    sha: evidenceSha,
    parents: [codeSha],
    files: Array.from({ length: 315 }, (_, index) => ({ filename: `mydocs/pr/assets/${index}.png` })),
  };
  const tail = { sha: tailSha, parents: [evidenceSha], files: [{ filename: 'mydocs/orders/20261119.md' }] };
  const valid = selectReviewOnlyCandidate([code, evidence, tail], baseSha);
  assert.equal(valid.eligible, true);
  assert.equal(valid.candidateSha, codeSha);
  assert.equal(valid.trailingCount, 2);

  const capped = { ...evidence, files: Array.from({ length: 3000 },
    (_, index) => ({ filename: `mydocs/pr/assets/${index}.png` })) };
  assert.equal(selectReviewOnlyCandidate([code, capped, tail], baseSha).eligible, false);
  const duplicate = { ...evidence, files: [...evidence.files, evidence.files[0]] };
  assert.equal(selectReviewOnlyCandidate([code, duplicate, tail], baseSha).eligible, false);
});

test('review candidate lineage accepts only single-parent review tails and verified base bridges', () => {
  const candidateSha = 'c'.repeat(40);
  const reviewSha = 'd'.repeat(40);
  const baseSha = 'e'.repeat(40);
  const mergeSha = 'f'.repeat(40);
  const candidate = {
    sha: candidateSha,
    parents: [{ sha: '1'.repeat(40) }],
    files: [{ filename: '.github/workflows/ci.yml', status: 'modified' }],
  };
  const review = {
    sha: reviewSha,
    parents: [{ sha: candidateSha }],
    files: [{ filename: 'mydocs/pr/pr_4819_review.md', status: 'added' }],
  };
  assert.deepEqual(selectReviewOnlyCandidate([candidate, review], baseSha), {
    eligible: true,
    reason: 'candidate-with-review-tail',
    candidateSha,
    trailingCount: 1,
    baseMergeBridge: null,
  });

  const renderContract = {
    ...review,
    files: [{ filename: 'mydocs/tech/text-ir-v2.md', status: 'modified' }],
  };
  assert.equal(
    selectReviewOnlyCandidate([candidate, renderContract], baseSha).eligible,
    false,
  );

  const disconnectedReview = {
    ...review,
    parents: [{ sha: '9'.repeat(40) }],
  };
  assert.match(
    selectReviewOnlyCandidate([candidate, disconnectedReview], baseSha).reason,
    /non-linear-review-tail/,
  );

  const reviewMerge = {
    ...review,
    parents: [{ sha: candidateSha }, { sha: '2'.repeat(40) }],
  };
  assert.match(selectReviewOnlyCandidate([candidate, reviewMerge], baseSha).reason, /review-only-merge/);

  const bridge = {
    sha: mergeSha,
    parents: [{ sha: candidateSha }, { sha: baseSha }],
    files: [{ filename: 'mydocs/orders/20260815.md', status: 'modified' }],
  };
  const selected = selectReviewOnlyCandidate([candidate, bridge, {
    ...review,
    parents: [{ sha: mergeSha }],
  }], baseSha);
  assert.equal(selected.eligible, true);
  assert.equal(selected.candidateSha, candidateSha);
  assert.deepEqual(selected.baseMergeBridge, {
    mergeSha,
    sourceParentSha: candidateSha,
  });

  const disconnectedBridgeTail = selectReviewOnlyCandidate([candidate, bridge, {
    ...review,
    parents: [{ sha: '8'.repeat(40) }],
  }], baseSha);
  assert.match(disconnectedBridgeTail.reason, /non-linear-review-tail/);
});

test('CodeQL fast pass accepts exactly one matrix skip representation', () => {
  const input = policyInput();
  const policy = determinePolicy(input);
  const workflows = workflowEvidence(policy, { fastPass: true });
  workflows.CodeQL.jobs = workflows.CodeQL.jobs.filter(
    (entry) => entry.name !== 'Analyze (${{ matrix.language }})',
  );
  workflows.CodeQL.jobs.push(
    ...Object.values(CODEQL_JOBS).map((name) => job(name, 'skipped')),
  );
  const expanded = auditPolicyRuns({
    ...input,
    policy,
    currentHeadSha: HEAD_SHA,
    workflows,
  });
  assert.equal(expanded.conclusion, 'success');

  workflows.CodeQL.jobs.push(job('Analyze (${{ matrix.language }})', 'skipped'));
  const duplicate = auditPolicyRuns({
    ...input,
    policy,
    currentHeadSha: HEAD_SHA,
    workflows,
  });
  assert.equal(duplicate.conclusion, 'failure');
  assert.match(duplicate.reason, /invalid-fast-pass-matrix/);
});

test('stale workflow identity cannot overwrite the current policy status', () => {
  const input = policyInput();
  const policy = determinePolicy(input);
  const workflows = workflowEvidence(policy);
  workflows.CI.run.headSha = 'b'.repeat(40);
  const audit = auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
  assert.equal(audit.conclusion, 'failure');
  assert.equal(audit.reason, 'workflow-identity-mismatch:CI');
});

test('stale trigger head is not publishable even when workflow evidence matches the live PR', () => {
  const input = policyInput();
  const policy = determinePolicy(input);
  const audit = auditPolicyRuns({
    ...input,
    policy,
    currentHeadSha: 'c'.repeat(40),
    workflows: workflowEvidence(policy),
  });
  assert.deepEqual(audit, {
    publish: 'false',
    conclusion: 'failure',
    reason: 'stale-or-unresolved-head',
  });
});

test('CLI writes policy and aggregate audit outputs', (t) => {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'rhwp-ci-policy-'));
  t.after(() => fs.rmSync(directory, { recursive: true, force: true }));
  const input = policyInput();
  const policy = determinePolicy(input);
  const inputPath = path.join(directory, 'input.json');
  const outputPath = path.join(directory, 'github-output.txt');
  const resultPath = path.join(directory, 'result.json');
  fs.writeFileSync(inputPath, JSON.stringify({
    ...input,
    currentHeadSha: HEAD_SHA,
    workflows: workflowEvidence(policy),
  }));
  const result = runCli([
    '--input', inputPath,
    '--github-output', outputPath,
    '--output', resultPath,
  ]);
  const outputs = fs.readFileSync(outputPath, 'utf8');
  assert.equal(result.audit.conclusion, 'success');
  assert.match(outputs, /^codeql_run_expected=true$/m);
  assert.match(outputs, /^audit_conclusion=success$/m);
  assert.equal(JSON.parse(fs.readFileSync(resultPath, 'utf8')).policy.policy_version, '9');
});

test('#7069 completed workflow with nonterminal lint is pending until evidence converges', () => {
  const files = [{ filename: 'src/lib.rs', status: 'modified' }];
  const input = policyInput({ files, classification: classificationFor(files) });
  const policy = determinePolicy(input);
  const workflows = workflowEvidence(policy);
  const lint = workflows.CI.jobs.find((entry) => entry.name === CI_RUST_JOBS[0]);
  const observed = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures/ci-impact-policy/issue7069-lint-snapshot.json'), 'utf8'));
  assert.equal(observed.run.conclusion, 'success');
  assert.ok(observed.lint.steps.every((s) => s.status === 'completed' && s.conclusion === 'success'));
  Object.assign(lint, { status: observed.lint.status, conclusion: observed.lint.conclusion, steps: observed.lint.steps });
  assert.deepEqual(auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows }), {
    publish: 'true', conclusion: 'pending',
    reason: 'CI:pending-job:Lint (fmt, clippy, WASM check):in_progress',
  });
  lint.status = 'completed'; lint.conclusion = 'success';
  assert.equal(auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows }).conclusion, 'success');
  for (const conclusion of ['failure', 'cancelled', 'timed_out', 'skipped', '']) {
    lint.conclusion = conclusion;
    assert.equal(auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows }).conclusion, 'failure');
  }
});

test('#7069 completed CodeQL job with a pending analysis step blocks approval', () => {
  const input = policyInput(); const policy = determinePolicy(input);
  const workflows = workflowEvidence(policy);
  const entry = workflows.CodeQL.jobs.find((j) => j.name === CODEQL_JOBS['javascript-typescript']);
  const analysis = entry.steps.find((s) => s.name === 'Perform CodeQL Analysis');
  analysis.status = 'in_progress'; analysis.conclusion = '';
  const result = auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
  assert.equal(result.conclusion, 'pending');
  assert.match(result.reason, /pending-step/);
});

test('#7069 collection identity failures and exhausted snapshots cannot pass', () => {
  const input = policyInput(); const policy = determinePolicy(input);
  for (const [field, value, expected] of [
    ['collectionFailure', 'job-evidence-identity-mismatch', 'failure'],
    ['collectionPendingReason', 'workflow-snapshot-changed', 'pending'],
  ]) {
    const workflows = workflowEvidence(policy); workflows.CI[field] = value;
    assert.equal(auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows }).conclusion, expected);
  }
});


test('full CodeQL coverage includes Actions in the compact policy contract', () => {
  const input = policyInput({ files: [{ filename: '.github/workflows/codeql.yml', status: 'modified' }] });
  const policy = determinePolicy(input);
  assert.equal(policy.classification.codeql_languages, 'javascript-typescript,python,rust,actions');
  assert.equal(parseStatusDescription(policy.status_description).ql, 'js,py,rs,ac');
  assert.ok(policy.status_description.length <= 140);
});

test('CodeQL audit rejects a legacy three-language matrix without Actions', () => {
  const input = policyInput({ files: [{ filename: '.github/workflows/codeql.yml', status: 'modified' }] });
  const policy = determinePolicy(input);
  const workflows = workflowEvidence(policy);
  workflows.CodeQL.jobs = workflows.CodeQL.jobs.filter((entry) => entry.name !== 'Analyze (actions)');
  const audit = auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
  assert.equal(audit.conclusion, 'failure');
  assert.match(audit.reason, /missing-job:Analyze \(actions\)/);
});

for (const conclusion of ['failure', 'skipped']) {
  test(`CodeQL audit rejects ${conclusion} of selected Actions analysis`, () => {
    const input = policyInput({ files: [{ filename: '.github/workflows/codeql.yml', status: 'modified' }] });
    const policy = determinePolicy(input);
    const workflows = workflowEvidence(policy);
    workflows.CodeQL.jobs = workflows.CodeQL.jobs.filter((entry) => entry.name !== 'Analyze (actions)');
    workflows.CodeQL.jobs.push(job('Analyze (actions)', 'success', [
      step('Skip unselected language', 'skipped'),
      step('Perform CodeQL Analysis', conclusion),
    ]));
    const audit = auditPolicyRuns({ ...input, policy, currentHeadSha: HEAD_SHA, workflows });
    assert.equal(audit.conclusion, 'failure');
    assert.match(audit.reason, /Analyze \(actions\).*step-not-success:Perform CodeQL Analysis/);
  });
}

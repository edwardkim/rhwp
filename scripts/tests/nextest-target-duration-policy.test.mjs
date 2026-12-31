import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

import {
  assignIntegrationTargets,
  estimateManifestTargetRuntimeProfiles,
  integrationTargetsFromMetadata,
} from "../select-nextest-archive-targets.mjs";
import { collectTargetDurations } from "../collect-nextest-target-durations.mjs";
import { refreshDurationPolicy } from "../refresh-nextest-target-duration-policy.mjs";

const selectorPath = fileURLToPath(new URL("../select-nextest-archive-targets.mjs", import.meta.url));
const policyPath = fileURLToPath(new URL("../../tests/suites/nextest-target-duration-policy.json", import.meta.url));
const repoRoot = fileURLToPath(new URL("../../", import.meta.url));

const policy = {
  schema_version: 1,
  fallback_seconds: 1,
  targets: {
    slow: 9,
    medium: 6,
    fast: 1,
  },
};

test("duration-aware assignment is deterministic and balances four estimated loads", () => {
  const first = assignIntegrationTargets(["fast", "slow", "medium", "new"], policy);
  const second = assignIntegrationTargets(["new", "medium", "fast", "slow"], policy);

  assert.deepEqual(first, second);
  assert.deepEqual(first["integration-b"].targets, ["slow"]);
  assert.deepEqual(first["integration-c"].targets, ["medium"]);
  assert.deepEqual(first["integration-d"].targets, ["fast"]);
  assert.equal(first["integration-b"].estimatedSeconds, 9);
  assert.equal(first["integration-c"].estimatedSeconds, 6);
  assert.equal(first["integration-d"].estimatedSeconds, 1);
  assert.deepEqual(first["integration-e"].targets, ["new"]);
  assert.deepEqual(
    Object.values(first).flatMap((assignment) => assignment.targets).sort(),
    ["fast", "medium", "new", "slow"],
  );
});

test("empty duration profile preserves stable alternating bootstrap assignment", () => {
  const assignments = assignIntegrationTargets(["delta", "alpha", "charlie", "bravo"], {
    schema_version: 1,
    fallback_seconds: 1,
    targets: {},
  });

  assert.deepEqual(assignments["integration-b"].targets, ["alpha"]);
  assert.deepEqual(assignments["integration-c"].targets, ["bravo"]);
  assert.deepEqual(assignments["integration-d"].targets, ["charlie"]);
  assert.deepEqual(assignments["integration-e"].targets, ["delta"]);
});

test("metadata selection uses only root integration targets", () => {
  const targets = integrationTargetsFromMetadata({
    packages: [
      {
        manifest_path: "/repo/Cargo.toml",
        targets: [
          { name: "root-lib", kind: ["lib"] },
          { name: "case-b", kind: ["test"] },
          { name: "case-a", kind: ["test"] },
        ],
      },
      {
        manifest_path: "/repo/crates/helper/Cargo.toml",
        targets: [{ name: "helper-case", kind: ["test"] }],
      },
    ],
  }, "/repo/Cargo.toml");

  assert.deepEqual(targets, ["case-a", "case-b"]);
});

test("CLI consumes streamed cargo metadata without synchronous stdin reads", () => {
  const result = spawnSync(process.execPath, [
    selectorPath,
    "--group", "integration-b",
    "--policy", policyPath,
  ], {
    cwd: repoRoot,
    encoding: "utf8",
    input: JSON.stringify({
      packages: [{
        manifest_path: path.join(repoRoot, "Cargo.toml"),
        targets: [
          { name: "case-b", kind: ["test"] },
          { name: "case-a", kind: ["test"] },
        ],
      }],
    }),
  });

  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, "case-a\n");
  assert.match(result.stderr, /integration_targets=2 selected_targets=1/);
  assert.match(result.stderr, /estimated_wall_seconds=5\.000/);
  assert.match(result.stderr, /max_testcase_seconds=5\.000/);
  assert.match(result.stderr, /parallelism_factor=4/);
});

test("JUnit collection aggregates testcase durations per binary and skips setup suites", () => {
  const durations = collectTargetDurations([
    '<testsuite name="rhwp::issue_1">',
    '<testcase name="first" classname="rhwp::issue_1" time="1.25" />',
    '<testcase name="setup" classname="@setup-script:seed" time="5.00" />',
    '<testcase name="second" classname="rhwp::issue_1" time="0.75" />',
    '<testcase name="third" classname="rhwp::issue_2" time="2.00" />',
  ].join("\n"));

  assert.deepEqual(durations, { issue_1: 2, issue_2: 2 });
});

test("JUnit measurement retains individual testcase and source-case durations", async () => {
  const { collectDurationMeasurement } = await import("../collect-nextest-target-durations.mjs");
  const measurement = collectDurationMeasurement([
    '<testcase name="security_corpus_regression::negative_sweep" classname="rhwp::regression_suite_015" time="9.25" />',
    '<testcase name="security_corpus_regression::positive_sweep" classname="rhwp::regression_suite_015" time="0.75" />',
    '<testcase name="standalone" classname="rhwp::issue_1" time="2.00" />',
  ].join("\n"));

  assert.deepEqual(measurement.targets, { issue_1: 2, regression_suite_015: 10 });
  assert.deepEqual(measurement.cases, { issue_1: 2, security_corpus_regression: 10 });
  assert.deepEqual(measurement.test_cases, {
    "issue_1::standalone": 2,
    "regression_suite_015::security_corpus_regression::negative_sweep": 9.25,
    "regression_suite_015::security_corpus_regression::positive_sweep": 0.75,
  });
});

test("v2 policy uses current suite source composition instead of a historical suite name", async () => {
  const { estimateManifestTargetDurations } = await import("../select-nextest-archive-targets.mjs");
  const fs = await import("node:fs");
  const os = await import("node:os");
  const path = await import("node:path");
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "rhwp-duration-manifest-"));
  try {
    fs.mkdirSync(path.join(root, "tests", "cases"), { recursive: true });
    fs.writeFileSync(path.join(root, "tests", "cases", "heavy.rs"), "#[test] fn one() {}\n");
    fs.writeFileSync(path.join(root, "tests", "cases", "light.rs"), "#[test] fn one() {}\n");
    const estimates = estimateManifestTargetDurations({
      suites: { regression_suite_001: ["tests/cases/heavy.rs", "tests/cases/light.rs"] },
      exceptions: [],
    }, {
      schema_version: 2,
      fallback_seconds_per_test: 60,
      targets: { regression_suite_001: 1 },
      cases: { heavy: 800, light: 5 },
      test_cases: {},
    }, root);
    assert.equal(estimates.get("regression_suite_001"), 805);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("v2 policy exposes max testcase critical path for current suite composition", async () => {
  const fs = await import("node:fs");
  const os = await import("node:os");
  const path = await import("node:path");
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "rhwp-duration-critical-path-"));
  try {
    fs.mkdirSync(path.join(root, "tests", "cases"), { recursive: true });
    fs.writeFileSync(path.join(root, "tests", "cases", "heavy.rs"), "#[test] fn one() {}\n");
    fs.writeFileSync(path.join(root, "tests", "cases", "light.rs"), "#[test] fn one() {}\n");
    const estimates = estimateManifestTargetRuntimeProfiles({
      suites: {
        regression_suite_001: [
          "tests/cases/heavy.rs",
          "tests/cases/light.rs",
        ],
      },
      exceptions: [],
    }, {
      schema_version: 2,
      fallback_seconds_per_test: 60,
      targets: { regression_suite_001: 1 },
      cases: { heavy: 800, light: 5 },
      test_cases: {
        "regression_suite_001::heavy::slow_path": 700,
        "regression_suite_001::heavy::fast_path": 100,
        "regression_suite_001::light::small_path": 5,
      },
    }, root);

    assert.deepEqual(estimates.get("regression_suite_001"), {
      estimatedSeconds: 805,
      maxTestcaseSeconds: 700,
    });
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("v2 assignment separates longest testcase critical paths before filling bulk work", () => {
  const assignments = assignIntegrationTargets([
    "long-a",
    "bulk",
    "long-b",
    "long-c",
  ], {
    schema_version: 2,
    fallback_seconds_per_test: 1,
    parallelism_factor: 4,
    targets: {},
    cases: {},
    test_cases: {},
  }, new Map([
    ["long-a", { estimatedSeconds: 800, maxTestcaseSeconds: 800 }],
    ["long-b", { estimatedSeconds: 800, maxTestcaseSeconds: 800 }],
    ["long-c", { estimatedSeconds: 800, maxTestcaseSeconds: 800 }],
    ["bulk", { estimatedSeconds: 1200, maxTestcaseSeconds: 10 }],
  ]));

  assert.deepEqual(assignments["integration-b"].targets, ["long-a"]);
  assert.deepEqual(assignments["integration-c"].targets, ["long-b"]);
  assert.deepEqual(assignments["integration-d"].targets, ["long-c"]);
  assert.equal(assignments["integration-b"].estimatedSeconds, 800);
  assert.equal(assignments["integration-b"].maxTestcaseSeconds, 800);
  assert.equal(assignments["integration-b"].estimatedWallSeconds, 800);
  assert.equal(assignments["integration-c"].estimatedWallSeconds, 800);
  assert.equal(assignments["integration-d"].estimatedWallSeconds, 800);
  assert.deepEqual(assignments["integration-e"].targets, ["bulk"]);
  assert.equal(assignments["integration-e"].estimatedWallSeconds, 300);
});

test("v2 assignment fills critical-path slack to avoid a one-target archive", () => {
  const assignments = assignIntegrationTargets([
    "critical",
    "long-b",
    "long-c",
    "bulk-a",
    "bulk-b",
    "bulk-c",
    "bulk-d",
    "long-d",
  ], {
    schema_version: 2,
    fallback_seconds_per_test: 1,
    parallelism_factor: 4,
    targets: {},
    cases: {},
    test_cases: {},
  }, new Map([
    ["critical", { estimatedSeconds: 900, maxTestcaseSeconds: 800 }],
    ["long-b", { estimatedSeconds: 800, maxTestcaseSeconds: 650 }],
    ["long-c", { estimatedSeconds: 800, maxTestcaseSeconds: 550 }],
    ["long-d", { estimatedSeconds: 800, maxTestcaseSeconds: 450 }],
    ["bulk-a", { estimatedSeconds: 500, maxTestcaseSeconds: 10 }],
    ["bulk-b", { estimatedSeconds: 500, maxTestcaseSeconds: 10 }],
    ["bulk-c", { estimatedSeconds: 500, maxTestcaseSeconds: 10 }],
    ["bulk-d", { estimatedSeconds: 500, maxTestcaseSeconds: 10 }],
  ]));

  const estimatedSeconds = Object.values(assignments)
    .map((assignment) => assignment.estimatedSeconds);
  assert.deepEqual(assignments["integration-b"].targets, ["bulk-d", "critical"]);
  assert.equal(Math.max(...estimatedSeconds) - Math.min(...estimatedSeconds), 100);
  assert.equal(assignments["integration-b"].estimatedWallSeconds, 800);
});

test("policy refresh accepts one successful B, C, and D measurement", () => {
  const refreshed = refreshDurationPolicy({
    schema_version: 1,
    fallback_seconds: 1,
    targets: { existing: 3 },
  }, [
    { schema_version: 1, archive_label: "b", run_id: "10", ref: "refs/heads/devel", sha: "same-sha", targets: { beta: 4 } },
    { schema_version: 1, archive_label: "c", run_id: "10", ref: "refs/heads/devel", sha: "same-sha", targets: { alpha: 2 } },
    { schema_version: 1, archive_label: "d", run_id: "10", ref: "refs/heads/devel", sha: "same-sha", targets: { delta: 1 } },
  ]);

  assert.deepEqual(refreshed.targets, { alpha: 2, beta: 4, delta: 1, existing: 3 });
  assert.deepEqual(refreshed.measurement_sources, {
    b: { run_id: "10", ref: "refs/heads/devel", sha: "same-sha" },
    c: { run_id: "10", ref: "refs/heads/devel", sha: "same-sha" },
    d: { run_id: "10", ref: "refs/heads/devel", sha: "same-sha" },
  });
});

test("v2 policy refresh preserves the wall-clock parallelism factor", () => {
  const refreshed = refreshDurationPolicy({
    schema_version: 2,
    fallback_seconds_per_test: 60,
    parallelism_factor: 3,
    targets: {},
    cases: {},
    test_cases: {},
  }, [
    {
      schema_version: 2,
      archive_label: "b",
      run_id: "10",
      ref: "refs/heads/devel",
      sha: "same-sha",
      targets: { regression_suite_001: 3 },
      cases: { heavy: 3 },
      test_cases: { "regression_suite_001::heavy::slow": 3 },
    },
    {
      schema_version: 2,
      archive_label: "c",
      run_id: "10",
      ref: "refs/heads/devel",
      sha: "same-sha",
      targets: { regression_suite_002: 2 },
      cases: { medium: 2 },
      test_cases: { "regression_suite_002::medium::middle": 2 },
    },
    {
      schema_version: 2,
      archive_label: "d",
      run_id: "10",
      ref: "refs/heads/devel",
      sha: "same-sha",
      targets: { regression_suite_003: 1 },
      cases: { light: 1 },
      test_cases: { "regression_suite_003::light::small": 1 },
    },
  ]);

  assert.equal(refreshed.parallelism_factor, 3);
  assert.deepEqual(refreshed.test_cases, {
    "regression_suite_001::heavy::slow": 3,
    "regression_suite_002::medium::middle": 2,
    "regression_suite_003::light::small": 1,
  });
});

test("v2 policy keeps its source-case model when a trusted v1 artifact is reused", () => {
  const policy = {
    schema_version: 2,
    fallback_seconds_per_test: 60,
    targets: {},
    cases: {},
    test_cases: {},
  };
  const measurements = ["b", "c", "d"].map((archive_label) => ({
    schema_version: 1,
    archive_label,
    run_id: "10",
    ref: "refs/heads/devel",
    sha: "same-sha",
    targets: { regression_suite_001: 4 },
  }));
  assert.deepEqual(refreshDurationPolicy(policy, measurements), policy);
});

test("policy refresh rejects empty or mismatched B/C/D measurements", () => {
  const basePolicy = { schema_version: 1, fallback_seconds: 1, targets: {} };
  assert.throws(
    () => refreshDurationPolicy(basePolicy, [
      { schema_version: 1, archive_label: "b", run_id: "10", ref: "refs/heads/devel", sha: "same-sha", targets: {} },
      { schema_version: 1, archive_label: "c", run_id: "10", ref: "refs/heads/devel", sha: "same-sha", targets: { alpha: 2 } },
      { schema_version: 1, archive_label: "d", run_id: "10", ref: "refs/heads/devel", sha: "same-sha", targets: { delta: 1 } },
    ]),
    /must contain target durations: b/,
  );
  assert.throws(
    () => refreshDurationPolicy(basePolicy, [
      { schema_version: 1, archive_label: "b", run_id: "10", ref: "refs/heads/devel", sha: "first", targets: { beta: 4 } },
      { schema_version: 1, archive_label: "c", run_id: "10", ref: "refs/heads/devel", sha: "second", targets: { alpha: 2 } },
      { schema_version: 1, archive_label: "d", run_id: "10", ref: "refs/heads/devel", sha: "first", targets: { delta: 1 } },
    ]),
    /identical run, ref, and sha provenance/,
  );
});


test("#8267 current Cargo targets form four nonempty disjoint deterministic archives", async (t) => {
  const { readFileSync, writeFileSync, mkdtempSync, rmSync } = await import("node:fs");
  const { tmpdir } = await import("node:os");
  const directory = mkdtempSync(path.join(tmpdir(), "archive-e-contract-"));
  t.after(() => rmSync(directory, { recursive: true, force: true }));
  const manifestPath = path.join(directory, "manifest.json");
  const { deriveManifest } = await import("../rust-test-suite-manifest.mjs");
  const metadata = spawnSync("cargo", ["metadata", "--no-deps", "--format-version", "1"], {
    cwd: repoRoot, encoding: "utf8", timeout: 60000,
  });
  assert.equal(metadata.status, 0, metadata.stderr);
  const targets = integrationTargetsFromMetadata(JSON.parse(metadata.stdout), path.join(repoRoot, "Cargo.toml"));
  const currentPolicy = JSON.parse(readFileSync(policyPath, "utf8"));
  const manifest = deriveManifest(repoRoot);
  writeFileSync(manifestPath, JSON.stringify(manifest));
  const estimates = estimateManifestTargetRuntimeProfiles(manifest, currentPolicy, repoRoot);
  const assignment = assignIntegrationTargets(targets, currentPolicy, estimates);
  assert.deepEqual(Object.keys(assignment), ["integration-b", "integration-c", "integration-d", "integration-e"]);
  const assigned = Object.values(assignment).flatMap(group => group.targets);
  assert.equal(new Set(assigned).size, assigned.length, "no target is tested twice");
  assert.deepEqual([...assigned].sort(), [...targets].sort(), "no target is omitted");
  assert.ok(Object.values(assignment).every(group => group.targets.length > 0));
  assert.deepEqual(assignment, assignIntegrationTargets([...targets].reverse(), currentPolicy, estimates));
  for (const [group, expected] of Object.entries(assignment)) {
    const result = spawnSync(process.execPath, [selectorPath, "--group", group,
      "--policy", policyPath, "--manifest", manifestPath], {
      cwd: repoRoot, encoding: "utf8", input: metadata.stdout, timeout: 60000,
    });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.trim().split("\n"), expected.targets);
  }
});


for (const schema of [1, 2]) {
  test(`#8272 refresh CLI consumes complete three/four archive reports (schema ${schema})`, async t => {
    const fs = await import("node:fs");
    const { tmpdir } = await import("node:os");
    const directory = fs.mkdtempSync(path.join(tmpdir(), "duration-refresh-cli-"));
    t.after(() => fs.rmSync(directory, { recursive: true, force: true }));
    const cli = fileURLToPath(new URL("../refresh-nextest-target-duration-policy.mjs", import.meta.url));
    const inputPolicy = schema === 1
      ? { schema_version: 1, fallback_seconds: 1, targets: {} }
      : { schema_version: 2, fallback_seconds_per_test: 1, parallelism_factor: 4,
        targets: {}, cases: {}, test_cases: {} };
    const policyFile = path.join(directory, "policy.json");
    fs.writeFileSync(policyFile, JSON.stringify(inputPolicy));
    for (const label of ["b", "c", "d", "e", "f"]) {
      const target = `target_${label}`;
      const report = { schema_version: schema, archive_label: label, run_id: "123",
        ref: "refs/pull/8188/merge", sha: "a".repeat(40), targets: { [target]: 2 } };
      if (schema === 2) Object.assign(report, { cases: { [target]: 2 }, test_cases: { [`${target}::works`]: 2 } });
      fs.writeFileSync(path.join(directory, `${label}.json`), JSON.stringify(report));
    }
    function run(labels, suffix) {
      const output = path.join(directory, `output-${suffix}.json`);
      const result = spawnSync(process.execPath, [cli, "--policy", policyFile,
        ...labels.flatMap(label => ["--measurement", path.join(directory, `${label}.json`)]),
        "--output", output], { encoding: "utf8", timeout: 30000 });
      return { result, output };
    }
    for (const labels of [["b", "c", "d"], ["b", "c", "d", "e"]]) {
      const { result, output } = run(labels, labels.join(""));
      assert.equal(result.status, 0, result.stderr);
      const actual = JSON.parse(fs.readFileSync(output, "utf8"));
      assert.deepEqual(Object.keys(actual.measurement_sources), labels);
      assert.deepEqual(Object.keys(actual.targets), labels.map(label => `target_${label}`));
      if (labels.includes("e")) assert.equal(actual.targets.target_e, 2);
    }
    for (const [index, labels] of [["b", "c"], ["b", "c", "e"],
      ["b", "c", "d", "d"], ["b", "c", "d", "f"], ["b", "c", "d", "e", "f"]].entries()) {
      const { result, output } = run(labels, `rejected-${index}`);
      assert.notEqual(result.status, 0, JSON.stringify(labels));
      assert.equal(fs.existsSync(output), false, "invalid reports cannot publish a policy");
    }
  });
}

test("build-aware placement preserves the runtime ceiling and the exact target set", () => {
  const p = {
    schema_version: 2, fallback_seconds_per_test: 1, parallelism_factor: 4,
    cases: {}, test_cases: {}, targets: {},
  };
  const targets = Array.from({ length: 16 }, (_, i) => "test_" + i);
  const estimates = new Map(targets.map((name, i) => [name, {
    estimatedSeconds: i < 4 ? 400 : 1, maxTestcaseSeconds: i < 4 ? 100 : 1,
  }]));
  const original = assignIntegrationTargets(targets, p, estimates);
  const weighted = new Map([...estimates].map(([name, runtime], i) =>
    [name, { ...runtime, compileWeight: i < 4 || i % 4 === 0 ? 100 : 10 }]));
  const plan = assignIntegrationTargets(targets, p, weighted);
  assert.deepEqual(plan, assignIntegrationTargets([...targets].reverse(), p, weighted));
  const groups = Object.values(plan);
  assert.deepEqual(groups.flatMap(g => g.targets).sort(), [...targets].sort());
  assert.ok(groups.every(g => g.targets.length === 4));
  assert.ok(Math.max(...groups.map(g => g.estimatedWallSeconds))
    <= Math.max(...Object.values(original).map(g => g.estimatedWallSeconds)));
  assert.equal(groups.reduce((sum, g) => sum + g.compileWeight, 0), 790);
  assert.ok(Math.max(...groups.map(g => g.compileWeight)) <= 220);
  weighted.set(targets[0], estimates.get(targets[0]));
  assert.deepEqual(assignIntegrationTargets(targets, p, weighted), original);
});

test("28 equally weighted suites and 20 small binaries divide evenly among four workers", () => {
  const policy = { schema_version: 2, fallback_seconds_per_test: 1, parallelism_factor: 4,
    cases: {}, test_cases: {}, targets: {} };
  const targets = Array.from({ length: 48 }, (_, i) => "bin_" + i);
  const times = new Map(targets.map((name, i) => [name, {
    estimatedSeconds: i < 28 ? 200 : 1, maxTestcaseSeconds: i < 28 ? 10 : 1,
  }]));
  const weights = new Map(targets.map((name, i) => [name, {
    ...times.get(name), compileWeight: i < 28 ? 200 : 1,
  }]));
  const groups = Object.values(assignIntegrationTargets(targets, policy, weights));
  assert.deepEqual(groups.map(g => g.targets.length), [12, 12, 12, 12]);
  assert.deepEqual(groups.map(g => g.compileWeight), [1405, 1405, 1405, 1405]);
});

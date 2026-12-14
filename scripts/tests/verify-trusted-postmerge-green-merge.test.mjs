import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { classifyReviewOnlyCommit, fullLaneWorkflowJobsAreGreen } from "../verify-trusted-postmerge-ci-reuse.mjs";

const base = "b".repeat(40);
const code = "c".repeat(40);
const bridge = "d".repeat(40);
const head = "e".repeat(40);
const workflows = ["ci.yml", "codeql.yml", "render-diff.yml", "adapter-diff.yml", "proptest-roundtrip.yml"];
const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;
const scripts = new Map(workflows.map(name => {
  const text = readFileSync(new URL(`../../.github/workflows/${name}`, import.meta.url), "utf8");
  const blocks = [...text.matchAll(/^          script: \|\n((?:            .*\n|\n)+)/gm)];
  const source = blocks.map(match => match[1].replace(/^ {12}/gm, ""))
    .find(block => block.includes("const reviewOnlyCandidates = []"));
  assert.ok(source, `preflight script missing: ${name}`);
  return [name, source];
}));

async function preflight(name, options = {}) {
  const pr = { number: 6990, created_at: "2026-09-10T09:00:00Z",
    base: { ref: "devel", sha: base },
    head: { sha: head, ref: "review/6990", repo: { id: 123 } } };
  const docs = { filename: "mydocs/orders/20260910.md", status: "modified" };
  const source = { filename: "src/lib.rs", status: "modified" };
  const commits = [
    { sha: code, parents: [{ sha: "a".repeat(40) }], files: [source] },
    { sha: bridge, parents: [{ sha: code }, { sha: base }], files: [docs] },
    { sha: head, parents: [{ sha: bridge }], files: [docs] },
  ];
  const candidate = options.olderCandidate ? code : bridge;
  const runs = [{ id: 10, path: `.github/workflows/${name}`, event: "pull_request",
    head_sha: candidate, head_branch: pr.head.ref, head_repository: pr.head.repo,
    created_at: "2026-09-10T10:00:00Z", run_started_at: "2026-09-10T10:00:00Z",
    status: "completed", conclusion: "success" }];
  const names = name === "ci.yml" ? ["Build & Test"]
    : name === "codeql.yml" ? ["Analyze (javascript-typescript)", "Analyze (python)", "Analyze (rust)", "Analyze (actions)"]
    : name === "render-diff.yml" ? ["Canvas visual diff"] : [];
  const jobs = names.map((name, index) => ({ id: index + 100, name, status: "completed", conclusion: "success",
    started_at: "2026-09-10T10:01:00Z",
    steps: [{ name: `Render Diff identity PR #6990 base ${base}`, status: "completed", conclusion: "success" }] }));
  const checks = [{ id: 200, name: "CodeQL", app: { slug: "github-advanced-security" }, head_sha: candidate,
    started_at: "2026-09-10T10:01:00Z", status: "completed", conclusion: "success" }];
  const files = [source, docs];
  options.mutate?.({ commits, runs, jobs, checks, files, pr });
  // 완전한 목록을 반환하는 API 표본이므로 정책 변경 반례에도 실제 변경 수를 제공한다.
  pr.changed_files = files.length;
  const outputs = {};
  const requested = [];
  const listWorkflowRuns = async args => {
    requested.push(args);
    const rows = runs.filter(run => !args.head_sha || args.head_sha === run.head_sha);
    const offset = ((args.page || 1) - 1) * args.per_page;
    const data = { total_count: rows.length, workflow_runs: rows.slice(offset, offset + args.per_page) };
    options.page?.(args, data);
    return { data };
  };
  const github = { rest: {
    pulls: { listFiles: "files", listCommits: "commits" },
    actions: { listWorkflowRuns, listJobsForWorkflowRun: "jobs" },
    checks: { listForRef: "checks" },
    repos: { getCommit: "commitDetail" },
  }, paginate: async (method, args, mapPage) => {
    if (method === "commitDetail") {
      assert.equal(args.per_page, 100);
      const detail = commits.find(commit => commit.sha === args.ref);
      return mapPage({ data: detail });
    }
    if (method === "files") return files;
    if (method === "commits") return commits;
    if (method === listWorkflowRuns) {
      requested.push(args);
      return options.recent ?? runs.filter(run => !args.head_sha || args.head_sha === run.head_sha);
    }
    if (method === "jobs") return jobs;
    if (method === "checks") return checks.filter(check => check.head_sha === args.ref);
    throw new Error(`Unexpected API ${method}`);
  } };
  const warnings = [];
  await new AsyncFunction("github", "context", "core", scripts.get(name))(github,
    { eventName: "pull_request", repo: { owner: "edwardkim", repo: "rhwp" }, payload: { pull_request: pr } },
    { setOutput: (key, value) => { outputs[key] = value; }, info: () => {}, warning: message => warnings.push(message) });
  return { outputs, requested, warnings };
}
const reused = (name, outputs) => name === "adapter-diff.yml" ? outputs.adapter_required === "false" : outputs.fast_pass === "true";
for (const name of workflows) {
  test(`#6990 ${name}: green base-update merge remains a candidate behind docs`, async () => {
    const { outputs, warnings } = await preflight(name);
    assert.equal(reused(name, outputs), true, JSON.stringify({ outputs, warnings }));
    assert.equal(outputs.base_merge_sha, undefined);
    assert.deepEqual(warnings, []);
  });
  test(`${name}: earlier green source still requires independent merge-tree proof`, async () => {
    const { outputs } = await preflight(name, { olderCandidate: true });
    assert.equal(name === "adapter-diff.yml" ? outputs.adapter_required : outputs.fast_pass, "pending-base-merge-tree", JSON.stringify(outputs));
    assert.equal(outputs.candidate_sha, code);
    assert.equal(outputs.base_merge_sha, bridge);
  });
  for (const [label, mutate] of [
    ["failed merge run", data => { data.runs[0].conclusion = "failure"; }],
    ["cancelled merge run", data => { data.runs[0].conclusion = "cancelled"; }],
    ["pending merge run", data => { data.runs[0].status = "in_progress"; data.runs[0].conclusion = null; }],
    ["missing merge run", data => { data.runs.length = 0; }],
    ["wrong repository", data => { data.runs[0].head_repository = { id: 999 }; }],
    ["wrong branch", data => { data.runs[0].head_branch = "unrelated"; }],
    ["code tail", data => { data.commits[2].files = [{ filename: "src/new.rs", status: "added" }]; }],
    ["disconnected tail", data => { data.commits[2].parents[0].sha = "f".repeat(40); }],
    ["wrong base", data => { data.pr.base.sha = "f".repeat(40); }],
    ["second bridge", data => { data.commits[0].parents.push({ sha: base }); }],
    ["execution policy change", data => { data.files.push({ filename: `.github/workflows/${name}`, status: "modified" }); }],
  ]) {
    test(`${name}: fail closed on ${label}`, async () => {
      const { outputs } = await preflight(name, { mutate });
      assert.equal(reused(name, outputs), false, JSON.stringify(outputs));
    });
  }
}

test("Render Diff merge candidate must match current base, not a prior base", async () => {
  const { outputs } = await preflight("render-diff.yml", { mutate: data => {
    data.jobs[0].steps[0].name = `Render Diff identity PR #6990 base ${"a".repeat(40)}`;
  } });
  assert.equal(outputs.fast_pass, "false");
  assert.equal(outputs.reason, "canvas-visual-diff-identity-mismatch");
});

for (const [name, required] of Object.entries({
  "ci.yml": ["CI preflight", "Build & Test", "Lint (fmt, clippy, WASM check)"],
  "codeql.yml": ["CodeQL preflight", "Analyze (javascript-typescript)", "Analyze (python)", "Analyze (rust)", "Analyze (actions)"],
  "adapter-diff.yml": ["adapter inter-diff preflight", "adapter inter-diff"],
  "proptest-roundtrip.yml": ["Proptest preflight", "prop roundtrip"],
})) {
  test(`${name}: required worker evidence rejects missing, skipped, duplicate and non-green jobs`, () => {
    const jobs = required.map(name => ({ name, status: "completed", conclusion: "success" }));
    assert.equal(fullLaneWorkflowJobsAreGreen(name, jobs), true);
    assert.equal(fullLaneWorkflowJobsAreGreen(name, jobs.slice(1)), false);
    assert.equal(fullLaneWorkflowJobsAreGreen(name, [...jobs, jobs[0]]), false);
    for (const conclusion of ["skipped", "neutral", "failure", "cancelled"]) {
      assert.equal(fullLaneWorkflowJobsAreGreen(name, [{ ...jobs[0], conclusion }, ...jobs.slice(1)]), false);
    }
    assert.equal(fullLaneWorkflowJobsAreGreen(name, [{ ...jobs[0], status: "in_progress" }, ...jobs.slice(1)]), false);
  });
}
test("a source rename into mydocs is not review-only evidence", () => {
  assert.equal(classifyReviewOnlyCommit({ sha: head, parents: [{ sha: bridge }],
    files: [{ filename: "mydocs/a.md", previous_filename: "src/lib.rs", status: "renamed" }] }).kind, "code");
});


test('CodeQL full-lane reuse rejects legacy coverage and failed or skipped Actions', () => {
  const legacy = ['CodeQL preflight', 'Analyze (javascript-typescript)', 'Analyze (python)', 'Analyze (rust)']
    .map(name => ({ name, status: 'completed', conclusion: 'success' }));
  assert.equal(fullLaneWorkflowJobsAreGreen('codeql.yml', legacy), false);
  for (const conclusion of ['skipped', 'failure', 'neutral']) {
    assert.equal(fullLaneWorkflowJobsAreGreen('codeql.yml', [...legacy,
      { name: 'Analyze (actions)', status: 'completed', conclusion },
    ]), false);
  }
});

// 49302795100에서 관측한 1,000번째 실행(#9464)과 14초 앞선 범위 밖 성공(#9410).
const boundary = { path: ".github/workflows/ci.yml", event: "pull_request", head_branch: "task/8701-native-cell-save",
  head_repository: { id: 1210487551 }, status: "completed", conclusion: "success", id: 46016568047, created_at: "2026-11-27T14:30:38Z",
  head_sha: "a62f0eecdaf414f54fb9d26eff460d35f7b0d3d2" };
const hidden = { id: 46016530995, created_at: "2026-11-27T14:30:24Z",
  head_sha: "ca4f86f2661c31c4e5d916fe0cdafa54f51925d9" };
const recent = Array.from({ length: 999 }, (_, i) => ({ ...boundary, id: i + 101, head_sha: base }));

for (const [label, candidate, visible, match, fallback] of [
  ["#9464 at cutoff", boundary, true, true, true],
  ["#9410 outside window", hidden, false, false, true],
  ["same second outside window", { ...hidden, created_at: boundary.created_at }, false, false, true],
  ["newer than cutoff", { ...hidden, created_at: "2026-11-27T14:30:39Z" }, false, true, false],
]) {
  test("CI reuse window: " + label, async () => {
    const window = [...recent, boundary];
    const { outputs, requested, warnings } = await preflight("ci.yml", {
      mutate({ commits, runs }) {
        commits[1].sha = commits[2].parents[0].sha = candidate.head_sha;
        Object.assign(runs[0], { id: candidate.id, head_sha: candidate.head_sha, created_at: candidate.created_at });
        if (visible) window[999] = runs[0];
      },
      page(args, data) {
        if (args.head_sha) return;
        data.total_count = 2500;
        data.workflow_runs = [boundary];
      },
      recent: window,
    });
    assert.deepEqual(warnings, []);
    assert.equal(outputs.fast_pass, String(match));
    assert.equal(requested.some(args => !args.head_sha && !args.page), fallback);
    assert.equal(requested.filter(args => args.page === 1000 && args.per_page === 1).length, 1);
    assert.ok(requested.every(args => args.workflow_id === "ci.yml" && args.event === "pull_request"));
  });
}

for (const total of [1, 999, 1000]) {
  test("CI reuse window: " + total + " runs", async () => {
    const { outputs, requested } = await preflight("ci.yml", {
      page(args, data) {
        if (args.head_sha) return;
        data.total_count = total;
        if (total === 1000) data.workflow_runs = [{ ...boundary, id: 1, created_at: "2026-09-01T00:00:00Z" }];
      },
    });
    assert.equal(outputs.fast_pass, "true");
    assert.deepEqual(requested.map(args => args.head_sha ?? args.page), [head, bridge, 1000]);
  });
}

for (const [label, stage, corrupt] of [
  ["missing total", head, data => delete data.total_count],
  ["short page", bridge, data => data.total_count++],
  ["incomplete search", bridge, data => { data.incomplete_results = true; }],
  ["wrong SHA", bridge, data => { data.workflow_runs[0].head_sha = head; }],
  ["duplicate run", bridge, data => { data.total_count = data.workflow_runs.push(data.workflow_runs[0]); }],
  ["missing timestamp", bridge, data => delete data.workflow_runs[0].created_at],
  ["page error", 1000, () => { throw new Error("unavailable"); }],
  ["missing boundary", 1000, data => { data.total_count = 1000; }],
  ["inconsistent count", 1000, data => { data.total_count = 0; }],
  ["invalid timestamp", 1000, data => { data.total_count = 1000; data.workflow_runs = [{ id: 1 }]; }],
  ["truncated fallback", 1000, data => { data.total_count = 1000; data.workflow_runs = [boundary]; }],
]) {
  test("CI reuse must run Full CI on " + label, async () => {
    const { outputs } = await preflight("ci.yml", {
      page(args, data) { if ((args.head_sha ?? args.page) === stage) corrupt(data); },
    });
    assert.equal(outputs.fast_pass, "false");
    assert.equal(outputs.reason, "preflight-error");
  });
}

for (const [label, mutate, expected] of [
  ["newer failure", ({ runs }) => runs.push({ ...runs[0], id: 11, created_at: "2026-09-10T10:10:00Z", conclusion: "failure" }), "false"],
  ["newer pending", ({ runs }) => runs.push({ ...runs[0], id: 11, created_at: "2026-09-10T10:10:00Z", status: "queued" }), "false"],
  ["before PR", ({ runs }) => { runs[0].created_at = "2026-09-10T08:00:00Z"; }, "false"],
  ["missing build", ({ jobs }) => { jobs.length = 0; }, "false"],
  ["pending build", ({ jobs }) => { jobs[0].status = "in_progress"; }, "false"],
  ["latest build failed", ({ jobs }) => jobs.push({ ...jobs[0], id: 101, started_at: "2026-09-10T10:10:00Z", conclusion: "failure" }), "false"],
  ["pending head with green parent", ({ runs }) => runs.push({ ...runs[0], head_sha: head, id: 11, status: "queued" }), "true"],
  ["failed head blocks green parent", ({ runs }) => runs.push({ ...runs[0], head_sha: head, id: 11, conclusion: "failure" }), "false"],
]) {
  test("CI reuse keeps prior decision: " + label, async () => {
    const { outputs, warnings } = await preflight("ci.yml", { mutate });
    assert.deepEqual(warnings, []);
    assert.equal(outputs.fast_pass, expected);
  });
}

test("CI reuse resolves equal timestamps in original list order even below 1,000", async () => {
  const { outputs, requested, warnings } = await preflight("ci.yml", {
    mutate({ runs }) { runs.unshift({ ...runs[0], id: 11, conclusion: "failure" }); },
    page(args, data) { if (args.head_sha === bridge) data.workflow_runs.reverse(); },
  });
  assert.deepEqual(warnings, []);
  assert.equal(outputs.reason, "workflow-not-success:failure");
  assert.deepEqual(requested.map(args => args.head_sha ?? args.page ?? "all"), [head, bridge, 1000, "all"]);
});

for (const field of ["head_branch", "head_repository", "path", "event", "status", "conclusion"]) {
  for (const fallback of [false, true]) {
    test("CI reuse rejects missing " + field + (fallback ? " in original window" : " in SHA result"), async () => {
      const { outputs } = await preflight("ci.yml", {
        mutate({ runs }) {
          runs.push({ ...runs[0], id: 11, conclusion: "failure" });
          if (fallback) delete runs[1][field];
        },
        page(args, data) {
          if (args.head_sha !== bridge) return;
          const newer = { ...data.workflow_runs[1] };
          if (fallback) newer[field] = data.workflow_runs[0][field];
          else delete newer[field];
          data.workflow_runs[1] = newer;
        },
      });
      assert.equal(outputs.fast_pass, "false");
      assert.equal(outputs.reason, "preflight-error");
    });
  }
}

test("CI reuse never matches two deleted repositories", async () => {
  const { outputs } = await preflight("ci.yml", {
    mutate({ pr, runs }) { pr.head.repo = runs[0].head_repository = null; },
  });
  assert.equal(outputs.fast_pass, "false");
});

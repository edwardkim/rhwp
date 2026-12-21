'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');

const {
  classifyChanges,
  isFrontendOnlyChange,
  runCli,
} = require('../ci-impact-classifier.cjs');

const FIXTURE_PATH = path.join(
  __dirname,
  'fixtures',
  'ci-impact-classifier-prs.json',
);
const HISTORICAL_PRS = JSON.parse(fs.readFileSync(FIXTURE_PATH, 'utf8'));
const REGRESSION_FIXTURE_PATHS = [
  'ci-impact-classifier-output-adapters.json',
  'ci-impact-classifier-render-boundaries.json',
];
const REGRESSION_FIXTURES = REGRESSION_FIXTURE_PATHS.flatMap((filename) => JSON.parse(
  fs.readFileSync(path.join(__dirname, 'fixtures', filename), 'utf8'),
));
const REPOSITORY_ROOT = path.join(__dirname, '..', '..');
const CLI_ROOT = path.join(REPOSITORY_ROOT, 'src', 'cli');
const OUTPUT_ADAPTER_ROOT = path.join(REPOSITORY_ROOT, 'src', 'cli', 'outputs');

function rustFilesUnder(directory) {
  return fs.readdirSync(directory, { withFileTypes: true })
    .flatMap((entry) => {
      const entryPath = path.join(directory, entry.name);
      if (entry.isDirectory()) return rustFilesUnder(entryPath);
      if (!entry.isFile() || !entry.name.endsWith('.rs')) return [];
      return [path.relative(REPOSITORY_ROOT, entryPath).split(path.sep).join('/')];
    });
}

function callsPageRenderer(source) {
  // 기존 DocumentCore 호출과 명령별 글꼴 snapshot을 재사용하는 Native PNG 호출을
  // 함께 확인한다. NativePngExporter 생성만으로는 실제 페이지 replay를 입증하지 않는다.
  return /\.render_page_(?:svg|html|canvas|to_canvas|png_native)/.test(source)
    || (/\bNativePngExporter::(?:new|system_defaults)\s*\(/.test(source)
        && /\.render_page\s*\(/.test(source));
}

function directPageRendererCallers() {
  return rustFilesUnder(CLI_ROOT).filter((filename) => callsPageRenderer(
    fs.readFileSync(path.join(REPOSITORY_ROOT, filename), 'utf8'),
  ));
}

test('renderer discovery includes the Native PNG snapshot replay and excludes construction alone', () => {
  assert.equal(callsPageRenderer('core.render_page_png_native(0)'), true);
  for (const constructor of ['new(profile, options)', 'system_defaults()']) {
    assert.equal(callsPageRenderer(`let exporter = NativePngExporter::${constructor};
exporter.render_page(&core, page)`), true);
    assert.equal(callsPageRenderer(`let exporter = NativePngExporter::${constructor};`), false);
  }
  assert.equal(callsPageRenderer('let exporter = PdfExporter::new(); exporter.render_page(&core, page)'), false);
  assert.equal(callsPageRenderer('exporter.render_page(&core, page)'), false);
});

for (const fixture of HISTORICAL_PRS) {
  test(`historical PR #${fixture.pr}: ${fixture.title}`, () => {
    assert.deepEqual(
      classifyChanges({ eventName: 'pull_request', files: fixture.files }),
      fixture.expected,
    );
  });
}

for (const fixture of REGRESSION_FIXTURES) {
  test(`regression fixture: ${fixture.title}`, () => {
    assert.deepEqual(
      classifyChanges({ eventName: 'pull_request', files: fixture.files }),
      fixture.expected,
    );
  });
}

test('review-only changes require no code worker', () => {
  assert.deepEqual(
    classifyChanges({
      eventName: 'pull_request',
      files: [
        { filename: 'mydocs/orders/20260802.md', status: 'modified' },
        { filename: 'README.md', status: 'modified' },
      ],
    }),
    {
      rust_required: 'false',
      frontend_mode: 'none',
      frontend_canvas_required: 'false',
      render_required: 'false',
      native_skia_required: 'false',
      codeql_languages: 'none',
      classification_status: 'classified',
      classifier_version: '9',
      reason: 'classified:review-only',
    },
  );
});

test('mixed Studio package and Rust changes union modes and CodeQL languages', () => {
  assert.deepEqual(
    classifyChanges({
      eventName: 'pull_request',
      files: [
        { filename: 'rhwp-studio/src/hwpctl/action.ts', status: 'modified' },
        { filename: 'src/parser/hwpx/mod.rs', status: 'modified' },
      ],
    }),
    {
      rust_required: 'true',
      frontend_mode: 'package',
      frontend_canvas_required: 'false',
      render_required: 'false',
      native_skia_required: 'false',
      codeql_languages: 'javascript-typescript,rust',
      classification_status: 'classified',
      classifier_version: '9',
      reason: 'classified:rust+studio-package',
    },
  );
});

test('Rust renderer changes require Rust, Native Skia, Canvas, and Rust CodeQL', () => {
  const result = classifyChanges({
    eventName: 'pull_request',
    files: [{ filename: 'src/renderer/layout/table.rs', status: 'modified' }],
  });

  assert.equal(result.rust_required, 'true');
  assert.equal(result.frontend_mode, 'none');
  assert.equal(result.render_required, 'true');
  assert.equal(result.native_skia_required, 'true');
  assert.equal(result.codeql_languages, 'rust');
  assert.equal(result.classification_status, 'classified');
});

test('every CLI output adapter belongs to one explicit impact bucket', () => {
  const buckets = {
    renderAndNative: [
      'src/cli/outputs/mod.rs',
      'src/cli/outputs/pdf.rs',
    ],
    nativeOnly: [
      'src/cli/outputs/raster.rs',
      'src/cli/outputs/sixel.rs',
      'src/cli/outputs/kitty.rs',
    ],
    plainRust: [
      'src/cli/outputs/doclang.rs',
      'src/cli/outputs/preview.rs',
      'src/cli/outputs/tabular.rs',
      'src/cli/outputs/text.rs',
      'src/cli/outputs/vector.rs',
    ],
  };
  const expected = Object.values(buckets).flat();
  assert.equal(
    new Set(expected).size,
    expected.length,
    'CLI output impact buckets must be disjoint',
  );
  assert.deepEqual(
    rustFilesUnder(OUTPUT_ADAPTER_ROOT).sort(),
    expected.sort(),
    'new or moved CLI output adapters require an explicit impact bucket',
  );

  for (const [filename, renderRequired, nativeSkiaRequired, reason] of [
    ...buckets.renderAndNative.map((filename) => (
      [filename, 'true', 'true', 'classified:rust-render']
    )),
    ...buckets.nativeOnly.map((filename) => (
      [filename, 'false', 'true', 'classified:native-skia-rust']
    )),
    ...buckets.plainRust.map((filename) => (
      [filename, 'false', 'false', 'classified:rust']
    )),
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.rust_required, 'true', filename);
    assert.equal(result.frontend_mode, 'none', filename);
    assert.equal(result.render_required, renderRequired, filename);
    assert.equal(result.native_skia_required, nativeSkiaRequired, filename);
    assert.equal(result.codeql_languages, 'rust', filename);
    assert.equal(result.classification_status, 'classified', filename);
    assert.equal(result.classifier_version, '9', filename);
    assert.equal(result.reason, reason, filename);
  }
});

test('every direct CLI page renderer caller has an explicit workflow-consumer decision', () => {
  const buckets = {
    nativeConsumer: [
      'src/cli/outputs/raster.rs',
    ],
    notWorkflowConsumer: [
      'src/cli/commands/caption_validation.rs',
      'src/cli/outputs/vector.rs',
    ],
  };
  const expected = Object.values(buckets).flat();
  assert.equal(
    new Set(expected).size,
    expected.length,
    'direct CLI renderer caller buckets must be disjoint',
  );
  assert.deepEqual(
    directPageRendererCallers().sort(),
    expected.sort(),
    'new direct CLI page renderer callers require an explicit workflow-consumer decision',
  );

  for (const filename of buckets.nativeConsumer) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.render_required, 'false', filename);
    assert.equal(result.native_skia_required, 'true', filename);
  }
  for (const filename of buckets.notWorkflowConsumer) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.render_required, 'false', filename);
    assert.equal(result.native_skia_required, 'false', filename);
  }
});

test('Native Skia source, integration test and support changes run Rust and Native Skia without Canvas', () => {
  for (const filename of [
    'src/native_host/region_cache.rs',
    'tests/cases/issue_7820_sixel_contract.rs',
    'tests/cases/issue_8150_kitty_contract.rs',
    'tests/cases/issue_4961_font_decision_trace.rs',
    'tests/cases/issue_7902_original_frame_and_content.rs',
    'tests/cases/issue_8160_hwp2022_paragraph_relations.rs',
    'tests/cases/issue_7950_pdf_paint.rs',
    'tests/cases/issue_536_native_region_cache.rs',
    'tests/cases/native_fractional_glyph_origin.rs',
    'tests/cases/issue_8153_opaque_mixed_axis_image_sampling.rs',
    'tests/cases/issue_8153_print_glyph_geometry.rs',
    'tests/cases/issue_8153_symbol_fallback.rs',
    'tests/cases/skia_region_plan.rs',
    'tests/cases/skia_host_surface.rs',
    'tests/cli_exit_codes_native.rs',
    'tests/issue_1144_native.rs',
    'tests/issue_2083_hide_fill_page_background.rs',
    'tests/issue_2225_missing_picture_placeholder.rs',
    'tests/issue_2292_chart_png_clip.rs',
    'tests/issue_2293_chart_png_text.rs',
    'tests/render_p37_direct_pdf_export.rs',
    'tests/support/cli_exit_code_support.rs',
    'tests/support/issue_1144_support.rs',
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.rust_required, 'true', filename);
    assert.equal(result.render_required, 'false', filename);
    assert.equal(result.native_skia_required, 'true', filename);
    assert.equal(result.codeql_languages, 'rust', filename);
    assert.equal(result.classification_status, 'classified', filename);
    assert.equal(result.classifier_version, '9', filename);
    assert.equal(result.reason, 'classified:native-skia-rust', filename);
  }
});

test('Rust test input changes keep default Rust tests alongside render gates', () => {
  for (const filename of [
    'tests/fixtures/fonts/RHWPExactFaceSmoke.ttc',
    'tests/fixtures/fonts/RHWPExactKerningSmoke.ttf',
    'ttfs/opensource/NotoSansKR-Regular.ttf',
    'samples/render-p35-font-native-bitmap.hwpx',
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.rust_required, 'true', filename);
    assert.equal(result.render_required, 'true', filename);
    assert.equal(result.native_skia_required, 'true', filename);
    assert.equal(result.codeql_languages, 'none', filename);
    assert.equal(result.classification_status, 'classified', filename);
    assert.equal(result.classifier_version, '9', filename);
    assert.equal(result.reason, 'classified:rust-test-input', filename);
  }
});

test('frontend font assets and render tooling do not over-enable the Rust lane', () => {
  for (const filename of [
    'assets/fonts/NotoSansKR-Regular.woff2',
    'scripts/generate_exact_face_collection_fixture.py',
    'scripts/measure_render_diff_wasm.py',
    'scripts/wasm-pack-locked.sh',
    'scripts/generate_exact_kerning_fixture.py',
    'mydocs/tech/text-ir-v2.md',
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.rust_required, 'false', filename);
    assert.equal(result.render_required, 'true', filename);
    assert.equal(result.native_skia_required, 'true', filename);
  }
});

test('a new repository-root docs path fails closed', () => {
  const result = classifyChanges({
    eventName: 'pull_request',
    files: [{ filename: 'docs/README.md', status: 'added' }],
  });
  assert.equal(result.classification_status, 'full');
  assert.equal(result.reason, 'fail-closed:unclassified-path');
});

test('Studio configuration, public resources and unknown browser paths retain full Render Diff', () => {
  for (const filename of [
    'rhwp-studio/package.json',
    'rhwp-studio/vite.config.ts',
    'rhwp-studio/public/fonts/font.woff2',
    'rhwp-studio/src/unknown-adapter/new-runtime.ts',
    'rhwp-studio/e2e/pdf-render-diff-report.mjs',
  ]) {
    const result = classifyChanges({ files: [{ filename, status: 'modified' }] });
    assert.equal(result.render_required, 'true', filename);
    assert.equal(result.classification_status, 'classified', filename);
    assert.equal(result.frontend_mode, 'package', filename);
  }
});

test('known Studio browser consumers and the direct font regression use frontend Canvas gates', () => {
  for (const filename of [
    'rhwp-studio/src/style.css',
    'rhwp-studio/src/core/font-substitution.ts',
    'rhwp-studio/src/core/wasm-bridge.ts',
    'rhwp-studio/src/view/page-renderer.ts',
    'rhwp-studio/src/ui/hwp-password-dialog.ts',
    'rhwp-studio/src/engine/input-handler-keyboard.ts',
    'rhwp-studio/e2e/canvas-font-alias-issue9077.test.mjs',
    'rhwp-studio/e2e/save-shortcut-browser-default.test.mjs',
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.render_required, 'false', filename);
    assert.equal(result.frontend_canvas_required, 'true', filename);
    assert.equal(result.rust_required, 'false', filename);
    assert.equal(result.native_skia_required, 'false', filename);
    assert.equal(result.classification_status, 'classified', filename);
    assert.equal(result.frontend_mode, 'package', filename);
  }
});

test('mixing a Canvas consumer with renderer or PDF input keeps both validation axes', () => {
  for (const filename of ['src/renderer/canvas.rs', 'src/cli/outputs/pdf.rs', 'ttfs/fixture.ttf']) {
    const result = classifyChanges({ files: [
      { filename: 'rhwp-studio/src/core/font-substitution.ts', status: 'modified' },
      { filename, status: 'modified' },
    ] });
    assert.equal(result.frontend_canvas_required, 'true');
    assert.equal(result.render_required, 'true');
    assert.equal(result.rust_required, 'true');
  }
});

test('#10500: save-shortcut source and E2E require frontend Canvas but no Native Render Diff', () => {
  const input = {
    eventName: 'pull_request',
    files: ['rhwp-studio/src/main.ts', 'rhwp-studio/e2e/save-shortcut-browser-default.test.mjs'],
  };
  const result = classifyChanges(input);
  assert.equal(result.frontend_mode, 'package');
  assert.equal(result.frontend_canvas_required, 'true');
  assert.equal(result.render_required, 'false');
  assert.equal(result.rust_required, 'false');
  assert.equal(result.native_skia_required, 'false');
  assert.equal(result.codeql_languages, 'javascript-typescript');
  assert.equal(isFrontendOnlyChange(input), true);
});

test('Rust worker skip is limited to confirmed frontend-only PR changes', () => {
  const frontend = 'rhwp-studio/src/main.ts';
  for (const filename of ['rhwp-studio/tests/shortcut.test.ts', 'rhwp-chrome/options.js', 'mydocs/pr/review.md']) {
    assert.equal(isFrontendOnlyChange({ eventName: 'pull_request', files: [frontend, filename] }), true, filename);
  }
  for (const filename of [
    'Cargo.lock', 'src/document_core/mod.rs', 'src/renderer/canvas.rs', 'src/wasm_api.rs',
    'tests/cases/prop_hwpx_roundtrip.rs', 'scripts/rust-test-suite-manifest.mjs',
    'scripts/run-prop-roundtrip.mjs', 'scripts/run-adapter-diff.mjs',
    'tools/adapter_diff/harness.py', 'tools/proptest_roundtrip/gen_m04f_catalogs.py',
    'samples/new.hwp', 'ttfs/test.ttf', 'assets/fonts/test.woff2',
    'rhwp-studio/e2e/pdf-render-diff-report.mjs', 'rhwp-studio/package.json',
    'rhwp-studio/src/unknown-adapter/new-runtime.ts', 'gym/case.py', '.github/workflows/ci.yml',
    'unknown/file.txt',
  ]) {
    assert.equal(isFrontendOnlyChange({ eventName: 'pull_request', files: [frontend, filename] }), false, filename);
  }
  assert.equal(isFrontendOnlyChange({ eventName: 'workflow_dispatch', files: [frontend] }), false);
  assert.equal(isFrontendOnlyChange({ eventName: 'pull_request', files: [] }), false);
  assert.equal(isFrontendOnlyChange({ eventName: 'pull_request', files: [frontend, frontend] }), false);
  assert.equal(isFrontendOnlyChange({ eventName: 'pull_request', files: [frontend], forceFullReason: 'incomplete' }), false);
  assert.equal(isFrontendOnlyChange({ eventName: 'pull_request', files: [{ filename: frontend, status: 'renamed', previous_filename: 'src/lib.rs' }] }), false);
});

test('Canvas runner execution changes cannot bypass full CI via review reuse', () => {
  const result = classifyChanges({ files: [{ filename: 'scripts/frontend-canvas-gates.mjs', status: 'modified' }] });
  assert.equal(result.classification_status, 'full');
  assert.equal(result.frontend_canvas_required, 'true');
  assert.equal(result.render_required, 'true');
});

test('command-layer sources require the package lane for the undo depth gate', () => {
  // [#6330] undo depth 게이트(#5769)는 frontend-package-gates 에서만 돈다 —
  // 스냅샷 진입점이 밀집한 command 층이 unit 으로 분류되면 게이트가 skip 된다.
  for (const filename of [
    'rhwp-studio/src/command/shortcut-map.ts',
    'rhwp-studio/src/command/commands/table.ts',
    'rhwp-studio/src/command/commands/page.ts',
    'rhwp-studio/src/engine/command.ts',
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.frontend_mode, 'package', filename);
    assert.equal(result.render_required, 'false', filename);
    assert.equal(result.reason, 'classified:studio-undo-package', filename);
  }
});

test('studio test-only changes stay on the unit lane', () => {
  for (const filename of [
    'rhwp-studio/tests/shortcut-map.test.ts',
    'rhwp-studio/tests/canvaskit-readiness.test.ts',
    'rhwp-studio/tests/render-page.test.ts',
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.frontend_mode, 'unit', filename);
    assert.equal(result.render_required, 'false', filename);
  }
});

test('new sample documents run only the targeted security sweep lane', () => {
  for (const filename of [
    'samples/new-reference.hwp',
    'samples/new-reference.hwpx',
    'samples/hml/new-reference.hml',
    'samples/new-reference.HWP',
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'added' }],
    });
    assert.equal(result.rust_required, 'true', filename);
    assert.equal(result.frontend_mode, 'none', filename);
    assert.equal(result.render_required, 'false', filename);
    assert.equal(result.native_skia_required, 'false', filename);
    assert.equal(result.codeql_languages, 'none', filename);
    assert.equal(result.classification_status, 'classified', filename);
    assert.equal(result.classifier_version, '9', filename);
    assert.equal(result.reason, 'classified:sample-security-sweep', filename);
  }
});

test('new review reference assets require no product or CodeQL worker', () => {
  for (const filename of [
    'samples/new-reference.pdf',
    'samples/new-reference.png',
    'pdf/new-reference.pdf',
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'added' }],
    });
    assert.equal(result.rust_required, 'false', filename);
    assert.equal(result.frontend_mode, 'none', filename);
    assert.equal(result.render_required, 'false', filename);
    assert.equal(result.native_skia_required, 'false', filename);
    assert.equal(result.codeql_languages, 'none', filename);
    assert.equal(result.classification_status, 'classified', filename);
    assert.equal(result.classifier_version, '9', filename);
    assert.equal(result.reason, 'classified:review-only', filename);
  }
});

test('Gym-only changes require no product or CodeQL worker', () => {
  for (const filename of [
    'gym/packs/text-editing/tasks/TE01.json',
    'gym/tools/discriminate.py',
    'scripts/tests/test_gym_discriminate.py',
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.rust_required, 'false', filename);
    assert.equal(result.frontend_mode, 'none', filename);
    assert.equal(result.render_required, 'false', filename);
    assert.equal(result.native_skia_required, 'false', filename);
    assert.equal(result.codeql_languages, 'none', filename);
    assert.equal(result.classification_status, 'classified', filename);
    assert.equal(result.classifier_version, '9', filename);
    assert.equal(result.reason, 'classified:gym-benchmark', filename);
  }
});

test('existing PDF reference updates require no product or CodeQL worker', () => {
  for (const filename of [
    'pdf/existing-reference.pdf',
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.rust_required, 'false', filename);
    assert.equal(result.frontend_mode, 'none', filename);
    assert.equal(result.render_required, 'false', filename);
    assert.equal(result.native_skia_required, 'false', filename);
    assert.equal(result.codeql_languages, 'none', filename);
    assert.equal(result.classification_status, 'classified', filename);
    assert.equal(result.classifier_version, '9', filename);
    assert.equal(result.reason, 'classified:review-only', filename);
  }
});

test('existing sample reference changes and removed PDFs remain fail-closed', () => {
  for (const file of [
    { filename: 'samples/existing-reference.hwp', status: 'modified' },
    { filename: 'samples/existing-reference.hwpx', status: 'modified' },
    { filename: 'samples/existing-reference.pdf', status: 'modified' },
    { filename: 'samples/existing-reference.png', status: 'modified' },
    { filename: 'pdf/existing-reference.pdf', status: 'removed' },
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [file],
    });
    assert.equal(result.classification_status, 'full', file.filename);
    assert.equal(result.reason, 'fail-closed:unclassified-path', file.filename);
  }
});

test('reference assets mixed with source preserve the source impact', () => {
  const result = classifyChanges({
    eventName: 'pull_request',
    files: [
      { filename: 'pdf/new-reference.pdf', status: 'added' },
      { filename: 'src/parser/hwpx/mod.rs', status: 'modified' },
    ],
  });
  assert.equal(result.rust_required, 'true');
  assert.equal(result.codeql_languages, 'rust');
  assert.equal(result.classification_status, 'classified');
  assert.equal(result.reason, 'classified:rust');
});

test('retired PDF roots are not accepted as review-only references', () => {
  for (const filename of [
    'pdf-2020/new-reference.pdf',
    'pdf-large/nested/new-reference.pdf',
  ]) {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'added' }],
    });
    assert.equal(result.classification_status, 'full', filename);
    assert.equal(result.reason, 'fail-closed:unclassified-path', filename);
  }
});

test('rename evaluates fail-closed before either path can be skipped', () => {
  const result = classifyChanges({
    eventName: 'pull_request',
    files: [{
      filename: 'rhwp-studio/src/command/new-name.ts',
      previous_filename: 'rhwp-studio/src/command/old-name.ts',
      status: 'renamed',
    }],
  });

  assert.equal(result.classification_status, 'full');
  assert.equal(result.reason, 'fail-closed:rename');
});

for (const [filename, expectedReason] of [
  ['Cargo.lock', 'fail-closed:cargo-contract'],
  ['.github/workflows/ci.yml', 'fail-closed:workflow-contract'],
  ['src/wasm_api.rs', 'fail-closed:wasm-contract'],
  ['scripts/ci-impact-classifier.cjs', 'fail-closed:classifier-contract'],
  ['rhwp-studio/tsconfig.ci-unit.json', 'fail-closed:frontend-unit-contract'],
  ['rhwp-studio/types/wasm-ci-unit-stub.d.ts', 'fail-closed:frontend-unit-contract'],
  ['web/new-entry.ts', 'fail-closed:unclassified-path'],
  ['unclassified/new-format.schema', 'fail-closed:unclassified-path'],
]) {
  test(`${filename} is fail-closed`, () => {
    const result = classifyChanges({
      eventName: 'pull_request',
      files: [{ filename, status: 'modified' }],
    });
    assert.equal(result.classification_status, 'full');
    assert.equal(result.reason, expectedReason);
    assert.equal(result.codeql_languages, 'javascript-typescript,python,rust,actions');
  });
}

test('empty and forced file collection failures are full', () => {
  assert.equal(
    classifyChanges({ eventName: 'pull_request', files: [] }).reason,
    'fail-closed:file-list-empty',
  );
  assert.equal(
    classifyChanges({
      eventName: 'pull_request',
      files: [],
      forceFullReason: 'collection-error',
    }).reason,
    'fail-closed:collection-error',
  );
});

test('documented PR and push API boundaries are full', () => {
  const prFiles = Array.from(
    { length: 3000 },
    (_, index) => ({ filename: `mydocs/pr-${index}.md`, status: 'modified' }),
  );
  const pushFiles = Array.from(
    { length: 300 },
    (_, index) => ({ filename: `mydocs/push-${index}.md`, status: 'modified' }),
  );

  assert.equal(
    classifyChanges({ eventName: 'pull_request', files: prFiles }).reason,
    'fail-closed:pull_request-file-list-boundary',
  );
  assert.equal(
    classifyChanges({ eventName: 'push', files: pushFiles }).reason,
    'fail-closed:push-file-list-boundary',
  );
});

test('full fallback does not depend on input ordering', () => {
  const cargoFirst = [
    { filename: 'Cargo.toml', status: 'modified' },
    { filename: '.github/workflows/ci.yml', status: 'modified' },
  ];
  assert.deepEqual(
    classifyChanges({ eventName: 'pull_request', files: cargoFirst }),
    classifyChanges({ eventName: 'pull_request', files: cargoFirst.slice().reverse() }),
  );
});

test('CLI writes every classifier output to the GitHub output file', (t) => {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'rhwp-ci-impact-'));
  t.after(() => fs.rmSync(directory, { recursive: true, force: true }));
  const inputPath = path.join(directory, 'input.json');
  const outputPath = path.join(directory, 'github-output.txt');
  fs.writeFileSync(inputPath, JSON.stringify({
    eventName: 'pull_request',
    files: [{ filename: 'rhwp-studio/src/command/shortcut-map.ts', status: 'modified' }],
  }));

  const result = runCli(['--input', inputPath, '--github-output', outputPath]);
  const output = fs.readFileSync(outputPath, 'utf8');

  for (const [key, value] of Object.entries(result)) {
    assert.match(output, new RegExp(`^${key}=${value}$`, 'm'));
  }
});

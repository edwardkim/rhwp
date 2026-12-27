'use strict';

const fs = require('node:fs');

const CLASSIFIER_VERSION = '9';
const CODEQL_LANGUAGE_ORDER = ['javascript-typescript', 'python', 'rust', 'actions'];
const FRONTEND_MODE_RANK = { none: 0, unit: 1, package: 2 };

const REVIEW_REFERENCE_PDF_PREFIXES = ['pdf/'];

const RENDER_RUST_PREFIXES = [
  'src/paint/',
  'src/model/',
  'src/renderer/',
];

const RENDER_RUST_FILES = new Set([
  // [#3789] export-pdf와 native raster가 공유하는 문서 로더·인증 입력 경계다.
  'src/cli/document_io.rs',
  'crates/rhwp-cli/src/cli/document_io.rs',
  // [#5776] Render Diff의 PDF report가 native CLI export-pdf를 직접 실행한다.
  // outputs/mod.rs의 sibling-resource 판정도 같은 PDF 입력 경계다.
  'src/cli/outputs/mod.rs',
  'crates/rhwp-cli/src/cli/outputs/mod.rs',
  'src/cli/outputs/pdf.rs',
  'crates/rhwp-cli/src/cli/outputs/pdf.rs',
  'src/document_core/queries/rendering.rs',
]);

// Native Skia 제품 경계와 [#4040/#4132] job 이 명시적으로 실행하는 integration
// target·공유 support 의 소유 목록. 여기 없으면 해당 파일을 고치는 PR 에서
// native_skia_required=false 로 판정되어 정작 그 경계를 검증할 job 이 skip 된다.
// test_ci_impact_workflow.py 가 workflow·support 양쪽을 강제한다.
const NATIVE_SKIA_RUST_FILES = new Set([
  // [#3789] export-png도 공유 문서 로더·인증 입력 경계를 소비한다.
  'src/cli/document_io.rs',
  'crates/rhwp-cli/src/cli/document_io.rs',
  // [#5776] Native Skia job의 cli_exit_codes_native가 export-png를 직접 실행한다.
  // Render Diff는 현재 raster adapter를 소비하지 않으므로 Canvas 축은 켜지 않는다.
  'src/cli/outputs/raster.rs',
  'crates/rhwp-cli/src/cli/outputs/raster.rs',
  // Sixel consumes the same Native Skia pixels; Canvas does not consume this adapter.
  'src/cli/outputs/sixel.rs',
  'crates/rhwp-cli/src/cli/outputs/sixel.rs',
  'src/cli/outputs/kitty.rs',
  'crates/rhwp-cli/src/cli/outputs/kitty.rs',
  'src/native_host/region_cache.rs',
  'tests/cases/issue_8150_kitty_contract.rs',
  'tests/cases/issue_7820_sixel_contract.rs',
  'tests/cases/issue_4961_font_decision_trace.rs',
  'tests/cases/issue_7902_original_frame_and_content.rs',
  'tests/cases/issue_8160_hwp2022_paragraph_relations.rs',
  'tests/cases/issue_7950_pdf_paint.rs',
  'tests/cases/issue_536_native_region_cache.rs',
  'tests/cases/native_fractional_glyph_origin.rs',
  'tests/cases/skia_native_glyph_replay.rs',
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
  'tests/support/test_cli.rs',
  'tests/support/issue_1144_support.rs',
]);

const RUST_TEST_INPUT_FILES = new Set([
  'samples/render-p35-font-native-bitmap.hwpx',
]);

const RUST_TEST_FONT_PREFIXES = [
  'tests/fixtures/fonts/',
  'ttfs/',
];

const RUST_TEST_FONT_EXTENSIONS = [
  '.otf',
  '.ttc',
  '.ttf',
  '.woff',
  '.woff2',
];

const RENDER_TOOL_PATHS = new Set([
  'scripts/renderer_baseline.py',
  'scripts/measure_render_diff_wasm.py',
  'scripts/wasm-pack-locked.sh',
  'scripts/renderer_baseline_manifest.json',
  'scripts/generate_font_glyph_payload_fixture.py',
  'scripts/generate_exact_face_collection_fixture.py',
  'scripts/generate_exact_kerning_fixture.py',
  'scripts/generate_font_native_hwpx_fixture.py',
  'scripts/requirements-font-fixtures.txt',
  'samples/render-p35-font-native-bitmap.hwpx',
  'mydocs/tech/canvaskit-parity-implementation.md',
  'mydocs/tech/text-ir-v2.md',
]);

const FRONTEND_PACKAGE_PREFIXES = [
  'rhwp-chrome/',
  'rhwp-firefox/',
  'rhwp-safari/',
  'rhwp-vscode/',
  'rhwp-shared/',
  'npm/editor/',
  'typescript/',
];

function fullResult(reason) {
  return {
    rust_required: 'true',
    frontend_mode: 'package',
    frontend_canvas_required: 'true',
    render_required: 'true',
    native_skia_required: 'true',
    codeql_languages: CODEQL_LANGUAGE_ORDER.join(','),
    classification_status: 'full',
    classifier_version: CLASSIFIER_VERSION,
    reason: `fail-closed:${reason}`,
  };
}

function normalizeFile(file) {
  if (typeof file === 'string') {
    return { filename: file, previous_filename: '', status: 'modified' };
  }

  const status = String(file?.status || file?.changeType || 'modified').toLowerCase();
  return {
    filename: String(file?.filename || file?.path || ''),
    previous_filename: String(file?.previous_filename || file?.previousPath || ''),
    status,
  };
}

function isReviewOnlyPath(filename) {
  return (
    filename.startsWith('mydocs/')
    || filename === 'LICENSE'
    || filename === 'SECURITY.md'
    || filename === 'CONTRIBUTING.md'
    || filename === 'CHANGELOG.md'
    || filename === 'CHANGELOG_EN.md'
    || filename === 'README.md'
    || filename === 'README_EN.md'
    || filename === 'AGENTS.md'
    || filename === 'CLAUDE.md'
    || filename === 'llms.txt'
  );
}

function isSampleReviewReferencePath(filename) {
  return (
    filename.startsWith('samples/')
    && (
      filename.endsWith('.pdf')
      || filename.endsWith('.png')
    )
  );
}

function isSampleSecuritySweepPath(filename) {
  const lower = filename.toLowerCase();
  return (
    filename.startsWith('samples/')
    && (
      lower.endsWith('.hwp')
      || lower.endsWith('.hwpx')
      || lower.endsWith('.hml')
    )
  );
}

function isPdfReviewReferencePath(filename) {
  return (
    REVIEW_REFERENCE_PDF_PREFIXES.some((prefix) => filename.startsWith(prefix))
    && filename.endsWith('.pdf')
  );
}

function isReviewReferencePath(filename) {
  return isSampleReviewReferencePath(filename) || isPdfReviewReferencePath(filename);
}

function isAllowedReviewReferenceFile(file) {
  if (isPdfReviewReferencePath(file.filename)) {
    return file.status === 'added' || file.status === 'modified';
  }
  return file.status === 'added' && isSampleReviewReferencePath(file.filename);
}

function failClosedPathReason(filename) {
  if (filename.startsWith('.github/')) {
    return 'workflow-contract';
  }
  if (filename === 'Cargo.toml' || filename === 'Cargo.lock') {
    return 'cargo-contract';
  }
  if (filename === 'rust-toolchain.toml' || filename.startsWith('.cargo/')) {
    return 'rust-toolchain-contract';
  }
  if (filename === 'src/wasm_api.rs' || filename.startsWith('src/wasm_api/')) {
    return 'wasm-contract';
  }
  if (
    filename === 'scripts/frontend-canvas-gates.mjs'
    || filename === 'scripts/ci_render_build_cache.py'
    || filename === 'scripts/tests/test_ci_render_build_cache.py'
    || filename === 'scripts/ci-impact-classifier.cjs'
    || filename === 'scripts/tests/test_ci_impact_workflow.py'
    || filename === 'scripts/tests/ci-impact-classifier.test.cjs'
    || filename.startsWith('scripts/tests/fixtures/ci-impact-classifier-')
  ) {
    return 'classifier-contract';
  }
  if (
    filename === 'rhwp-studio/tsconfig.ci-unit.json'
    || filename === 'rhwp-studio/types/wasm-ci-unit-stub.d.ts'
  ) {
    return 'frontend-unit-contract';
  }
  return '';
}

function isRenderRustPath(filename) {
  return (
    RENDER_RUST_FILES.has(filename)
    || RENDER_RUST_PREFIXES.some((prefix) => filename.startsWith(prefix))
  );
}

function isRustPath(filename) {
  return filename.endsWith('.rs') || filename === 'build.rs';
}

function isRustTestInputPath(filename) {
  return (
    RUST_TEST_INPUT_FILES.has(filename)
    || (
      RUST_TEST_FONT_PREFIXES.some((prefix) => filename.startsWith(prefix))
      && RUST_TEST_FONT_EXTENSIONS.some((extension) => filename.endsWith(extension))
    )
  );
}

function isStudioKnownNonRenderSource(filename) {
  return (
    filename.startsWith('rhwp-studio/src/command/')
    || filename === 'rhwp-studio/src/engine/command.ts'
  );
}

function isStudioPackageSource(filename) {
  return (
    filename.startsWith('rhwp-studio/src/core/')
    || filename.startsWith('rhwp-studio/src/embed/')
    || filename === 'rhwp-studio/src/main.ts'
    || filename.startsWith('rhwp-studio/public/')
  );
}

function isFrontendPackagePath(filename) {
  return FRONTEND_PACKAGE_PREFIXES.some(prefix => filename.startsWith(prefix))
    || (filename.startsWith('scripts/frontend-') && filename.endsWith('.mjs'));
}

// Browser-owned inputs do not change the Native PDF exporter. Keep public assets,
// package/build configuration and unknown paths on the existing full Render Diff.
function isStudioCanvasSource(filename) {
  return [
    'core', 'embed', 'view', 'ui', 'styles', 'engine', 'ai', 'i18n', 'compare',
    'dev', 'recovery', 'automation', 'plugin', 'document-agent', 'recent', 'history',
  ].some(directory => filename.startsWith(`rhwp-studio/src/${directory}/`))
    || filename === 'rhwp-studio/src/main.ts'
    || filename === 'rhwp-studio/src/style.css'
    || filename === 'rhwp-studio/e2e/canvas-font-alias-issue9077.test.mjs'
    || filename === 'rhwp-studio/e2e/save-shortcut-browser-default.test.mjs';
}

function classifyChanges(input = {}) {
  const eventName = String(input.eventName || 'pull_request');
  const forceFullReason = String(input.forceFullReason || '');
  if (forceFullReason) {
    return fullResult(forceFullReason);
  }
  if (eventName !== 'pull_request' && eventName !== 'push') {
    return fullResult('unsupported-event');
  }

  if (!Array.isArray(input.files) || input.files.length === 0) {
    return fullResult('file-list-empty');
  }
  const boundary = eventName === 'push' ? 300 : 3000;
  if (input.files.length >= boundary) {
    return fullResult(`${eventName}-file-list-boundary`);
  }

  const files = input.files.map(normalizeFile);
  if (files.some((file) => !file.filename)) {
    return fullResult('invalid-file-entry');
  }
  if (files.some((file) => file.status === 'renamed' || file.previous_filename)) {
    return fullResult('rename');
  }

  const failClosedReasons = files
    .map((file) => failClosedPathReason(file.filename))
    .filter(Boolean)
    .sort();
  if (failClosedReasons.length > 0) {
    return fullResult(failClosedReasons[0]);
  }

  let rustRequired = false;
  let frontendMode = 'none';
  let frontendCanvasRequired = false;
  let renderRequired = false;
  let nativeSkiaRequired = false;
  let reviewOnlyCount = 0;
  const codeqlLanguages = new Set();
  const reasons = new Set();

  function requireFrontend(mode, reason) {
    if (FRONTEND_MODE_RANK[mode] > FRONTEND_MODE_RANK[frontendMode]) {
      frontendMode = mode;
    }
    codeqlLanguages.add('javascript-typescript');
    reasons.add(reason);
  }

  for (const file of files.slice().sort((a, b) => a.filename.localeCompare(b.filename))) {
    const filename = file.filename;

    if (isRenderRustPath(filename)) {
      rustRequired = true;
      renderRequired = true;
      nativeSkiaRequired = true;
      codeqlLanguages.add('rust');
      reasons.add('rust-render');
      continue;
    }

    if (NATIVE_SKIA_RUST_FILES.has(filename)) {
      rustRequired = true;
      nativeSkiaRequired = true;
      codeqlLanguages.add('rust');
      reasons.add('native-skia-rust');
      continue;
    }

    if (isRustPath(filename)) {
      rustRequired = true;
      codeqlLanguages.add('rust');
      reasons.add('rust');
      continue;
    }

    if (isRustTestInputPath(filename)) {
      rustRequired = true;
      renderRequired = true;
      nativeSkiaRequired = true;
      reasons.add('rust-test-input');
      continue;
    }

    if (file.status === 'added' && isSampleSecuritySweepPath(filename)) {
      rustRequired = true;
      reasons.add('sample-security-sweep');
      continue;
    }

    if (isAllowedReviewReferenceFile(file)) {
      reviewOnlyCount += 1;
      continue;
    }

    if (filename.startsWith('rhwp-studio/src/hwpctl/')) {
      requireFrontend('package', 'studio-package');
      continue;
    }

    if (isStudioKnownNonRenderSource(filename)) {
      // [#6330] command 층과 히스토리 코어(engine/command.ts)는 스냅샷 진입점이
      // 밀집한 undo 경로다 — undo depth 게이트(#5769)는 frontend-package-gates
      // (실 wasm)에서만 돌므로 unit 레인이면 게이트가 통째로 skip 된다.
      // 렌더 축은 계속 끈 채(Render Diff 불필요) package 레인만 강제한다.
      // 디렉터리 단위 과근사는 의도다: 스냅샷 없는 command 파일(shortcut-map 등)도
      // 함께 승격되지만, 목록을 파일 단위로 좁히면 신규 command 파일이 아래
      // rhwp-studio/ catch-all(render_required 동반)로 떨어져 더 비싸진다.
      requireFrontend('package', 'studio-undo-package');
      continue;
    }

    if (isStudioCanvasSource(filename)) {
      requireFrontend('package', 'studio-canvas-package');
      frontendCanvasRequired = true;
      continue;
    }

    if (isStudioPackageSource(filename)) {
      requireFrontend('package', 'studio-render-package');
      renderRequired = true;
      continue;
    }

    if (filename.startsWith('rhwp-studio/tests/')) {
      requireFrontend('unit', 'studio-unit');
      continue;
    }

    if (filename.startsWith('rhwp-studio/')) {
      requireFrontend('package', 'studio-render-package');
      renderRequired = true;
      continue;
    }

    if (isFrontendPackagePath(filename)) {
      requireFrontend('package', 'frontend-package');
      continue;
    }

    if (filename.startsWith('assets/fonts/')) {
      requireFrontend('package', 'font-render-input');
      renderRequired = true;
      nativeSkiaRequired = true;
      continue;
    }

    if (
      filename.startsWith('ttfs/')
      || filename.startsWith('tests/fixtures/fonts/')
      || RENDER_TOOL_PATHS.has(filename)
    ) {
      renderRequired = true;
      nativeSkiaRequired = true;
      if (filename.endsWith('.py')) {
        codeqlLanguages.add('python');
      }
      reasons.add('render-input');
      continue;
    }

    if (isReviewOnlyPath(filename)) {
      reviewOnlyCount += 1;
      continue;
    }

    return fullResult('unclassified-path');
  }

  if (reasons.size === 0 && reviewOnlyCount === files.length) {
    reasons.add('review-only');
  }

  return {
    rust_required: rustRequired ? 'true' : 'false',
    frontend_mode: frontendMode,
    frontend_canvas_required: frontendCanvasRequired ? 'true' : 'false',
    render_required: renderRequired ? 'true' : 'false',
    native_skia_required: nativeSkiaRequired ? 'true' : 'false',
    codeql_languages: CODEQL_LANGUAGE_ORDER
      .filter((language) => codeqlLanguages.has(language))
      .join(',') || 'none',
    classification_status: 'classified',
    classifier_version: CLASSIFIER_VERSION,
    reason: `classified:${Array.from(reasons).sort().join('+')}`,
  };
}

// Rust roundtrip and adapter workers may skip only confirmed browser/package
// changes. Unknown Studio inputs, rendering inputs and mixed changes keep the
// existing workers. Callers also verify the complete PR file count.
function isFrontendOnlyChange(input) {
  if (input?.eventName !== 'pull_request') return false;
  const result = classifyChanges(input);
  if (result.classification_status !== 'classified'
      || result.frontend_mode === 'none'
      || result.rust_required !== 'false'
      || result.render_required !== 'false'
      || result.native_skia_required !== 'false'
      || result.codeql_languages !== 'javascript-typescript') {
    return false;
  }

  const files = input.files.map(normalizeFile);
  if (new Set(files.map(file => file.filename)).size !== files.length) return false;
  return files.every(file => {
    const filename = file.filename;
    return ['added', 'modified', 'removed'].includes(file.status)
      && (filename.startsWith('rhwp-studio/')
        || isFrontendPackagePath(filename)
        || isReviewOnlyPath(filename)
        || isAllowedReviewReferenceFile(file));
  });
}

function parseCliArgs(argv) {
  const args = { input: '', githubOutput: '' };
  for (let index = 0; index < argv.length; index += 1) {
    if (argv[index] === '--input') {
      args.input = argv[index + 1] || '';
      index += 1;
    } else if (argv[index] === '--github-output') {
      args.githubOutput = argv[index + 1] || '';
      index += 1;
    } else {
      throw new Error(`unknown argument: ${argv[index]}`);
    }
  }
  if (!args.input) {
    throw new Error('--input is required');
  }
  return args;
}

function runCli(argv) {
  const args = parseCliArgs(argv);
  const input = JSON.parse(fs.readFileSync(args.input, 'utf8'));
  const result = classifyChanges(input);

  if (args.githubOutput) {
    const lines = Object.entries(result).map(([key, value]) => `${key}=${value}`).join('\n');
    fs.appendFileSync(args.githubOutput, `${lines}\n`, 'utf8');
  } else {
    process.stdout.write(`${JSON.stringify(result, null, 2)}\n`);
  }
  return result;
}

if (require.main === module) {
  try {
    runCli(process.argv.slice(2));
  } catch (error) {
    process.stderr.write(`ci-impact-classifier: ${error.message}\n`);
    process.exitCode = 1;
  }
}

module.exports = {
  nativeSkiaTests: [...NATIVE_SKIA_RUST_FILES].filter((file) =>
    /^tests\/(?:cases\/)?\w+\.rs$/.test(file),
  ),
  CLASSIFIER_VERSION,
  classifyChanges,
  isFrontendOnlyChange,
  fullResult,
  normalizeFile,
  runCli,
};

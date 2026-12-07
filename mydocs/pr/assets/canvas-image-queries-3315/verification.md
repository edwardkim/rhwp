# Canvas2D screen image query verification

Measured commit `bae09cf64a2db153b26766c47881ac3c56aaaa3e` is based on `530bd909b27a5b50b1d3bd8b58697ae9d9d3d18c`. The Native Skia binary was built with Rust 1.93.1, the locked dependency set and the repository's `release-test` profile. The web package used the same Rust toolchain, wasm-pack 0.14 and Binaryen 134.

## Print comparison

The tracked `samples/tac-img-02.hwpx` and the independent tracked Hancom Print `pdf/tac-img-02-hwpx-2024.pdf` were compared at 96 DPI with Print profile and 2024 compatibility on each of 66 physical pages. The companion JSON files preserve the TSV hash, page list, source, input hashes, font configuration and rendered page hashes. Paths in those files are relative labels from the execution environment.

```sh
RUSTUP_TOOLCHAIN=1.93.1 scripts/wasm-pack-locked.sh --target web --out-dir pkg --release
python3 scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96 \
  --page-workers 2 --hwp samples/tac-img-02.hwpx \
  --pdf pdf/tac-img-02-hwpx-2024.pdf --key tac-img-02-hwpx \
  --rhwp-bin native/rhwp --out output/canvas-native
python3 scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96 \
  --page-workers 2 --hwp samples/tac-img-02.hwpx \
  --pdf pdf/tac-img-02-hwpx-2024.pdf --key tac-img-02-hwpx \
  --rhwp-bin native/rhwp --wasm-pkg pkg --out output/canvas-wasm
```

The print sweep used PDFium from pypdfium2 5.13.0, Pillow 12.3.0, FontTools 4.64.0, Brotli 1.1.0, local system fonts, the repository font directories and the prepared rhwp webfont cache. Results and review PNGs use physical page numbers.

## Chromium screen comparison

Studio was served from the measured checkout and loaded the same optimized WASM bytes in both isolated Chromium contexts. Both contexts selected Canvas2D Screen and kept supplemental Canvas metrics active. For the fallback control, the two optional Canvas image query methods were hidden on the document handle so the regular bridge used the full Canvas page layer tree. Both contexts used the same Chromium 158.0.8127.18 headless shell and font settings.

```sh
cd rhwp-studio
PUPPETEER_SKIP_DOWNLOAD=true npm ci --offline --ignore-scripts --no-audit --no-fund
RHWP_DISABLE_EXTERNAL_WEBFONTS=1 RHWP_WITHOUT_AI=1 RHWP_WITHOUT_HWPCTRL=1 \
  npm exec -- vite --host 127.0.0.1 --port 7781 --strictPort
```

The browser opened `/?renderer=canvas2d&renderProfile=screen`, loaded the tracked fixture, and recorded the SHA-256 of the actual WASM network response during initialization. It compared all pages' layer summaries, resolved image SHA-256, clip and placement. It recorded normal viewport navigation on physical page 14 and composed screens on pages 1, 14, 19, 21, 26, 45, 46, and 53 in both contexts. Pixel comparison used decoded RGBA bytes. Each focused page was also rendered with a layer summary cache miss and nine repeated paints. Query byte counts cover UTF-8 JSON and any binary query responses. Timing is diagnostic on this host.

## Studio and lint commands

```sh
cd rhwp-studio
npx tsc --noEmit
npx tsc --project tsconfig.ci-unit.json --noEmit
npm test
npm run build
cd ..
cargo +1.93.1 clippy --locked -p rhwp --lib --target wasm32-unknown-unknown -- -D warnings
```

## Exact devel reference

The baseline uses the verified standard release package for commit `dba57115b5b7254568ffc24204db9a90e586e28d`. The official CI job built it with Rust 1.93.1 using `wasm-pack build --target web --release`. The baseline used the same no-selection Print command and verified that each of the four browser contexts received the recorded WASM bytes. All 66 baseline and candidate PNGs are byte-identical, and all raw silhouette scores match. [CI run](https://github.com/edwardkim/rhwp/actions/runs/47632507970)

The checksums, ordered per-page results, and matched rendering inputs are recorded in [devel-vs-candidate-wasm.tsv](devel-vs-candidate-wasm.tsv) and [devel-wasm-baseline-verification.json](devel-wasm-baseline-verification.json).

The Native Skia comparison built pinned `devel` with Rust 1.93.1 using `cargo build --locked --offline --profile release-test --features native-skia --bin rhwp`. The baseline used the same no-selection Native Print command as the candidate. The two binaries produced identical Print PNGs and raw scores on all 66 pages. The lowest raw score was 98.40% in both runs. [Verification receipt](devel-native-baseline-verification.json) · [Per-page comparison](devel-vs-candidate-native.tsv) · [Baseline TSV](devel-native-baseline-silhouette.tsv)

## Native default regression

The locked default-feature `release-test` run reported 14,623 passes. Restoring 14 tracked sparse-checkout inputs gave 19 passes on the same binaries. Fifteen cases that require a newer Landlock ABI passed using the exact binaries in a Linux ABI 6 guest, with a timeout retry for the last eight. The combined result was 14,657 passes, 45 skips and zero unresolved failures. [Regression counts and source](native-default-regression.json)

## Native Skia and workspace validation

The CI-filtered Skia library check and the unfiltered Native Skia library suite passed. The unfiltered run recorded 4,036 passes and 12 ignored tests. Across the 21 CI integration modules, 210 tests passed, including four exact PDF-paint tests rerun under Landlock ABI 6. The rebuilt Native CLI has the same SHA-256 as the CLI used for the visual comparison. [Native Skia regression receipt](native-skia-regression.json)

The locked Native Clippy, workspace build and workspace all-targets Clippy passed. Workspace debug output omitted debug information to fit the disk. [Workspace validation receipt](native-workspace-validation.json)

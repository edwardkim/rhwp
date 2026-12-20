# Equation fallback in Print SVG

The candidate is `7d1442e72d0a7bde59762458b1156f4496c615e0`, built with Rust 1.93.1, wasm-pack 0.15.0 and Binaryen 134. The baseline is the verified release WASM package for `dba57115b5b7254568ffc24204db9a90e586e28d`. [Baseline CI](https://github.com/edwardkim/rhwp/actions/runs/47632507970)

The inputs are `samples/hml/exambank_math_equations_min.hwp` and `samples/hml/exambank_math_equations_min.hwpx`. Each uses its corresponding tracked Hancom 2020 Print in `pdf/issue7642-equation-print/`. The four equations are two instances of x² + 1 followed by two instances of 3. Each format retains its own equation placement.

## Fresh WASM Print SVG

The complete one-page outputs were measured at 96 DPI with `--rasterizer svg --svg-rasterizer webfont --compat 2022`. The exported raw SVG bytes in that sweep match the directly extracted `renderPageSvgWithProfile(page, 'print')` SVGs for both packages and both formats.

| Fixture | Exact devel raw silhouette | Candidate raw silhouette |
| --- | ---: | ---: |
| HWP | 0.00% | 100.00% |
| HWPX | 0.00% | 100.00% |

The visible reference ink is the four equations. In this Linux font environment the baseline SVG renders them blank. Chromium 158.0.8127.18 reports Latin Modern Math for the candidate's ten public glyphs in each format. See the [HWP review](equations-hwp-print-review.png) and [HWPX review](equations-hwpx-print-review.png).

Direct API checks cover missing, fully supplied and mixed cmap coverage. Missing coverage exposes ten public glyphs. The partial cmap keeps four original glyphs and exposes six public glyphs, including italic x. Full coverage preserves ten original glyphs. All modes preserve equation transforms, placement, Screen SVG bytes and unrelated vector content. [Semantic results](equation-svg-semantic-verification.json)

## Standard Canvas Print control

Under the same missing-original-face conditions, exact devel and the candidate both produce the same 0.00% silhouette score for each fixture through the separate `--rasterizer png` WASM Canvas path. The recorded hashes and verified Chromium package responses retain this observation independently of the SVG results. [Backend comparison](equation-render-comparison.json) · [Canvas package verification](canvas-package-verification.json)

The representative/browser font snapshots use a public Latin Modern Math program. The separately registered LastResort fixture and its two-codepoint subset are used for the cmap API checks.

## Native Print SVG

The independent integration test passed in an environment with no host fonts visible. It verified semantic glyphs with missing coverage and original glyphs with exact positions after the original face was registered. The same build's `rhwp export-svg --profile print` command produced one page for each format, with ten rendered fallback glyphs and italic variables. [Native CLI results](native-print-svg-comparison.json)

Native and fresh WASM Print SVG agree on all ten glyphs, italic styles, font sizes and equation/group transforms in both formats. [Native and WASM glyph comparison](native-wasm-glyph-comparison.json)

The candidate passed Rust formatting, the generated-suite policy, Native and WASM Clippy, the locked workspace build and workspace all-targets Clippy. The workspace build disabled debug information to fit the available temporary storage. [Rust validation receipt](rust-lint-and-build.json)

The full Native Skia library check passed 4,036 tests, with 12 ignored. All 21 CI integration modules passed, for a total of 210 tests. A same-binary retry supplied five tracked sparse-checkout inputs. Four PDF tests also passed using the exact compiled binaries in a Linux Landlock ABI 6 guest. [Native Skia regression receipt](native-skia-regression.json)

The default-feature release-test suite recorded 14,642 host passes and 15 Linux Landlock failures. The same binaries passed all 15 tests in an ABI 6 guest. The corrected host run supplied the tracked runtime inputs and used a writable private overlay. The combined outcome was 14,657 passes, 45 skips and zero unresolved failures. [Default regression receipt](native-default-regression.json)

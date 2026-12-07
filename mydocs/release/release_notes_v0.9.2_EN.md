# rhwp v0.9.2 — Document editing, round trips and PDF compatibility

## [0.9.2] — Release preparation

This release improves the layout of tables and text boxes after editing and reopening HWP and HWPX files. It also expands PDF import and export compatibility. See individual channels for publication status.

### Layout and saved documents

- Correct continuation and final rows in nested tables, the placement of objects inside cells, and the page placement of paragraphs after tables. Editing a cell preserves the order of multiple tables in the same paragraph, including the laboratory notebook case. [#9495](https://github.com/edwardkim/rhwp/pull/9495) · [#9910](https://github.com/edwardkim/rhwp/pull/9910) · [#9922](https://github.com/edwardkim/rhwp/pull/9922)
- Preserve picture and object records when saving HWP. Retain saved lines, nested tables and merged cell layouts across HWPX saves. [#9304](https://github.com/edwardkim/rhwp/pull/9304) · [#9890](https://github.com/edwardkim/rhwp/pull/9890) · [#9923](https://github.com/edwardkim/rhwp/pull/9923)
- Improve font selection, legacy symbols, equation frames, and chart axes and legends. [#9322](https://github.com/edwardkim/rhwp/pull/9322) · [#9444](https://github.com/edwardkim/rhwp/pull/9444) · [#9473](https://github.com/edwardkim/rhwp/pull/9473)
- Fixed duplicate inline logos when rendering a partial paragraph. [#9929](https://github.com/edwardkim/rhwp/pull/9929)

- Correct the positioning of stacked consonants and leading vowels in Tibetan and Myanmar text. Preserve saved lines in HWP5 paragraphs with tracked changes. [#9940](https://github.com/edwardkim/rhwp/pull/9940)

### Studio and Native integration

- Improve memo editing and printing, navigation between fields, multi-line selection, and editing and reopening hyperlinks next to pictures. Reapplying the same highlighting color removes it. Indentation preserves the distinction between newly entered lengths and copied formatting. [#9183](https://github.com/edwardkim/rhwp/pull/9183) · [#9380](https://github.com/edwardkim/rhwp/pull/9380) · [#9424](https://github.com/edwardkim/rhwp/pull/9424) · [#9447](https://github.com/edwardkim/rhwp/pull/9447) · [#9578](https://github.com/edwardkim/rhwp/pull/9578) · [#9821](https://github.com/edwardkim/rhwp/pull/9821)
- Improve responsiveness during Korean IME composition and repeated deletion in the Windows reference editor. Extend shared Native editing and rendering APIs. The release includes the integration APIs and reference implementations. Downstream applications handle their own installers and signing. [#9616](https://github.com/edwardkim/rhwp/pull/9616) · [#9780](https://github.com/edwardkim/rhwp/pull/9780) · [#9863](https://github.com/edwardkim/rhwp/pull/9863)

### PDF and developer onboarding

- Handle start-point-only paths during import, retain editable text in boxed content, and improve source-page error reporting. [#9526](https://github.com/edwardkim/rhwp/pull/9526) · [#9761](https://github.com/edwardkim/rhwp/pull/9761) · [#9829](https://github.com/edwardkim/rhwp/pull/9829)
- Improve Windows font discovery and subsetting for exported PDFs and retain more bookmarks, links, SVG pictures and parallel lines. The [PDF developer quick start](../manual/pdf_developer_onboarding_EN.md) covers the CLI, Rust, WASM and Studio examples and resource limits. [#9316](https://github.com/edwardkim/rhwp/pull/9316) · [#9737](https://github.com/edwardkim/rhwp/pull/9737) · [#9779](https://github.com/edwardkim/rhwp/pull/9779) · [#9787](https://github.com/edwardkim/rhwp/pull/9787) · [#9802](https://github.com/edwardkim/rhwp/pull/9802)

### Packaging and validation

- The product and browser extension candidates are version 0.9.2. The crates.io plan contains three new versions for the core, chart and document password crates, and reuses 11 previously published versions. The minimum Rust version is 1.93.1.
- Run the Rust, Native Skia and frontend regressions on the final `devel` commit. The promotion PR and tag CI reuse successful results for the same tree. The release workflow exercises the CLI extracted from the distribution package. [#9941](https://github.com/edwardkim/rhwp/pull/9941)
- Review validation can reuse verified baseline builds and retry an individual WASM capture worker after a timeout. [#9916](https://github.com/edwardkim/rhwp/pull/9916) · [#9925](https://github.com/edwardkim/rhwp/pull/9925)

### Contributors

We reviewed Git authors, co-authors and original PRs across 1,940 commits from v0.9.1 through `530bd909b27a5b50b1d3bd8b58697ae9d9d3d18c`. Thank you to 22 contributors and Dependabot.

<!-- release-contributors:v0.9.2:start -->
- @ArcSolver
- @cozykbin
- @donggyun112
- @edwardkim
- @emptinessform
- @greenoceanplanet
- @hyunmyungJaneLee
- @jangster77
- @JinHo-von-Choi
- @johndoekim
- @marsimon
- @pblsketch
- @planet6897
- @postmelee
- @puckqook
- @Raphael-KR
- @Rero0124
- @semanticist21
- @seo-rii
- @seunghyeon1004
- @sjpark-glitch
- @turbobit
<!-- release-contributors:v0.9.2:end -->

[Contributor ledger](../tech/investigations/release-v0.9.2/contributor-ledger.json)

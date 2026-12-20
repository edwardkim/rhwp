# rhwp v0.9.3 — Editing long documents and resizing tables

## [0.9.3]

Editing long documents now updates the visible pages sooner. You can resize a whole table with its handles. Pictures and text decorations survive more HWP and HWPX round trips.

### Studio and editing

- Studio prioritizes the layout needed for the current edit. When typing or deleting text moves a line across a page boundary, the next visible page and the caret update together. [#10174](https://github.com/edwardkim/rhwp/pull/10174) · [#10195](https://github.com/edwardkim/rhwp/pull/10195)
- Drag a table handle to resize the whole table. You can also insert a column break or restart numbering in a table cell. [#10518](https://github.com/edwardkim/rhwp/pull/10518) · [#10158](https://github.com/edwardkim/rhwp/pull/10158)
- Start typing as soon as you draw a text box. Pressing Backspace in the new box now leaves the previous box and its contents intact. [#10354](https://github.com/edwardkim/rhwp/pull/10354)

### Layout and file formats

- Tables retain cell boundaries and merged row heights more reliably. Pictures and text in table fragments use the correct offsets across pages. [#10218](https://github.com/edwardkim/rhwp/pull/10218) · [#10200](https://github.com/edwardkim/rhwp/pull/10200)
- Endnote layout reuses paragraph and equation data. Equation rendering also handles relation arrows when the original math font is missing. [#10234](https://github.com/edwardkim/rhwp/pull/10234) · [#10255](https://github.com/edwardkim/rhwp/pull/10255) · [#10297](https://github.com/edwardkim/rhwp/pull/10297) · [#10260](https://github.com/edwardkim/rhwp/pull/10260)
- HWP and HWPX round trips preserve centered lines and double wavy underlines and strikethroughs. [#10434](https://github.com/edwardkim/rhwp/pull/10434)

### Developer tools and distribution

- The Flutter bindings demonstrate creating a first table, formatting noncontiguous cells and handling initial input. [#10469](https://github.com/edwardkim/rhwp/pull/10469)
- Windows ARM64 joins the CLI targets on GitHub Releases. [#10040](https://github.com/edwardkim/rhwp/pull/10040)
- The Rust packages for this release are `rhwp 0.9.3`, `rhwp-contracts 0.1.1` and `rhwp-ooxml-chart 0.1.3`. The minimum Rust version is 1.93.1. Check each channel for availability.

### Rust API compatibility

- In `rhwp::renderer::render_tree::EquationNode`, `svg_content` changes from `String` to `Arc<str>` and `layout_box` from `LayoutBox` to `Arc<LayoutBox>`. The serialized representation stays the same. [#10268](https://github.com/edwardkim/rhwp/pull/10268)
- Use `.into()` when constructing nodes and `.as_ref()` to borrow data. Use `std::sync::Arc::make_mut(&mut node.layout_box)` to edit a layout box. To obtain owned values, use `node.svg_content.to_string()` and `std::sync::Arc::unwrap_or_clone(node.layout_box)`.

### Contributors

We checked authors, co-authors and PR records across 1,406 commits since v0.9.2 through [#10543](https://github.com/edwardkim/rhwp/pull/10543) (`25f767ea957fdde6e2382047da45d35b8a596ccb`). Thank you to all 23 contributors. The ledger lists Dependabot separately.

<!-- release-contributors:v0.9.3:start -->
- @anthem82
- @ArcSolver
- @edwardkim
- @holelung
- @jangster77
- @johndoekim
- @jwgo
- @leonardcl
- @mailiam
- @marsimon
- @melodysdreamj
- @oksure
- @pblsketch
- @planet6897
- @postmelee
- @qetqet910
- @realsigridjin
- @RionHwang0
- @sacru2red
- @semanticist21
- @seo-rii
- @sergiobuilds
- @turbobit
<!-- release-contributors:v0.9.3:end -->

[Contributor ledger](https://github.com/edwardkim/rhwp/blob/v0.9.3/mydocs/tech/investigations/release-v0.9.3/contributor-ledger.json)

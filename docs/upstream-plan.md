# MathRax fork review and upstream plan

Reviewed 2026-12-17 against [upstream d221d7f](https://github.com/TortoTech/mathrax/commit/d221d7f81482df62fe644775d9098f4047d7271d)
and the local source mapping commit `fb80392`. This is a fork working document.
Keep it out of upstream patches. Start topic branches from upstream and split
the implementation by purpose. Record issue and PR links here as they exist.

## Priorities

Work down the list for upstream readiness. The arrow request is independent
and can be filed immediately. The review concerns are our assessment. No
maintainer decision is implied.

| Priority | Status | Work | Exit condition |
| --- | --- | --- | --- |
| 1 | Open | Fix original input offsets in indexed roots | The existing public API reports the correct bytes for diagnostics, including after multibyte characters. |
| 2 | Open | Finish compound source spans | Parent selections include arguments without swallowing neighbouring whitespace. Command diagnostics still point to the offending token. |
| 3 | Discuss | Agree on public mapping semantics | Decide entry point, fallback fonts, input formats and how callers enumerate drawing primitives before publishing an API. |
| 4 | Open | Protect the mapping against display-list changes | Tests cover merged runs, generated geometry, nested and repeated source spans. Check cost with the feature off, enabled and used. |
| 5 | Ready to file | [Request a stretchy right arrow over an expression](#draft-upstream-issue) | Confirm upstream interest and validate a compatibility case separately from source mapping. |
| 6 | Open | Isolate cleanup | Remove fork-specific README text, the empty lints table and unrelated warning changes from feature patches. |

## What the fork adds

The starting patch changes eight files, with 236 insertions and four deletions.
The [LaTeX parser](../src/latex.rs) already creates spans. The fork carries
them through [layout boxes](../src/layout.rs) and offers a [mapping](../src/layout/source.rs)
alongside the original display list. The opt-in Cargo feature `source-map`
enables `latex`. There are no new dependencies.

- `layout_latex(input, font, options)` returns a display list and a vector
  of `SourcePart` values. Each contains a UTF-8 byte span and a half-open
  primitive range. Offsets refer to the exact input string.
- In display order, count each glyph individually, including glyphs in a
  merged run. Each rectangle or path also counts once. A fraction owns its
  numerator, denominator and rule. Nested parts overlap, with children
  before parents. Deduplicate primitive indices when combining selections.
- This is a mapping of visible expressions. Invisible spacing may yield no
  part, transparent wrappers can share their child's box and a text command
  can map several glyphs as one unit. Consumers should not assume unique
  source keys. A fenced matrix can have the same source span for the table
  and the enclosing delimiters.
- Scenery uses these ranges to select and move terms. Editing, timing,
  matching and painting remain consumer responsibilities. Editors and
  source-linked highlighting are useful examples for upstream discussion.

## Proposed submission order

### PR 1 — Correct LaTeX source offsets and expression spans

**Preserve original LaTeX offsets in indexed roots and compound expressions**

- [ ] Add a regression using the existing `render` API with
  `x+\sqrt[\unknown]{x}`. Upstream reports `0..8` for `\unknown`. The fork
  reports the correct `8..16`. Verify the slice itself and repeat with a
  Unicode prefix. The index subparser should keep absolute positions while
  staying bounded by the closing bracket.
- [ ] Check script spans such as `b^2` in `a^2 + b^2 = c^2` exclude trailing
  spaces. Add parser-level tests independent of the mapping feature.
- [ ] Audit the command wrapper in [src/latex.rs](../src/latex.rs#L394).
  The fork still maps the parent of `\overset{a}{b}`, `\underset{a}{b}`
  and `\stackrel{a}{b}` to the command name alone. These construct
  `Node::Scripts`. Include the complete expression for the parent and retain
  both children's individual spans. Test nested expressions and check
  `\binom` for synthetic inner nodes.
- [ ] Keep diagnostic token ranges separate from full expression ranges.
  If upstream prefers a smaller fix, land the indexed-root regression alone
  first and move the compound-span policy into PR 2.

### PR 2 — Expose an opt-in mapping from source to display primitives

**Expose source ranges for typeset LaTeX display primitives**

Base this on the accepted parser fixes. Discuss the API before committing to
public names. The current helper accepts raw LaTeX and a single font. The
existing [public API](../src/lib.rs) separates parsing, layout and rendering.

- [ ] Ask whether to expose a parsed-formula entry point such as
  `layout_with_source_map`, including fallback fonts. Specify behaviour for
  MathML formulas if that entry point accepts them. A LaTeX-only first
  release is reasonable if documented explicitly.
- [ ] Define primitive ordering, zero-output nodes, shared spans, generated
  shapes, token granularity and degraded output. Document how to recover
  glyph indices within a merged run. Include a small renderer-free example.
- [ ] Compare the second box walk with collecting indices during
  `flatten_box`. The current `collect` assumes one output primitive per
  non-container item. A future item producing zero or several primitives
  could shift every subsequent mapping. Prefer a shared enumeration rule
  or tests checking exact ranges against the emitted geometry.
- [ ] Review the compact `Range<u32>` storage and casts in
  [source.rs](../src/layout/source.rs#L85). Current parser limits fit.
  Make the bound explicit if accepting new input types. Check box size,
  allocations and layout time for long rows and nested formulas. The field
  is feature-gated. With the feature enabled ordinary layout still marks
  boxes, while only mapped layout collects the vector.
- [ ] Expand [source map tests](../tests/source_map.rs) for accents,
  cancellation paths, nested fractions, matrices, colours, fallback fonts
  if supported, and diagnostics. Compare mapped and ordinary display lists.
  Also verify default output against the upstream fixtures, since both
  paths in the fork share parser changes.
- [ ] Update the README in upstream style. Add a minimal-feature CI job.
  Verify [upstream CI](../.github/workflows/ci.yml) including generated
  compatibility and comparison-site drift checks.

### Optional PR 3 — Reduced-feature warnings

Independent of PRs 1 and 2. Only pursue if upstream wants it. Review the
five conditional `allow(dead_code)` attributes in [src/ir.rs](../src/ir.rs)
and prefer narrow, justified changes. Omit the empty `[lints]` table in
[Cargo.toml](../Cargo.toml). Avoid unrelated formatting or lint churn.

## Draft upstream issue

**Title** — Support LaTeX `\overrightarrow{...}` as a stretchy accent

**Suggested classification** — Enhancement / LaTeX compatibility

**Body**

I'd like to typeset directed line segments such as `\overrightarrow{CD}`
and longer expressions. Could MathRax support a right-pointing arrow
above the argument that stretches to cover its width?

I reproduced this on MathRax 0.1.1 at upstream commit `d221d7f` using the
default features and bundled New Computer Modern Math font.

```rust
use mathrax::{FontFace, MathInput, RenderOptions};

fn main() {
    let font = FontFace::default_math().unwrap();
    let source = r"\overrightarrow{CD}";
    let list = mathrax::render(
        MathInput::Latex(source),
        &font,
        &RenderOptions::default(),
    ).unwrap();
    println!("{:?}", list.diagnostics);
}
```

**Actual behaviour.** Rendering succeeds with an `Unsupported` diagnostic
for the command at byte range `0..15`. The display list contains the
literal command name `overrightarrow` followed by the argument. There is
no arrow over `CD`. The same thing happens to the second term in
`\overline{AB}+\overrightarrow{CD}`.

**Expected behaviour.** Keep the argument as the mathematical base and
place a right-pointing arrow above it. The arrow should span wider bases
such as `\overrightarrow{ABCD}` and clear tall content such as
`\overrightarrow{x^2+y^2}`. Report the resulting ink bounds and ascent
so surrounding content can be laid out correctly. A supported expression
should no longer emit the unsupported-command diagnostic.

**Related commands.** `\vec{v}` gives a fixed vector accent.
`\xrightarrow{CD}` places a label above a relation arrow. Both parse
successfully but have different layout semantics. The existing
[accent support matrix](https://github.com/TortoTech/mathrax/blob/d221d7f/docs/support-latex.md)
lists both. Would a contribution adding the stretchy over-arrow and a
compatibility fixture be welcome?

---

### Fork notes for the arrow issue

- [ ] Search upstream issues and PRs once more before filing. The initial
  search for [overrightarrow](https://github.com/TortoTech/mathrax/issues?q=overrightarrow)
  returned no matches. File only the title and body above.
- [ ] This behaviour predates source mapping. The parser's unknown-command
  branch records a diagnostic and creates a text node. Scenery deliberately
  turns unsupported diagnostics into errors to avoid showing command names.
  Preserve the general fallback policy for other commands.
- [ ] If accepted, investigate the existing `Node::Accent` and horizontal
  stretching code in [layout.rs](../src/layout.rs). Verify arrowhead shape,
  centring and clearance with the bundled font. Add coverage beside
  `wide_accents_arrows_latex` in [the compatibility fixtures](../tests/fixtures/compat.toml).
  Regenerate the affected reports. Keep related left and double arrows
  optional. This PR has no dependency on the source-map work.
- [ ] Once supported, replace Scenery's negative `\overrightarrow` test in
  `crates/scenery_math/tests/layout.rs` with positive rendering and selection
  tests. Retain an unknown-command regression.

## Verification record

At `fb80392`, 53 default tests, 57 all-feature tests and the four isolated
source-map tests passed. The last four are also included in the 57.
Strict Clippy reported 11 findings in existing layout code outside the
changed lines. Pedantic Clippy also flagged the new narrowing casts.
The checkout has pre-existing rustfmt drift. Recheck against the upstream
base when preparing each PR.

```sh
cargo test --locked
cargo test --locked --all-features
cargo test --locked --no-default-features --features source-map --test source_map
cargo check --locked --no-default-features --features latex
cargo clippy --locked --no-default-features --features source-map --lib -- -D warnings
cargo fmt -- --check
```

# 02 - photocraft: the pin bump, the merge, and the two repairs

## The pin bump `88dee52c4`

`Cargo.toml` pins `storytold/craft-libs` by revision in forty-one places and `.cargo/config.toml` patches
every craft-libs crate onto the neighbouring checkout. The pin moves from `af4e8181e` (what upstream's
`main` named) to `38cd9c4d7` (this fork's merge of upstream's `07a8c471e`), which contains `af4e8181e` as
an ancestor (`git merge-base --is-ancestor af4e8181e 38cd9c4d7` exits 0, measured).

`cargo fetch` rewrote `Cargo.lock` to 95 entries on the new revision. Two entries keep the previous
source on purpose - `crates/engine-core`'s `craft-pcraft-format` and `crates/ipp`'s `craft-ipp` - as the
skill's section 6 says. The fetch needs `CARGO_NET_GIT_FETCH_WITH_CLI=true` on this machine: without it
cargo answers `could not read from remote repository; class=Net (12); code=Eof (-20)` while `git
ls-remote` for the same URL answers in half a second.

## The merge `ba409bd7f`

`upstream/main` `e0b1d8ff5`: 85 commits (55 non-merge) over `4e0f32ad0`, 276 files, +4,196 / -139,929.
**No file conflicted.** The large deletion count is upstream's own removal of generated and vendored
trees; the fork's 100 files that upstream does not carry are untouched.

`cargo check --workspace --all-targets` finished in 8 m 26 s with no error, so the merge needed no repair
to compile. The two repairs below answer rule changes, not compile errors.

## Repair 1 - the memory row's label (`020468674`)

**Upstream's rule changed.** `8c807a9a0` ("wrapped spread rows keep their end edge, check boxes in a
field's row keep their labels") rewrote the label step:
`crates/ui-contract/src/contract/label/step.rs:526` now asks whether the leaf sits **directly** in the
labelled container:

```rust
let named_by_scope = env.arena.is_none()
    && scope::label_container(ui.ctx()).is_some_and(|container| named_directly(&env, container));
```

with `named_directly` (`step.rs:513`) comparing the env's flow body against `sub(container, "layout")`.
A control in a `Row` inside the field is therefore **not** named by the field: it paints its own label.
Upstream's own trial says so: `crates/ui-widgets/tests/it/label/field_row.rs` - "a field holding a row of
two labelled check boxes paints the field's label and both check boxes' labels".

**What the fork's trial measured.** `self_labelled_performance_rows_show_their_label_once` opened
Preferences > Performance and counted the painted text `memory usage percent`: **2** (`left: 2`,
`right: 1`), because `memory_percent_row` puts a labelled `Checkbox` and a named `NumberField` in one
`Row`, and both now paint.

**Which side moved, measured.** The trial passed at `4e0f32ad0` and fails at `07a8c471e`; reverting only
`step.rs` to `8c807a9a0~1` makes it pass again, and reverting `number.rs`, `text_adapter.rs`,
`slider_field.rs`, `item.rs` or `select.rs` does not. The change is upstream's, and upstream keeps it.

**The answer.** The trial's expectation follows the rule: the check box and the number field each name the
row, so the words are painted twice, and the trial asserts 2 with the rule quoted above it. The row's code
is unchanged - both controls keep their accessible names, which the harness requires (an empty label on
either one raises "1 widget(s) lack accessible name").

## Repair 2 - the paper list's scroll (`020468674`)

**Upstream's rule changed.** `c0461c346` ("popovers pad as panels") moves a popover's padding from
`POPUP_PAD` to `POPOVER_PAD` (`crates/ui-widgets/src/popover/anchored.rs`). A popup menu keeps
`POPUP_PAD`, but the paper control is a dialog's popover, so one row fewer fits: measured, the open list
shows 14 of the 15 presets, and `Custom` - the last one - is below the fold.

**What the fork's trial did.** `reveal` wound the list down by three lines per wheel until the row
appeared. With one row fewer in view the first wheel carried `A4` past the top before the loop looked
again, so the loop ran to the bottom and reported `the row A4 never came into view`. The probe printed the
visible rows on failure: `["A5", "4 × 6 in", ..., "Custom"]` - proof that the row had been scrolled past,
not that it was absent.

**The answer.** `reveal` looks for the row before each wheel, winds the list to its top, and then steps
down one line at a time until the row appears, with a 60-step bound in each direction. On failure it
prints the rows the list shows, so the next reader sees what the list held instead of only that the row
was missing.

## What the merge answered on its own

Files whose merged content differs from **both** parents (6 of the 75 the merge touched):

| file | the answer |
|---|---|
| `ATTRIBUTION.md` | both sides' credits |
| `Cargo.lock` | upstream's entries with this fork's pin |
| `crates/engine-core/src/lib.rs` | the fork's modules beside upstream's |
| `crates/engine/tests/it/main.rs` | both sides' trial modules |
| `crates/ui-egui/src/canvas.rs` | the fork's canvas hooks in upstream's file |
| `crates/ui-egui/src/canvas/document_windows.rs` | both sides' window handling |

## Gates

`cargo xtask ci lint` - **9 of 9 pass** (fmt, egui-fork, clippy, layers, panel-commands, test-binaries,
scorecard, wasm, i18n) in 448 s. `cargo xtask parity` exit 0. `cargo test -p photocraft-engine --test
panic_hunt -- --ignored` exit 0 (1 passed). `cargo xtask test-corpus` **1,239 / 746 / 670 passed, 0
failed**.

## The suite

**16,387 passed / 0 failed / 97 skipped** in 1,920 s, with the printing-DLL trial run on its own (0.01 s, passed) because it hangs under the full suite. The release executable is 326,026,240 B and starts (window 'PhotoCraft').

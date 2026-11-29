# 01 - craft-libs: the merge

`19c98d6f5` + `upstream/main` `07a8c471e` -> `38cd9c4d7`. Upstream brought 307 commits (161 non-merge)
over 310 files (+12,961 / -4,518), 2026-11-27 to 2026-11-28.

## The two conflicts

### `CHANGELOG.md`

Both sides add their newest entry below the header: the fork keeps `## v1.1.3`, upstream adds
`## Unreleased` (the StencilCraft document model). The merge keeps both, upstream's block first because it
is the newest, then the fork's released versions newest-first. `## v1.1.4` was added after the merge with
this round's entry.

### `crates/color-ui/src/ui/picker/channel.rs`

Three hunks, all on the units cell's double-click count. Upstream replaced the free functions
`memory::take`, `memory::peek_copy` and `memory::put` with one slot accessor keyed by an id:

- `crates/ui-contract/src/runtime/memory.rs:672` - `pub fn shown<T: Slot>(&mut self, id: Id) -> &mut T`,
  reading the `SHOWN` tier.
- `crates/ui-contract/src/runtime/memory.rs:907` - `pub fn sub(base: Id, tag: impl Hash + Debug) -> Id`,
  which builds the key the slot is stored under.

The merge takes upstream's side in all three hunks and drops the now-unused
`use craft_ui::runtime::egui::memory;` import (the first pass left it and `clippy -D warnings` named it:
`error: unused import: craft_ui::runtime::egui::memory`).

## The repair `c1c3809c2`

- The units cell's `update` reads and writes `*cx.core.memory.shown::<Option<(f64, u32)>>(first)` under
  `sub(cx.core.id, "units-first-click")`, as upstream's own cell does.
- `CHANGELOG.md` opens at `## v1.1.4`.

## What the merge answered on its own

Files whose merged content differs from **both** parents (17 of the 260 the merge touched):

| file | the answer |
|---|---|
| `CHANGELOG.md` | upstream's `Unreleased` above the fork's releases |
| `crates/color-ui/src/ui/picker/channel.rs` | upstream's `shown` slot, the fork's cell body |
| `crates/font-manager/src/picker.rs` | both sides' additions kept |
| `crates/font-manager/src/picker/rank.rs` | both sides' additions kept |
| `crates/font-manager/src/picker/rows.rs` | both sides' additions kept |
| `crates/font-manager/tests/it/picker.rs` | both sides' additions kept |
| `crates/ui-contract/src/primitives/mod.rs` | the layer-2 re-exports after upstream's move |
| `crates/ui-contract/src/runtime/egui/mod.rs` | the module list both sides added to |
| `crates/ui-contract/src/runtime/egui/text_edit.rs` | both sides' edits in one file |

## Gates

`cargo check --workspace --all-targets` finished in 5 m 33 s with no error (no repair was needed to
compile). `cargo fmt --all -- --check` clean. `cargo clippy --workspace --all-targets -- -D warnings`
passes after the unused import is gone. `craft-design-lint` reports 28 of 28, `mapped_crates_have_no_findings`
among them. The workspace runs **20,797 passed / 0 failed / 67 skipped** in 1,240 s; `craft-ipc`'s
`resolve_points_at_a_private_craft_dir` fails with no `LOCALAPPDATA` in the shell and passes with it set
(measured both ways), so the shell, not the code.

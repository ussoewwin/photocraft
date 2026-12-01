# craft-libs, the fork's code

Range merged: `f6aeb6b15..a83c3b4e3` (663 commits, 429 of them non-merge) into the fork's `main` at
`3ca4aacc2`. The merge is `32c35f395` and touches 719 files, +40,603 / -3,937 lines.

## The conflicts

Four files conflicted. Each answer keeps both sides; nothing was resolved by picking a side wholesale.

| file | the two sides | the answer |
|---|---|---|
| `crates/raster3d/src/raster.rs` | upstream factored the barycentric crossing into `crossing_f64(a, b, da, db)`; the fork held the inline form | upstream's call, with the fork's values passed unchanged |
| `crates/ui-contract/src/runtime/focus/policy.rs` | upstream added `with_shift_tab_leaves`; the fork held `with_space_activation` and `with_space` | the three constructors side by side; no constructor lost |
| `crates/ui-contract/src/runtime/keys/input.rs` | upstream added `releases` and `Access(Focus)`; the fork held the Space rule | upstream's coverage, the fork's Space branch kept, its braces closed |
| `crates/ui-widgets/src/buttons/button.rs` | both sides added an import | both imports |

## The repairs

Five commits, each one cause.

| commit | what it repaired | why |
|---|---|---|
| `dbed81e9c` | the `ends_pass` match's braces, opened by the conflict resolution | the merge left the arm unclosed; it would not build |
| `20393d2d02c` | `raster3d`'s four `needless_range_loop` sites | `clippy -D warnings` refused them; the arrays are iterated instead of indexed |
| `b814b3be02a` | `Input::Pointer` set to Enter, as an intermediate | the fork's explicit-Space design, before the measurement below |
| `21e9fd81fc2` | `Input::Pointer` back to `Both` | upstream made Both the pointer default in this range; the fork's own Space constructors still name Space where a stop wants it |
| `f3f4b0039ce` | `route.rs`: the Space branch split in two | a stop that names Space keeps hold-then-release; a stop that takes the default answers on the press, as upstream's Both does |

## The files that differ from both parents

Measured over the 719 files the merge touched: 18 differ from **both** parents. Two are generated or pins,
eleven carry upstream's change plus the fork's own line, and the rest are the fork's alone.

| file | what makes it neither parent |
|---|---|
| `Cargo.lock` | regenerated against the merged manifests |
| `crates/raster3d/src/raster.rs` | upstream's `crossing_f64` plus the fork's iterator form of the corner loops |
| `crates/raster3d/tests/it/reference/effectcraft/raster.rs` | the same, on the reference trial |
| `crates/ui-contract/src/runtime/focus/policy.rs` | `Both` for the pointer, the fork's two Space constructors beside upstream's shift-tab |
| `crates/ui-contract/src/runtime/keys.rs` | upstream's `releases` and placed Access requests, with the fork's Space fields |
| `crates/ui-contract/src/runtime/keys/input.rs` | upstream's release reading, the fork's Space-hold branch |
| `crates/ui-contract/src/runtime/keys/route.rs` | upstream's routing, the fork's `PressRoute::Space` and `space_held` |
| `crates/ui-contract/src/runtime/layout_memory.rs` | the fork's doc line on `note`, where upstream's is gone |
| `crates/ui-contract/src/primitives/mod.rs` | the re-export of `ColorRanges` from `runtime::egui::text_ink` |
| `crates/ui-contract/tests/it/runtime/mod.rs` | the fork's `key_releases` module beside upstream's |
| `crates/ui-widgets/src/buttons/button.rs` | both imports |
| `crates/ui-widgets/src/buttons/icon_button.rs` | the fork's `OVER_PICTURE` custom variant |
| `crates/ui-widgets/src/buttons/link.rs` | the fork's `Shade` style key |
| `crates/font-manager/src/picker.rs` | the fork's `NameClick` |
| `crates/font-manager/tests/it/picker.rs` | the trial for `NameClick` |
| `crates/pages/tests/it/views.rs` | the raster page placement trial |
| `crates/automation/tests/it/control.rs` | the fork's later-frame request trial |
| `.github/workflows/workspace.yml` | the fork's codec shard in the CI matrix |

## The locks and pins

`Cargo.toml` keeps the fork's 42 framework pins at `f3f4b0039ce9145af5fdabaaf12c8825b1ddd5fa`; `Cargo.lock`
holds 192 such entries after the merge. The egui family stays at `07c20531f89717e461c0f387dd1f9649553f9321`,
which `crates/craft/src/egui_fork.rs:6` also names.

## Measured

| gate | result |
|---|---|
| `cargo check --workspace --all-targets` | exit 0 (7m05s) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 (2m12s) |
| `cargo fmt --all -- --check` | clean |
| `craft-design-lint` | 28/28 |
| crate trials (12 crates) | 3,888 / 3,888 passed (170.694 s) |
| workspace suite | 21,690 passed / 0 failed / 67 skipped (1,070.168 s) |

## The Git store

`git fetch` failed in this repository before the merge (`git-pack-objects died`, `bad tree object`): the
partial clone was missing 200 objects. Repaired by lifting the promisor, `fetch origin --refetch`,
`reflog expire --expire=now --all` and `prune --expire=now`; a full `git fsck` then reported zero broken
objects. Cargo's git cache (`%USERPROFILE%\.cargo\git\db\craft-libs-d830b991a08c6c3d`) was rebuilt as a bare
clone of this working copy, because the fork's commits exist nowhere upstream.

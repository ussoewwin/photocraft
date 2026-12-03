# 2026-12-03 v1.5.5 Round: `craft-libs` Merge & Verification (`v1.2.2`)

## Upstream Range & Merge

- **Upstream range:** `dbcdfc8354..e579081870` (9 commits total, 7 non-merge commits)
- **Merge commit:** `4787447762a950e1dcb15f50f1a7027449c9da32`
- **Merge diffstat (`4787447762a9^1..4787447762a9`):** `4 files changed, 138 insertions(+), 10 deletions(-)`
- **Conflict / dual-modified files:** `0` (`--remerge-diff` clean; `0` kept files differing from both parents)

### Upstream Commits Integrated

1. `0b4e470f69` — `ui-contract: a check box row keeps room for its label before taking the label column (photocraft#18833)`
2. `1018d4774b` — `ui-widgets: keep the wrapped-label trial below the label's one-line width (photocraft#18833)`
3. `9aef252d66` — `ui-widgets: a check box starting a row keeps its label whole across resizes (photocraft#18833)`
4. `86d13f2306` — `ui-contract: a sized layer measures in its placement's rect, not the opener's flow (photocraft#18850)`
5. `368b3020c5` — `ui-panels: format the side-button trial (photocraft#18850)`
6. `d0ae517a81` — `ui-contract: read a sized layer's placement as its host does (photocraft#18850)`
7. `acd0fa1fcd` — `ui-contract: measure a sized layer's placement with the container's own tokens (photocraft#18850)`

## Post-Merge Repair Commit (`e35a156926`)

Upstream's new trial `a_sized_dialog_shown_after_the_apps_panels_keeps_its_side_buttons_in_a_column` in `crates/ui-panels/src/dialog/trials.rs` introduced two `craft-design-lint` violations:
1. Inline numeric `Vec2::new(700.0, 400.0)` inside `.overlay(|overlay| overlay.size(...))`.
2. Direct `ui.allocate_space(Vec2::new(ui.available_width(), ui.available_height()))` violating `contract/allocate`.

Repair (`e35a15692685a07e98fb36c891ca650e19f847a4`):
- Extracted `const SIZED_DIALOG_ROOM: Vec2 = Vec2::new(700.0, 400.0);` in `crates/ui-panels/src/dialog/trials.rs`.
- Annotated `ui.allocate_space(...)` with `// design: allow[contract/allocate](the trial fills the flow before opening the dialog to reproduce photocraft#18850)`.
- Registered the matching single-count `sized-dialog-trial-panels-room` exception entry (`rule = "contract/allocate"`, `kind = "marker"`, `count = 1`) in `design/exceptions/craft-ui-panels/dialog.toml`.

## Verification Results on `e35a156926`

| Gate / Suite | Result | Elapsed |
|---|---|---:|
| `craftlibs_design_lint` (`craft-design-lint --all-targets`) | 28 passed, 0 failed | 85.64s |
| `craftlibs_fork_tests` (14-crate pack + `craft-pages --features screen-testing --lib`) | 4635 + 129 passed, 0 failed | 562.40s |
| `craftlibs_clippy` (`cargo clippy --workspace --all-targets -- -D warnings`) | exit 0 | 73.97s |
| `craftlibs_workspace_tests` (`cargo nextest run --workspace --all-features --no-fail-fast --test-threads 4`) | 22355 passed (5 slow), 62 skipped | 1928.12s |

`target/` deleted after verification (`0.0 GB` remaining; `fork/main` pushed at `e35a15692685a07e98fb36c891ca650e19f847a4`).

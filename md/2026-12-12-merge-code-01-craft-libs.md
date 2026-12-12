# 01 — craft-libs: the upstream merge (`256a4795cc` → `4647d76758`)

## The range

| fact | value |
|---|---|
| fork base | `256a4795cc` (`v1.2.8` + `md/README.md`) |
| upstream tip merged | `bb100acc47` |
| last round's upstream tip | `112cb2c596` |
| upstream range | `112cb2c596..bb100acc47` |
| commits | **693** total, **409** non-merge |
| files | **566** |
| lines | `+32,056 / -2,535` |
| merge commit | `4647d76758` (`v1.2.9` on `774635b54a`) |

## Conflicts resolved (`2`)

1. `crates/ui-contract/src/runtime/keys/input.rs`:
   - **Role.** Normalises each pass's raw input events through `Strip::event`, `Strip::ends_pass`, and `input_hook`.
   - **What it does.** Preserves fork `space_releases` and `batch.space_release_pending` computation beside upstream's `(keyed, visible)` return tuple and `let mut keyed = None;`.
   - **If reverted / How checked.** Reverting `space_release_pending` breaks `route::space_held` activation; reverting `(keyed, visible)` breaks compilation. Checked by `craftlibs_fork_tests` (**6,301 passed, 2 skipped** + `craft-pages` **162 passed**) and `craftlibs_workspace_tests` (**29,138 passed, 79 skipped**).
2. `crates/ui-contract/src/testing/surface.rs`:
   - **Role.** Exposes egui surface helpers and surface-limit trials under `crate::testing::surface`.
   - **What it does.** Keeps fork's `#[doc(hidden)] pub fn root_widget` alongside upstream's `active_surface_limits_restore_same_layer_and_release_on_return_and_unwind` and `active_surface_limits_keep_ancestors_available_while_descendants_run` trials.
   - **If reverted / How checked.** Reverting `root_widget` breaks `activation` trials; reverting the two trials drops upstream `limit_surfaces` coverage. Checked by `craftlibs_fork_tests` (**6,301 passed**) and `craftlibs_workspace_tests` (**29,138 passed**).

## Mechanical two-sided audit (§3.8)

`run_mechanical_merge_audit` returned `dropped_upstream_count = 0`, `lost_fork_count = 0` across **19** kept files differing from both parents.

## Suites (all exit 0 at `4647d76758`)

| stage | result | elapsed |
|---|---|---|
| `craftlibs_design_lint` | **103 passed** | 290.3 s |
| `craftlibs_fork_tests` | **6,301 passed / 2 skipped** + `craft-pages` **162 passed** | 565.55 s |
| `craftlibs_clippy` | exit 0 | 340.68 s |
| `craftlibs_workspace_tests` | **29,138 passed (10 slow) / 79 skipped** | 2,914.17 s |

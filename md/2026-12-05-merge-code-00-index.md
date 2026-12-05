# 2026-12-05 v1.5.6 Merge Documentation Index

This round re-syncs both repositories to the current upstream `main`, resolves every conflict in
upstream's favour where upstream had already solved the same problem, keeps the fork's own
capabilities intact, repairs the one post-merge regression by restoring the upstream test file
verbatim, and verifies all ten suites before publishing `v1.5.6`.

## Document Map

| Document | Scope |
|---|---|
| `2026-12-05-merge-code-00-index.md` | Round overview, commit graph, and verification summary |
| `2026-12-05-merge-code-01-craft-libs.md` | `craft-libs` upstream sync (`adcd6b76c1..d056a1a1f9`), merge audit, and 4-suite results |
| `2026-12-05-merge-code-02-photocraft.md` | `photocraft` merge (`48be1a73a0..f70dc2b6f6`), 5 conflicts, pin realignment, repair, and 6-stage results |
| `2026-12-05-merge-code-03-upstream-inventory.md` | Complete inventory of upstream commits, kept dual-modified files, and cross-repo API changes |
| `2026-12-05-merge-code-04-upstream-code.md` | Detailed code-level resolution notes, upstream triggers, and what the fork kept |

## Repository States

| Repository | Prior Tag | Merge Commit | Verified Code `HEAD` | Next Tag |
|---|---|---|---|---|
| `craft-libs` | `v1.2.2` | `bd781e62f8169adc246e1435bd191f60b6f0de2f` | `bd781e62f8` | `v1.2.3` |
| `photocraft` | `v1.5.5` | `c2edfabefbdd` | `5a9eb99bb5` | `v1.5.6` |

## Commit Graph

- `craft-libs`: `adcd6b76c1` (fork, upstream `d056a1a1f9` merged) -> `bd781e62f8`
- `photocraft`: `48be1a73a0` (fork, upstream `f70dc2b6f6` merged) -> `c2edfabefb` -> `5a9eb99bb5` -> `49714c778d` (changelog)

## Verification Totals

- **`craft-libs` (`bd781e62f8`)**:
  - `craftlibs_design_lint`: `28 passed` (`47.27s`)
  - `craftlibs_fork_tests`: `4836 passed` (`551.82s`)
  - `craftlibs_clippy`: `129 passed` (`96.63s`)
  - `craftlibs_workspace_tests`: `22860 passed (5 slow), 63 skipped` (`1770.98s`)
  - mechanical two-sided audit: `dropped_upstream=0`, `lost_fork=0`
- **`photocraft` (`5a9eb99bb5`)**:
  - `photocraft_gates`: 9/9 steps exit 0 (`98.33s`), menu parity `671 / 671 live (100.0%)`
  - `photocraft_targeted_tests`: `4250 passed (5 slow), 12 skipped` (`photocraft-engine-core`) + `179 passed, 6606 skipped` (`photocraft-ui-egui`) (`423.19s`)
  - `photocraft_workspace_tests`: `19677 passed (5 slow, 1 flaky), 102 skipped` (`1581.25s`)
  - `photocraft_panic_hunt`: exit 0 (`20.32s`)
  - `photocraft_test_corpus`: `700 passed` in the release corpus suite, `782 passed` in `photocraft-io`, `1319 passed` in the engine suite (`81.79s`)
  - `photocraft_build_release`: `photocraft.exe` (`320,222,208 B`, `4C19316D41B427BC`), `photocraft.pdb` (`23,220,224 B`, `BCC4B6D881F80B27`), `photocraft-cli.exe` (`141,607,936 B`, `237F608DC054E99D`), `photocraft_cli.pdb` (`11,456,512 B`, `041DCA566707E4F2`) (`1600.69s`, `4/4` backup match, `photocraft-cli 0.23.1 (dev build, 5a9eb99bb)`, smoke test `EXITED: 0`)

## Pin Alignment

| Dependency | Revision | Source |
|---|---|---|
| `craft-libs` (44 manifest references) | `bd781e62f8169adc246e1435bd191f60b6f0de2f` | `ussoewwin/craft-libs` |
| `egui` (`craft::egui_fork::REV`) | `399fc6e0ea65059e37de680f11ebbd177bf7d4ff` | `storytold/egui` |
| `winit` | `3fd7ae64762f82a73b78bd24f453f82c4291067d` | `ussoewwin/craft-libs` |

# 2026-12-12 — the round's merge and repair record (index)

This round merges `storytold/craft-libs` (`112cb2c596..bb100acc47`, `693` commits / `409` non-merge) at `4647d76758` (`v1.2.9`), merges `storytold/photocraft` (`dd5bf443c1..6f2c920b2f`, `777` commits / `469` non-merge) at `bdb0c0ce46`, pins all `46+2` manifest references and `107` `Cargo.lock` entries to `4647d76758`, and repairs post-merge deltas at `2971165f9d` (`v1.6.3`).

| | repository | commit | meaning |
|---|---|---|---|
| craft-libs merge | `ussoewwin/craft-libs` | `4647d76758` | `upstream/main` `bb100acc47` merged into `256a4795cc` (`2` conflicts resolved) |
| photocraft merge | `ussoewwin/photocraft` | `bdb0c0ce46` | `upstream/main` `6f2c920b2f` merged into `ab1e007fff` (`8` conflicts resolved) |
| photocraft repair | `ussoewwin/photocraft` | `2971165f9d` | `pick_cmds::pick_target_with_locked` 5th arg (`pasteboard = true`), `layer_transfer` / `document_windows` upstream alignment |

Measured ranges:

- `craft-libs` upstream: `112cb2c596..bb100acc47`, **693 commits** (409 non-merge), **566 files**, `+32,056 / -2,535`.
- `photocraft` upstream: `dd5bf443c1..6f2c920b2f`, **777 commits** (469 non-merge), **519 files**, `+30,253 / -1,936`.
- `photocraft` post-merge repair `bdb0c0ce46..2971165f9d`: **4 files**, `22 insertions / 4 deletions`.

The documents:

- [01 — craft-libs: the upstream merge](2026-12-12-merge-code-01-craft-libs.md)
- [02 — photocraft: the upstream merge and repairs](2026-12-12-merge-code-02-photocraft.md)
- [03 — upstream inventory, every commit](2026-12-12-merge-code-03-upstream-inventory.md)
- [04 — the upstream code that forced each answer](2026-12-12-merge-code-04-upstream-code.md)

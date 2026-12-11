# 2026-12-11 — the round's merge and repair record (index)

This round moves the fork onto craft-libs `0b16064e66` (its merge of upstream `112cb2c596`) and pins photocraft to it. Photocraft itself had no upstream commits to merge: its upstream `main` stood at `dd5bf443c1`, which the tree already contained (`59139499bf`). The round's photocraft work is the pin move (`9ddb4ef2fe`) and one test repair (`a62c9a1c9d`).

| | repository | commit | meaning |
|---|---|---|---|
| craft-libs merge | `ussoewwin/craft-libs` | `0b16064e66` | `upstream/main` `112cb2c596` merged into `7308f0f600` |
| photocraft pins | `ussoewwin/photocraft` | `9ddb4ef2fe` | 46 `Cargo.toml` references, `Cargo.lock`, `crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml` move to `0b16064e66` |
| photocraft repair | `ussoewwin/photocraft` | `a62c9a1c9d` | `canvas::move_ui::tests` allows the drag snapshot to arrive inside the drag's first frame |

Measured ranges:

- craft-libs upstream: `775747491d..112cb2c596`, **205 commits** (105 non-merge), **156 files**, `+5,259 / -458`.
- photocraft since its latest merge `59139499bf`: `CHANGELOG.md`, `Cargo.toml`, `Cargo.lock`, `crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml`, `crates/ui-egui/src/canvas/move_ui/tests.rs` — 6 files, `206 insertions / 187 deletions`, across the previous round's release record (`ca9488731f`), this round's pin move (`9ddb4ef2fe`) and the test repair (`a62c9a1c9d`).

The documents:

- [01 — craft-libs: the upstream merge](2026-12-11-merge-code-01-craft-libs.md)
- [02 — photocraft: the pin move and the test repair](2026-12-11-merge-code-02-photocraft.md)
- [03 — upstream inventory, every commit](2026-12-11-merge-code-03-upstream-inventory.md)
- [04 — the upstream code that forced each answer](2026-12-11-merge-code-04-upstream-code.md)

Frozen upstream tips at publication (the release gate's frozen-tree rule): photocraft `dd5bf443c1` (tested `a62c9a1c9d`), craft-libs `112cb2c596` (tested `0b16064e66`). Upstream moved on while the suites ran. Measured immediately before publication, photocraft was 15 commits behind and craft-libs 128; neither movement is a reason to re-merge: the tested tree is what ships, and the gate reports the drift instead of blocking on it.

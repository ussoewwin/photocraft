# 2026-12-18 Upstream Merge Code Index (`v1.6.9` / craft-libs `v1.3.4`)

- **PhotoCraft merges this round:** `e1b3598b94` (upstream `70bc214c87`), `4145cc0f1f` (upstream `1eff3e323a`) and `b88b7a7ad5` (upstream `faff58fc1d`, `114 files changed, 5,768 insertions(+), 280 deletions(-)`); the release record is measured against `b88b7a7ad5`.
- **Post-merge commits after `b88b7a7ad5`:**
  - `e85090c069` Pin craft-libs at d9671b1eb828 after merging upstream faff58fc1d
  - `d19f9fdf80` prefs: the dialog's auto language uses the app's system-language resolution
  - `67db5dc7fa` app: the select.rect command reply keeps the upstream shape (null unless noPixels)
  - `5cf250aaea` Pin craft-libs at 071b52331bf9 (gradient overlay add band port)
  - `975076e01a` rustfmt: format the select.rect reply guard in app/commands.rs
  - `6eec87cec4` app: move the select.rect reply shape into app_reply (clippy cognitive complexity 32/30)
- **Pinned `craft-libs` revision:** `071b52331bf94e11f55298fa205938e27e6d25b9` (fork main: upstream `e4c775e77d..c761a3a993` merged at `ae4ec10628`, repairs `b59b6ad4b4`, `d9671b1eb8`, `071b52331b`).
- **Pinned `egui` / `winit` / `craft-i18n`:** `2bb73d8a200c75634e547460124e6ed1b280547f` / `60d49bec0ab21a0f085dd0f89587771d42fdeda4` / `e56d26244bbac099bfd42e23fb12f78a4be418a7`
- **Why the pin stops at `071b52331bf9`:** upstream craft-libs main after `c761a3a993` carries the `RecentBrush` / `BrushPickerState::recent` API change (42644d31d7, 1fe610ad1e) that upstream photocraft `faff58fc1d` (pin `639396c9`) has not adopted; its `brush_picker_recent_tests.rs` still reads `state.recent` as keys, so the fork pins the compatible `071b52331bf9`, which carries upstream `639396c9`'s gradient `parts.rs` change as a port. The newer tip merge (`8b815ed1ee`, `b19c16cd77cd`, upstream `0c07ecc406`) is preserved on branch `backup-tip-merge-20261218`.

## Documents in This Set

1. [01 — craft-libs pin & cross-repo changes](2026-12-18-merge-code-01-craft-libs.md)
2. [02 — PhotoCraft conflict resolutions & post-merge adaptations](2026-12-18-merge-code-02-photocraft.md)
3. [03 — Upstream range & verification inventory](2026-12-18-merge-code-03-upstream-inventory.md)
4. [04 — Upstream code behind each resolution](2026-12-18-merge-code-04-upstream-code.md)

# 2026-12-20 Upstream Merge Code Index (`v1.7.1` / craft-libs `v1.3.6`)

- **PhotoCraft merge this round:** `f2cc8be634` — upstream `358366205d` (`540 files changed, 28479 insertions(+), 3513 deletions(-)`), keeping the fork's code across 52 dual-modified files.
- **Post-merge commits after `f2cc8be634`:**
  - `a98c027113` photocraft: refresh Cargo.lock for the craft-libs 87000f695df2 pins after the upstream merge
  - `fdab421953` photocraft: adapt prefs tests to the fork's craft-libs (ThemeChoice::Mode, AppearanceGroup Mode, suit scope, UI Language labels)
  - `9ad6703162` photocraft: read the Presentation labels below their heading (AppearanceGroup also draws UI Font Size)
  - `49d313c239` photocraft: rustfmt the Presentation label test helper
  - `8aa943225e` photocraft: the chip picker anchor test expects the content-fit height (not the 360 fixed default)
- **Pinned `craft-libs` revision:** `87000f695df20b3c2bbd04218efdfc40df2eeb66` (fork main: upstream `299d1c0bc2..9445575783` merged at `4ee84199ce`, repairs `8669a5ffd9`, `87000f695d`).
- **Pinned `egui` / `winit`:** `600b52a40c0198f45567e3768eb359182aae7675` / `60d49bec0ab21a0f085dd0f89587771d42fdeda4`
- **Upstream scale:** photocraft `9ee205c4b2..358366205d` = 680 commits (381 non-merge); craft-libs `299d1c0bc2..9445575783` = 236 commits (142 non-merge).
- **Fork features kept:** the brush preset chip popup content fit (`brush_picker_content_size`, the `CHIP_POPUP_SIZE` 280 x 360 opening removed), the 26th fork marker `japanese_kana_sample`, `JAPANESE_FONT_SAMPLE`, the craft-libs fork rules (Kana sample / `sample_choice_auto`, `Step::types()` withdrawal, `space_release_pending`, settings item key `/` normalization, `display_path` roots), `LamaCleaner`, `Sam3Select`, `closeGaps`, and `cut` / `cut_source` / `prior_src` snapshot rollback.

## Documents in This Set

1. [01 — craft-libs pin & cross-repo changes](2026-12-20-merge-code-01-craft-libs.md)
2. [02 — PhotoCraft conflict resolutions & post-merge adaptations](2026-12-20-merge-code-02-photocraft.md)
3. [03 — Upstream range & verification inventory](2026-12-20-merge-code-03-upstream-inventory.md)
4. [04 — Upstream code behind each resolution](2026-12-20-merge-code-04-upstream-code.md)

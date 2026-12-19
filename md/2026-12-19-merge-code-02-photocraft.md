# 02 — PhotoCraft conflict resolutions & post-merge adaptations

## Merge in this round

- `fc115fd3f8` — upstream `3257bf2425` (`778 files changed, 44237 insertions(+), 8743 deletions(-)`), 15 conflicts and 66 kept files differing from both parents.

## Conflict resolution (`fc115fd3f8`)

- `Cargo.toml`, `Cargo.lock` — pins: the merge carried upstream's `storytold/craft-libs` `af81ae11` refs; re-synced to the fork `fd5a6023af` (49 manifest refs, 112 `Cargo.lock` entries) in `fdb08e94cb`.
- `README.md` — kept the fork's README: its own `logo.png` and PhotoCraft heading, "Based on PhotoCraft … this fork …", the brand-terms note, 74 tools, the fork's closing credit.
- `crates/engine-core/Cargo.toml`, `crates/ipp/Cargo.toml` — pin restored to `ussoewwin/craft-libs` `fd5a6023af` (the merge had upstream's `storytold` `af81ae11`).
- `crates/engine-core/src/cmd/layer_copy_cmds.rs` — re-applied the fork `cut` / `cut_source` / `CutParts` / `prior_src` snapshot rollback / `cut_id` landing on upstream's `copy_to_document`.
- `crates/engine-paint/src/cmd/paint_cmds.rs` — re-applied the fork `closeGaps`: `parse_close_gaps`, `bucket_fill_inks_with_gap_closing`, `bucket_region_rgba8_with_gap_closing`, `WandMatch { close_gaps, .. }` / `wand_region_on`, the params text.
- `crates/ui-egui/src/canvas/tools/mod.rs` — `Tool::Sam3Select` joins the Retouch family arm.
- `crates/ui-egui/src/dialogs/file_ui/custom_paper_tests.rs` — took upstream's file (`app_with_document_in_en_us`, `app_with_document_configured`, `PaperMenuDirection` / `choose_paper` for the virtualized paper list).
- `crates/ui-egui/src/dialogs/layer_style.rs` — took upstream's file (`pattern_field`, `pattern_picker`, `group_titles`, OuterGlow-only noise move, `preview_swatch_image`, `preview_patterns`).
- `crates/ui-egui/src/i18n.rs` — the fork's `JAPANESE_FONT_SAMPLE` row built into upstream's `new_framework_i18n()`.
- `crates/ui-egui/src/panels/layers.rs` — the fork's `let _ = super::layer_filter_ui::deselect_hidden(app);` and its comment.
- `crates/ui-egui/src/panels/panel_docking.rs` — upstream's comment (rows 2-3 grid) with the fork's `let blend_min = cx.text_width(TypeRole::Body, tl!("Normal")) + select_chrome;`.
- `crates/ui-egui/src/state.rs` — `assert_eq!(Tool::ALL.len(), 74);` (was 72).
- `crates/ui-egui/src/state/tool.rs` — the fork tools `LamaCleaner` and `Sam3Select` (names, labels, shortcuts, `from_name` aliases, `Tool::ALL` 72 → 74).

## Post-merge repairs after `fc115fd3f8`

- `fdb08e94cb` — pins: sync craft-libs to `fd5a6023af` (`egui` `327a96f9`), 49 pins, 112 `Cargo.lock` entries.
- `17762a4833` — `crates/ui-egui/src/theme.rs` (`AccentIndicator` / `AccentFill` / `TextOnAccentFill`, `histogram_bg` from `text.muted` at alpha 0x80), `canvas/tile_overlay.rs` (`text.on_picture`), `menus/invoke.rs` (`ThemeChoice::Mode(ModeChoice::…)`), `prefs_ui/appearance.rs` (`ThemeMenu::of` + `Selection`), `app/framework.rs` (scoped `SuiteClient`: `photocraft_app_id()` / `photocraft_scope()`, `shown(&scope)`, `accepted().choice(&scope)`, `change(scope, change)`, `theme_name` behind a cfg(test) gate), `prefs_ui/custom_rows.rs` (`AppearanceGroup` replacing the removed `AppearancePage`, `Option<SuiteView>` from `app_view(&id)`, draft favourites overlaid, `AppearanceAction::Favorite`), and the test call-sites (`control/tests.rs`, `i18n/tests.rs `new_framework_i18n`, `prefs_ui/tests.rs`).
- `0dad2e5d5d` — regenerated `docs/parity-checklist.md` (707 of 709 menu items live) and `docs/scorecard.md`.
- `0a120773b2` — `prefs_ui/tests.rs`: `theme_rows` recurses into `Node::Submenu`; `ThemeChoice::Mode(ModeChoice::System)`; the favourite rows through `ThemeMenu::items`; `shown(&photocraft_scope())`; the `Mode` label.
- `bcc879b2e4` — `prefs_ui/tests.rs`: the theme star test uses the visible `ArtCraft` row and the `Add to Favorites` / `Remove from Favorites` buttons.
- `1424b66bec` — `menus/appearance_menu_trials.rs` hovers `Light Theme` before clicking the theme row; `menus/tests.rs` `current_choice` reads the `mode:` field of the `ThemeMenu` Debug text (`Dark` after a pick).

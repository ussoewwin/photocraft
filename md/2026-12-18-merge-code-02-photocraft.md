# 02 — PhotoCraft conflict resolutions & post-merge adaptations

## Merges in this round

- `e1b3598b94` — upstream `70bc214c87` (`1018 files changed, 94142 insertions(+), 8979 deletions(-)`), with post-merge repairs `b0dd3069c6e9` (`dialogs/layer_style.rs` LayerStyleAnswer follow-up + `toolbar_tool_cards.rs` fork tool cards), `18a8fea23632` (docs parity 683/685, scorecard 6/264 regenerated), `23a5e508ac61` (`fonts.rs` `#[allow(dead_code)]`) and `72bac1f4baef` (`select_menu.rs` `select.deselect` no-op returns `Value::Null`; the fifth `active_selection_delta(s, before_area)` kept as `let _ =` so fork markers stay 25/25).
- `4145cc0f1f` — upstream `1eff3e323a` (`227 files changed, 13472 insertions(+), 1304 deletions(-)`), with `d0ef2a66ea` (pins `d9671b1eb828`; fork English-names default `true` + `SavedPrefs::migrate` / `parse_prefs_json` reset a stored `true` before schema/JSON version 3 to an explicit `false`, per upstream #10321).
- `b88b7a7ad5` — upstream `faff58fc1d` (`114 files changed, 5768 insertions(+), 280 deletions(-)`), the measured merge.

## Conflict resolution (`b88b7a7ad5`)

- `crates/ui-egui/src/panels/panel_docking.rs` (whole-file conflict: our blob was CRLF, fork hunk at `blend_min`): took upstream `faff58fc1d`'s file (`toolbar_wrapped` / `fit_toolbar` / `toolbar_extra`, `ColumnArrow` import) and re-applied the fork hunk of `9aa33bbb4b`: `let blend_min = cx.text_width(TypeRole::Body, tl!("Normal")) + select_chrome;` plus its comment. Stored LF.

## Post-merge repairs after `b88b7a7ad5`

- `e85090c069` — pin craft-libs at `d9671b1eb828` (Cargo.toml, Cargo.lock, member manifests).
- `d19f9fdf80` — `crates/ui-egui/src/prefs/prefs_ui/dialogs.rs`: `language_of` resolves `auto` through `crate::i18n::system_lang()` (tests pin the system language to English) instead of the framework's `i18n.system_lang()`.
- `67db5dc7fa` — `crates/ui-egui/src/app/commands.rs`: `select.rect` reply on the app command path returns `null` for a nonempty result (upstream shape) while the engine Session keeps the measured summary.
- `5cf250aaea` — pin craft-libs at `071b52331bf9`.
- `975076e01a` — rustfmt of the `select.rect` reply guard.
- `6eec87cec4` — move the `select.rect` reply shape into the free function `app_reply(id, reply)` (clippy cognitive complexity of `run_command_at_depth` was 32/30).

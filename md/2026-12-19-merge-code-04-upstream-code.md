# 04 — Upstream code behind each resolution

## `crates/ui-egui/src/theme.rs` (`17762a4833`)

Upstream's token names at these lines (`3257bf2425`):

```rust
// upstream 3257bf2425 crates/ui-egui/src/theme.rs:332, 338-339, 349
            accent: c(ColorToken::AccentSolid),
            primary_bg: c(ColorToken::AccentStrong),
            primary_text: c(ColorToken::TextOnStrong),
            histogram_bg: c(ColorToken::DataBackdrop),
```

`17762a4833` renames them to `AccentIndicator` / `AccentFill` / `TextOnAccentFill` (name-only in the fork's palette map) and derives `histogram_bg` from `ColorToken::TextMuted` at alpha 0x80.

## `crates/ui-egui/src/app/framework.rs` and the scoped `SuiteClient` (`17762a4833`)

```rust
// upstream 3257bf2425 crates/ui-egui/src/app/framework.rs:548, 554, 578
        let suite = moved.then(|| ThemePrefs::of_suite(&self.suite.shown()));
                let chosen = self.suite.accepted().suite.clone();
                self.suite.change(change);
```

The merged craft-libs `SuiteClient` is scoped (`shown(&scope)`, `accepted().choice(&scope)`, `change(scope, change)`); the fork adds `photocraft_app_id()` / `photocraft_scope()` (`Scope::App` from `craft::theme::suite_apps()`).

## `crates/ui-egui/src/prefs/prefs_ui/custom_rows.rs` (`17762a4833`)

```rust
// upstream 3257bf2425 crates/ui-egui/src/prefs/prefs_ui/custom_rows.rs:115, 902
            suite: app.framework.suite().view(),
        let out = AppearancePage::new(&self.suite, Bind::bound(&mut change)).favorites(&favorites).text_size(false).system_dark(system_dark).show(ui);
```

The merged craft-libs removed `theme_store::ui::AppearancePage`; the fork uses `craft::ui::patterns::preferences::appearance::AppearanceGroup` with a `SuiteView` from `suite().app_view(&id)` and the draft `FAVORITE_THEMES` overlaid on the snapshot.

## `crates/ui-egui/src/panels/panel_docking.rs` (`fc115fd3f8`)

```rust
// upstream 3257bf2425 crates/ui-egui/src/panels/panel_docking.rs:485
        let blend_min = tokens.size.length.short.max(cx.text_width(TypeRole::Label, tl!("Normal")) + select_chrome);
```

The fork keeps `let blend_min = cx.text_width(TypeRole::Body, tl!("Normal")) + select_chrome;` (no `tokens.size.length.short` floor).

## `crates/ui-egui/src/menus/invoke.rs`, `prefs_ui/appearance.rs`, `menus/tests.rs` (`17762a4833`, `1424b66bec`)

```rust
// upstream 3257bf2425 crates/ui-egui/src/menus/invoke.rs:1328
        Some(ThemeChoice::System) => {
```

The enum is `ThemeChoice::Mode(ModeChoice::System | Light | Dark)`; `ThemeMenu::of(&themes, &shown)` replaced `ThemeMenu::new(rows, current)`, and the theme rows sit in the `Light Theme` / `Dark Theme` submenus (`placement` row lookup by `Node::Submenu` recursion in the prefs tests).

## `crates/ui-egui/src/state/tool.rs`, `state.rs`, `README.md`

```rust
// upstream 3257bf2425 crates/ui-egui/src/state/tool.rs:181
    pub const ALL: [Tool; 72] = [
// upstream 3257bf2425 crates/ui-egui/src/state.rs:1039
        assert_eq!(Tool::ALL.len(), 72);
```

The fork adds `LamaCleaner` (`"lamaCleaner"`, `"LaMa Cleaner Tool"`, `'B'`) and `Sam3Select` (`"sam3Select"`, `"SAM Selection Tool"`, `'W'`, `"✳"`); `Tool::ALL` is 74 and the README's tool count is 74.

## `crates/engine-paint/src/cmd/paint_cmds.rs` (`fc115fd3f8`)

```rust
// upstream 3257bf2425 crates/engine-paint/src/cmd/paint_cmds.rs:101-102
    let (tol, contiguous, aa) = (f(p, "tolerance", 32.0), b(p, "contiguous", true), b(p, "antiAlias", true));
    let opacity = opacity(p, "paint.bucket")?;
```

The fork re-applies `closeGaps` (`parse_close_gaps`, `bucket_fill_inks_with_gap_closing`, `WandMatch { close_gaps, .. }` / `wand_region_on`, the `"closeGaps":0..32=0` params text) on upstream's `bucket`.

## `crates/engine-core/src/cmd/layer_copy_cmds.rs` (`fc115fd3f8`)

```rust
// upstream 3257bf2425 crates/engine-core/src/cmd/layer_copy_cmds.rs:412-414
    let own = layer.mask.as_ref().filter(|m| m.linked).map_or(Rect::EMPTY, |m| m.surface.content_bounds());
    layer.children().unwrap_or_default().iter().fold(own, |r, l| r.union(&linked_mask_bounds(l)))
}
```

The fork's `check_layered`, `cut_source`, `CutParts`, the `selection` / `cut` params, the `prior_src` snapshot and the `cut_id` landing sit on upstream's `copy_to_document`.

## `crates/ui-egui/src/i18n.rs` and `i18n/tests.rs` (`17762a4833`)

```rust
// upstream 3257bf2425 crates/ui-egui/src/i18n.rs:59
fn new_framework_i18n() -> craft::i18n::I18n {
```

Upstream's builder has no `JAPANESE_FONT_SAMPLE` row; the fork adds `@id fontPicker.sample あいうえお` when the `ja` catalog lacks `fontPicker.sample`, and the test calls `new_framework_i18n()`.

## `crates/ui-egui/src/dialogs/layer_style.rs`, `dialogs/file_ui/custom_paper_tests.rs` (`fc115fd3f8`)

```rust
// upstream 3257bf2425 crates/ui-egui/src/dialogs/layer_style.rs:782
            if kind == EffectKind::OuterGlow {
// upstream 3257bf2425 crates/ui-egui/src/dialogs/file_ui/custom_paper_tests.rs:112
fn choose_paper(h: &mut Harness<'_, Box<PhotocraftApp>>, label: &str, direction: PaperMenuDirection) {
```

Both conflicts resolved to upstream's file: the Inner Glow rows now come from the framework spec (`OuterGlow` only moves Noise), the pattern picker/preview helpers and the virtualized paper list helpers replace the fork's older ones.

## `crates/ui-egui/src/panels/layers.rs`, `canvas/tools/mod.rs` (`fc115fd3f8`)

```rust
// upstream 3257bf2425 crates/ui-egui/src/panels/layers.rs:83-84
    let settings = &app.ui.layers_settings;
    // The tree borrows the app for the pass, so the filter and its switch (#18186) are bound through copies and stored
```

The fork adds `let _ = super::layer_filter_ui::deselect_hidden(app);` after the tree and `Tool::Sam3Select` in the Retouch family arm (`canvas/tools/mod.rs:255` area).

## Pins (`fc115fd3f8`, `fdb08e94cb`)

```rust
// upstream 3257bf2425 Cargo.toml:15
craft = { git = "https://github.com/storytold/craft-libs", rev = "af81ae11a00df835a43ee38d31f0fbe0f3c1f2cb", default-features = false }
// upstream 3257bf2425 Cargo.lock:1364
source = "git+https://github.com/storytold/craft-libs?rev=af81ae11a00df835a43ee38d31f0fbe0f3c1f2cb#af81ae11a00df835a43ee38d31f0fbe0f3c1f2cb"
```

The merge carried upstream's `storytold/craft-libs` pins; `fdb08e94cb` re-synced all 49 manifest refs and 112 `Cargo.lock` entries to `ussoewwin/craft-libs` `fd5a6023afd4835b2f5f21682fe72f13279af4a8`, `egui` `327a96f97134fe6b677b902a02534d4583043c4c`, winit `60d49bec0ab21a0f085dd0f89587771d42fdeda4`.

## `docs/scorecard.md`, `docs/parity-checklist.md` (`0dad2e5d5d`)

```markdown
// upstream 3257bf2425 docs/scorecard.md:14, 289
| [Automation](#automation) | 6 | 4 | 2 | 706 of 708 menu items live (99.7%) |
Menu wiring (`docs/parity-checklist.md`): 706 of 708 menu items live (99.7%). This counts dispatch, not behaviour.
```

After the merge the generators write 707 of 709 (Layer 189/191, headless 552 yes); the two files were regenerated with `cargo xtask parity` and `cargo xtask scorecard`.

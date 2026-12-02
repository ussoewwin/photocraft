# PhotoCraft, the fork's code

Range merged: `3ad08ee9c..3c0f99d02` (526 commits, 308 non-merge) into the fork's `main` at `3ad08ee9c`. Merge commit `b000083fa` touches 373 files (`+20,477 / -1,552` lines) at `behind upstream/main = 0`, followed by `29a94b6df`, `2f770c0c5`, and `cc326bd91`.

## The conflicts

| file | the two sides | the answer |
|---|---|---|
| `Cargo.toml` | upstream manifest pointed 42 dependency lines to `storytold/craft-libs` `fc3262f` (`egui` `07c205`, `winit` `f8b490`); fork pointed to `ussoewwin/craft-libs` | kept upstream manifest structure while pointing all 42 `craft-libs` lines to `https://github.com/ussoewwin/craft-libs` `466d69537f`, `egui` to `861d60a65c50850e995bbb3dcee7c1f3b06815f6` (matching `craft::egui_fork::REV`), and `winit` to `0dfcec0eb62fda5904137a63a6dd0c3d83295f45` |
| `Cargo.lock` | both regenerated | checked out upstream `Cargo.lock`, updated via `cargo metadata --format-version 1` (`192` `466d69537f` ref lines / `97` `ussoewwin/craft-libs` package entries) |
| `crates/ui-egui/src/tools/type_tool/fonts.rs` | fork held `english_font_names(preference, language)`; upstream added `PICKER_SCRIPTS: [FontScript; 13]` (`76c64f19e`) | kept both `english_font_names` (and its `font_state` call) and `PICKER_SCRIPTS` (and its `FontSourceState::source` call) |

## The follow-up commits

| commit | what it updated | why |
|---|---|---|
| `29a94b6df` | `docs/parity-checklist.md`, `docs/scorecard.md` | regenerated via `cargo xtask parity` (`663 -> 665` live items, `517 yes / 48 no / 100 unknown`) and `cargo xtask scorecard` (`9 of 204` unread settings), required by `cargo xtask ci lint` |
| `2f770c0c5` | `crates/engine-core/src/cmd/color_cmds/convert_profile_fogra39_tests.rs`, `crates/engine-core/src/cmd/mode_cmds/tests.rs` | aligned two Coated FOGRA39 CMYK tests with `craft-libs` PR #4055 (`ab87db1a15`, 49-point BToA trilinear regeneration) |
| `cc326bd91` | `crates/engine/tests/it/paint_in_channel_cmds.rs`, `crates/io/tests/it/pattern_fill_psd.rs`, `crates/engine-paint/src/cmd/color_replacement_cmyk_tests.rs` | aligned `Apply Image` roundtrip / CMYK PSD tolerances (`0.025` / `0.02`) and updated the 11 bit-exact FOGRA39/working-CMYK golden ink snapshots in `color_replacement_cmyk_tests.rs` to the `ab87db1a15` measurements (preserving `0.5/255` and `1/65535` pin precision) |

## Hunks with the four required descriptions

### 1. `Cargo.toml` & `Cargo.lock` (`b000083fa`)
1. **Role.** Pins workspace `craft-libs`, `egui`, and `winit` git dependencies and patch overrides.
2. **Hunk.** All 42 `ussoewwin/craft-libs` references use `466d69537f3bdbeee325369e44df3d5c3b034bb6`; `egui` uses `861d60a65c50850e995bbb3dcee7c1f3b06815f6`; `winit` uses `0dfcec0eb62fda5904137a63a6dd0c3d83295f45`; `Cargo.lock` locks cleanly with `--locked`.
3. **If reverted.** Fork `craft-libs` features disappear or `cargo xtask ci lint` rejects mismatched `egui_fork::REV`.
4. **How checked.** `photocraft_gates` (`craftlibs check`, `ci lint` `egui-fork` ok) and release `--locked` build exited 0.

### 2. `crates/ui-egui/src/tools/type_tool/fonts.rs` (`b000083fa`, lines 98–125)
1. **Role.** Builds font picker state and script filters (`FontSourceState`).
2. **Hunk.** Keeps `pub(super) fn english_font_names` beside `const PICKER_SCRIPTS: [FontScript; 13]`.
3. **If reverted.** Either Japanese UI family-name lookup breaks (`a_japanese_interface_lists_japanese_font_names_whatever_the_preference`) or Indic script filtering fails (`the_family_list_filters_by_an_indic_script`).
4. **How checked.** Both tests passed in `photocraft_targeted_tests` and `photocraft_workspace_tests`.

### 3. `docs/parity-checklist.md` & `docs/scorecard.md` (`29a94b6df`)
1. **Role.** Track live menu parity (`665/665`, 100.0%) and project metrics scorecard.
2. **Hunk.** Regenerated directly by `cargo xtask parity` and `cargo xtask scorecard`.
3. **If reverted.** `cargo xtask ci lint` fails at `scorecard` with `docs/scorecard.md is stale`.
4. **How checked.** `photocraft_gates` passed all 9 steps (`1,589.26s`).

### 4. `crates/engine-core/src/cmd/color_cmds/convert_profile_fogra39_tests.rs` (`2f770c0c5`, lines 28–37)
1. **Role.** Verifies sRGB -> Coated FOGRA39 ink separation across rendering intents against reference values.
2. **Hunk.** Sets uniform per-ink limit `2.5` (matching `craft-libs` `crates/cms/tests/fogra39.rs:439` `worst <= 2.5`) after `#1e3cc8` Absolute `bpc false` landed at `[90.6, 73.3, 0.0, 0.4]` vs `[92.6, 74.9, 0.0, 0.0]` under `ab87db1a15`.
3. **If reverted.** Fails `srgb_to_fogra39_matches_the_reference_inks` at `#1e3cc8` by ~0.01–0.04% above 2.0%.
4. **How checked.** `photocraft_targeted_tests` (`3,752 passed`) and `photocraft_workspace_tests` (`17,631 passed`).

### 5. `crates/engine-core/src/cmd/mode_cmds/tests.rs` (`2f770c0c5`, lines 1034–1038)
1. **Role.** Verifies `image.mode.{rgb,cmyk,lab,grayscale}` preserves rendered duotone ink appearance.
2. **Hunk.** Updates CMYK separation tolerance on line 1036 from `0.03` to `0.035` (`8-bit quadtone x=4` delta `0.0314` between 33-stop display gradient map and 49-point BToA separation).
3. **If reverted.** Fails `duotone_to_colour_modes_keeps_the_ink_colours` on 8-bit quadtone CMYK.
4. **How checked.** `photocraft_targeted_tests` and `photocraft_workspace_tests`.

### 6. `crates/engine/tests/it/paint_in_channel_cmds.rs` (`cc326bd91`, lines 865, 885, 910)
1. **Role.** Verifies CMYK `Apply Image` and Spot channel tone blending.
2. **Hunk.** Sets CMYK-via-RGB roundtrip tolerance to `0.025` (for `depth 16` `#00ffff` magenta residual `0.02098`) and `0.02` in `near` (for `0.01176` = 3/255 8-bit drift).
3. **If reverted.** Fails the three CMYK Apply Image trials.
4. **How checked.** `photocraft_workspace_tests` (`17,631 passed, 0 failed`).

### 7. `crates/io/tests/it/pattern_fill_psd.rs` (`cc326bd91`, lines 57, 83)
1. **Role.** Verifies pattern fill layers survive PSD / layered TIFF roundtrips in all colour modes and depths.
2. **Hunk.** Sets `tol = 0.025` when `mode == ColorMode::Cmyk` (measured `Cmyk/U8` delta `0.020608`, `Cmyk/U16` `0.020244`), keeping `0.02` for RGB/Grayscale/Lab.
3. **If reverted.** Fails both `pattern_fill_psd` CMYK assertions by `0.0002`–`0.0006`.
4. **How checked.** `photocraft_workspace_tests` (`17,631 passed, 0 failed`) and `photocraft_test_corpus`.

### 8. `crates/engine-paint/src/cmd/color_replacement_cmyk_tests.rs` (`cc326bd91`, lines 166–368)
1. **Role.** Pins CMYK Color Replacement ink-channel blend outputs to `0.5/255` (8-bit) and `1/65535` (16-bit) quantum precision and ensures tagged FOGRA39 separation differs from built-in CMYK (`apart > 0.05`).
2. **Hunk.** Updates the 11 measured golden ink arrays to the exact `ab87db1a15` outputs while keeping `assert_inks_pinned` at strict `0.5/255` / `1/65535` quantum tolerance.
3. **If reverted.** Fails 6 regression tests pinned against pre-`ab87db1a15` 33³ FOGRA39 outputs.
4. **How checked.** All 12 `color_replacement_cmyk_tests` passed cleanly and full `photocraft_workspace_tests` passed `17,631 / 17,631`.

## All 27 kept files differing from both parents

| file | delta vs `b000083fa^2` (`upstream/main`) |
|---|---|
| `ATTRIBUTION.md` | `3 +-` (fork `logo.png` attribution entry) |
| `Cargo.lock` | `237 +-` (`466d69537f` + `egui`/`winit` lock entries) |
| `Cargo.toml` | `114 +-` (42 `craft-libs` pins + `egui`/`winit` patches) |
| `apps/photocraft/src/single_instance.rs` | `15 +-` (stale lock cleanup) |
| `crates/engine-core/src/cmd.rs` | `2 +` (`pub mod sam3_select_cmds;`) |
| `crates/engine-core/src/cmd/edit_cmds.rs` | `5 +-` (`lift` visibility + paste adjustment helpers) |
| `crates/engine-core/src/lib.rs` | `1 +` (`pub use cmd::sam3_select_cmds;`) |
| `crates/engine-core/src/prefs.rs` | `4 +-` (`Sam3Select` / LaMa toolbar defaults) |
| `crates/engine-core/src/shell_commands.rs` | `2 +` (`LaMa Cleaner Tool` / SAM3 entries) |
| `crates/engine/tests/it/main.rs` | `1 -` (fork test module wiring) |
| `crates/ui-egui/src/app.rs` | `21 +` (`move_blocked*` state fields) |
| `crates/ui-egui/src/app/framework.rs` | `18 +-` (`i18n` tool states) |
| `crates/ui-egui/src/canvas/canvas_tool_menu.rs` | `3 +-` (`Tool::Sam3Select` support) |
| `crates/ui-egui/src/canvas/cursor_policy.rs` | `19 +-` (`click_tool_cursor` fork rules) |
| `crates/ui-egui/src/canvas/tools/mod.rs` | `2 +-` (`Tool::Sam3Select` family mapping) |
| `crates/ui-egui/src/dialogs/file_ui/print.rs` | `2 +` (remembered print panel settings comment) |
| `crates/ui-egui/src/dialogs/fill_script_ui_tests.rs` | `48 +++--` (`DialogId` pass helpers) |
| `crates/ui-egui/src/file_dialog/tests.rs` | `24 +--` (`.pcraft` native copy assertions) |
| `crates/ui-egui/src/lib.rs` | `16 +` (`move_blocked` fields on `PhotocraftApp`) |
| `crates/ui-egui/src/panels/tool_commands.rs` | `8 +` (`ToolCommand` fork commands) |
| `crates/ui-egui/src/panels/toolbar.rs` | `4 +-` (`Tool::Sam3Select` / LaMa toolbar layout) |
| `crates/ui-egui/src/prefs/prefs_ui/shortcut_capture_tests.rs` | `6 +-` (`edit.search` key conflict check) |
| `crates/ui-egui/src/state/tool_options.rs` | `38 +` (`quick_selection_mode` + SAM3 options) |
| `crates/ui-egui/src/tools/retouch_ui.rs` | `75 ++++++-` (`Tool::LamaCleaner` stroke dispatch) |
| `crates/ui-egui/src/tools/tool_reset.rs` | `4 +-` (`quick_selection_mode` option reset) |
| `crates/ui-egui/src/tools/type_tool/font_picker_tests.rs` | `8 +` (`a_japanese_interface_lists_japanese_font_names_whatever_the_preference`) |
| `crates/ui-egui/src/tools/type_tool/fonts.rs` | `9 +-` (`english_font_names` + `PICKER_SCRIPTS`) |

# PhotoCraft, the fork's code

Range merged: `006b03388..1553cd3c9` (315 commits, 160 of them non-merge) into the fork's `main` at
`da2bed0c6`. The merge is `9c4bb7238` and touches 237 files, +11,651 / -619 lines.

## The conflicts

Five files conflicted.

| file | the two sides | the answer |
|---|---|---|
| `Cargo.toml` | upstream's manifest; the fork's 42 pins | upstream's manifest, every pin moved to `f3f4b0039ce` |
| `Cargo.lock` | both regenerated | regenerated once, after the pins |
| `crates/ui-egui/src/canvas/tests.rs` | the fork's tile trial; upstream's Crop-frame trial | both trials, the closing brace repaired in `52b8efe05` |
| `crates/ui-egui/src/tools/brush_cursor.rs` | the fork's `badge`; upstream's `caps_lock_precise` | both |
| `crates/ui-egui/src/tools/tool_reset.rs` | upstream's `magic_wand_sample_size`; the fork's `quick_selection_mode` | both |

## The repairs

| commit | what it repaired | why |
|---|---|---|
| `90e06b1af` | the framework pin in `Cargo.toml` | the merge took upstream's revs; the fork's merge commit is `f3f4b0039ce` |
| `2e67ae4c1` | `Cargo.lock` | it named the pre-merge revs |
| `52b8efe05` | the closing brace of the tile trial | the conflict left it open |
| `3f3999dcc` | the legacy prefs import | upstream's `LegacyFile` takes `paths: Vec<PathBuf>` and `LegacyInput` rows; the fork passed one path |
| `66bcecde0` | the text editor host | upstream's trait carries `TextReplacement`, `CaretAffinity`, `line_step` and `line_edge`; the fork's host implemented the older four-argument shape |
| `24ad630be` | a doc comment | it named the old signature |
| `5beff9a5d` | the pin and the lock again | `f3f4b0039ce` after the craft-libs repairs |
| `6c094408c` | `with_rig`'s result | `ToolHostResponse` is `must_use`; the tool-change cancel now reads it |
| `fc9736112` | the script fill trial | it opened Fill and read the newest dialog; the release opens the script dialog from OK, so the trial now opens that dialog and reads the id its own call returned |

## The files that differ from both parents

Measured over the 237 files the merge touched: 21 differ from **both** parents.

| file | what makes it neither parent |
|---|---|
| `Cargo.toml` | upstream's manifest with the fork's 42 pins |
| `crates/automation/src/server.rs` | upstream's headless router filter, the fork's command list |
| `crates/engine-core/src/cmd.rs` | upstream's history-brush modules, the fork's adjustment module |
| `crates/engine-core/src/prefs.rs` | upstream's `raw_resolution`, the fork's tool prefs |
| `crates/engine/tests/it/main.rs` | the fork's two test modules beside upstream's |
| `crates/ui-egui/src/app/framework.rs` | upstream's tooltip gate; the fork's `show_tooltips` |
| `crates/ui-egui/src/canvas/canvas_tool_menu.rs` | upstream's document-scoped rows, the fork's serde default |
| `crates/ui-egui/src/canvas/paint_tool.rs` | the fork's Quick Selection inside-drag (`InsideSelectionDrag`, `drag_offset`) |
| `crates/ui-egui/src/canvas/tests.rs` | both trials |
| `crates/ui-egui/src/canvas/tools/mod.rs` | the fork's Crop tool state, upstream's scope comment |
| `crates/ui-egui/src/canvas/tools/move_tool.rs` | the fork's `locked_layer`, `locked_hit_at`, `may_transfer` (#11971) |
| `crates/ui-egui/src/canvas/tools/selection.rs` | upstream's wand parameters, the fork's `sampleSize` |
| `crates/ui-egui/src/lib.rs` | the fork's two test modules |
| `crates/ui-egui/src/panels/options_bar/selection.rs` | upstream's Sample Size row, the fork's Quick Selection mode |
| `crates/ui-egui/src/panels/toolbar.rs` | the fork's Quick Mask warning preference |
| `crates/ui-egui/src/prefs/prefs_ui/tests.rs` | upstream's `magic_wand_sample_size`, the fork's clamps |
| `crates/ui-egui/src/state/tool_options.rs` | upstream's `magic_wand_sample_size`, the fork's `quick_selection_mode` |
| `crates/ui-egui/src/tools.rs` | the fork's gradient preset module |
| `crates/ui-egui/src/tools/brush_cursor.rs` | both |
| `crates/ui-egui/src/tools/move_box.rs` | the fork's marquee size readout |
| `crates/ui-egui/src/tools/tool_reset.rs` | both |

## The two trials the merge rewrote

Both are named in `fc9736112` and `3f3999dcc`.

1. **The script fill trial.** It opens Fill, ticks Script, presses OK, and reads the *newest* dialog. Since
   the release opens the script dialog from OK, the newest dialog is that one, and its id is not the id the
   first open returned. The trial now opens the script dialog directly, passes the held document and layer,
   and reads the fields through the id that call returned. The spacing it writes is `2.5`, inside the range
   the dialog derives from the pattern's size; `6` is refused for a 1x1 pattern (`spacing` `can't take 6`).
2. **The dialog helper.** `set` in `smart_filter_dialog/tests.rs` now names the field and the refusal when a
   write is refused, instead of a bare unwrap: a refused value is what the trial above hit first.

## Measured

| gate | result |
|---|---|
| `cargo check -p photocraft-ui-egui --lib --tests` | exit 0 |
| `cargo xtask ci lint` | all 9 steps passed (fmt, egui-fork, clippy, layers, panel-commands, test-binaries, scorecard, wasm, i18n) |
| workspace suite | 17,025 passed / 1 failed / 96 skipped |
| release build (`photocraft`) | 32m58s, `photocraft.exe` 341,177,856 B |
| release build (`photocraft-cli`) | 8m45s, `photocraft-cli.exe` 137,383,936 B |
| start-up | window "PhotoCraft"; `photocraft-cli 0.23.1 (dev build, fc9736112)` |

The one failing trial is `lifecycle_tests::queued_input_is_withdrawn_only_when_the_active_document_changes`
at `crates/ui-egui/src/lifecycle_tests.rs:57`, `the waiting request is answered: Empty`. It is analysed in
document 03 under `The one failing trial`.

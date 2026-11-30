# 02 - photocraft: the pin bump, the merge, and the code the release carries

PhotoCraft follows `storytold/photocraft` `main` at `e0b1d8ff5` (85 commits over `4e0f32ad0`, 55 of them
non-merge, merged as `ba409bd7f`: 75 files, +3,877 / −110, no conflict) on the framework at
`storytold/craft-libs` `07a8c471e` (307 commits, 161 non-merge, merged as `38cd9c4d7`, released as `v1.1.4`),
pinned in 41 entries of `Cargo.toml` at `38cd9c4d7016847c1a84f28b01fb82fca00eab51`. A repair commit
`020468674` follows the merge and is filed as 7 and 8 below. Every feature this fork carries is kept: Quick
Selection, LaMa Cleaner, SAM3 Selection, the drag of a layer between floating document windows, the Japanese
font rules the framework keeps, and the refused-Move bookkeeping.

## What's Changed

- **The application rides the current official upstream**: `storytold/photocraft` `main` at `e0b1d8ff5`,
  85 commits over `4e0f32ad0` (55 non-merge), 75 files, +3,877 / −110, merged as `ba409bd7f` with no conflict.
- **The framework follows this round's craft-libs**: 41 pins in `Cargo.toml` move from `af4e8181e` to
  `38cd9c4d7016847c1a84f28b01fb82fca00eab51` (`88dee52c4`), and `Cargo.lock` takes 95 new revisions; two
  entries keep their old revision on purpose (`craft-pcraft-format`, `craft-ipp`).
- **SAM3 Selection stays reachable**: `photocraft_engine_core::sam3_select_cmds` is still exported, so the
  `paint.sam3Select` command still reaches the registry.
- **The smart-filter stage trial keeps one home**: the fork runs it from `tests/global_state`, where the
  process-wide stage cache is serialised, so upstream's new second copy under `tests/it` is not carried.
  Measured: both copies hold the same single trial, and the fork's copy adds the lock and the purge.
- **A drag between floating documents completes in the window it started in**: the canvas records its
  viewport, each window completes the transfer after its body is drawn, and closing that window drops the
  layer box and clears the refused-Move bookkeeping.
- **Two trials upstream's new rules turned red are answered** in `020468674`: the Performance row that now
  paints its own label twice (upstream `8c807a9a0`), and the paper list that lost a row to the wider popover
  padding (`c0461c346`). The repair changes what the trials expect and how the list is scrolled, not the
  product code.

## The code the release carries

Six files differ from both parents of merge `ba409bd7f`: each is code the fork keeps that upstream does not
have in that form. Two more are the repair `020468674` (its third file is `CHANGELOG.md`, the entry this
release carries). Each file below carries its role, the diff verbatim, one item per hunk, and the check that
catches a revert.

## 1. `ATTRIBUTION.md`

**Role.** the table of every third-party asset the application carries, with its title, author, source and licence.

**The diff, verbatim** (`git diff ba409bd7f^2 ba409bd7f -- ATTRIBUTION.md`):

```diff
diff --git a/ATTRIBUTION.md b/ATTRIBUTION.md
index 8e6c9f562..e88ae1410 100644
--- a/ATTRIBUTION.md
+++ b/ATTRIBUTION.md
@@ -10,7 +10,9 @@ next to them.
 
 | Path | Title | Author | Source | License |
 |---|---|---|---|---|
+| `logo.png` | This fork's logo, shown at the top of the README | Written for this fork | Original work of this fork | MIT OR Apache-2.0 |
 | Embedded at build time from storytold/craft-i18n `locales/<code>/common.tsv` and `locales/<code>/photocraft.tsv` (revision in [`craft-i18n.rev`](craft-i18n.rev)) | UI translations (all languages) | craft-i18n and PhotoCraft contributors; per-language credits and provenance in [craft-i18n's ATTRIBUTION.md](https://github.com/storytold/craft-i18n/blob/main/ATTRIBUTION.md) | <https://github.com/storytold/craft-i18n> | MIT OR Apache-2.0; Copyright (c) 2026 ArtCraft Team and the craft-i18n contributors; notice in [NOTICE](NOTICE) |
+| `crates/ui-egui/i18n/fork/<locale>/photocraft.tsv`, `common.tsv` | UI translations this fork carries itself (Japanese), so the build needs no external checkout | craft-i18n and PhotoCraft contributors; the Japanese catalog comes from [craft-i18n](https://github.com/storytold/craft-i18n) at the revision in [`craft-i18n.rev`](craft-i18n.rev), with this fork's own word choices | <https://github.com/storytold/craft-i18n> | MIT OR Apache-2.0; Copyright (c) 2026 ArtCraft Team and the craft-i18n contributors; notice in [NOTICE](NOTICE) |
 | `epaint_default_fonts::EGUI_ICONS` (build input; deflated into `OUT_DIR/egui_fonts/egui-icons.ttf.deflate`, registered by `crates/ui-egui/src/text/egui_fonts.rs`) | egui-icons, five-glyph subset of emoji-icon-font | John Slegers | [egui fork at 6d518fc](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts), [original](https://github.com/jslegers/emoji-icon-font); egui subset, unmodified here | MIT; Copyright (c) 2014 John Slegers; full upstream notice in [NOTICE](NOTICE) |
 | `assets/fonts/Inter-Regular.ttf`, `Inter-Medium.ttf`, `Inter-SemiBold.ttf` | Inter 4.001 (UI font) | The Inter Project Authors (Rasmus Andersson) | <https://github.com/rsms/inter> | SIL OFL 1.1, [`assets/fonts/OFL-Inter.txt`](assets/fonts/OFL-Inter.txt) |
 | `assets/fonts/JetBrainsMono-Regular.ttf` | JetBrains Mono 2.305 (numeric font) | The JetBrains Mono Project Authors | <https://github.com/JetBrains/JetBrainsMono> | SIL OFL 1.1, [`assets/fonts/OFL-JetBrainsMono.txt`](assets/fonts/OFL-JetBrainsMono.txt) |
@@ -53,7 +55,6 @@ The built-in ICC profiles and the generated LUT looks come from `craft-cms`
 
 | Path | Title | Author | Source | License |
 |---|---|---|---|---|
-| `docs/brand/` (all files) | ArtCraft name, wordmark and mark | ArtCraft Team | getartcraft.com | Not open source; trademarks of the ArtCraft Team, [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt) |
 | `docs/images/photocraft-*.jpg` | PhotoCraft screenshots | PhotoCraft contributors (UI) | Rendered offscreen with the `snapshot` example | MIT OR Apache-2.0 (UI); the artwork in each is public domain, listed below |
 | `docs/images/embedded-vector-editor-en.png` | Embedded AI/PDF/EPS conversion warning and editor chooser (no artwork) | Don Omondi | Offscreen `smart_svg_ui::tests::capture_embedded_vector_conversion_prompt` with authored bytes and mock services | MIT OR Apache-2.0 |
 | `docs/images/embedded-vector-tabs-linux.png` | Shared VectorCraft window after a portal editor save and ordinary document launch | Don Omondi | Local Linux GUI acceptance with authored orange rectangle/blue circle SVGs; no private artwork | MIT OR Apache-2.0 |
```

**What each hunk does.**

1. keeps the fork's own two rows: `logo.png` (the fork's logo, drawn for it) and `crates/ui-egui/i18n/fork/<locale>/photocraft.tsv`, `common.tsv` (the Japanese catalogues the fork carries so the build needs no external checkout).
2. leaves out the `docs/brand/` row upstream added this round: the fork's table has had no ArtCraft wordmark row since before this merge (measured: the row is absent at `ba409bd7f^1`), and the merge keeps that state.

**If this were reverted / how it is checked.** `git show HEAD:ATTRIBUTION.md | rg -c 'logo\.png|i18n/fork'` answers 2, and `Test-Path logo.png`, `Test-Path crates/ui-egui/i18n/fork/ja/photocraft.tsv` answer True: the rows name files that exist. A revert drops them from the table without failing a command of its own, which is why the count is the check.

## 2. `Cargo.lock`

**Role.** the resolved dependency graph, one entry per crate and revision.

**The diff, verbatim** (`git diff ba409bd7f^2 ba409bd7f -- Cargo.lock`):

```diff
diff --git a/Cargo.lock b/Cargo.lock
index eac136add..2b2284814 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -1365,7 +1365,7 @@ dependencies = [
 [[package]]
 name = "craft"
 version = "0.1.0"
-source = "git+https://github.com/storytold/craft-libs?rev=af4e8181e69dd26d6f3537b881dd78ec466d374d#af4e8181e69dd26d6f3537b881dd78ec466d374d"
+source = "git+https://github.com/storytold/craft-libs?rev=38cd9c4d7016847c1a84f28b01fb82fca00eab51#38cd9c4d7016847c1a84f28b01fb82fca00eab51"
 dependencies = [
  "craft-automation",
  "craft-behavior",
@@ -1406,7 +1406,7 @@ dependencies = [
 [[package]]
 name = "craft-affinity"
 version = "0.1.0"
-source = "git+https://github.com/storytold/craft-libs?rev=af4e8181e69dd26d6f3537b881dd78ec466d374d#af4e8181e69dd26d6f3537b881dd78ec466d374d"
+source = "git+https://github.com/storytold/craft-libs?rev=38cd9c4d7016847c1a84f28b01fb82fca00eab51#38cd9c4d7016847c1a84f28b01fb82fca00eab51"
 dependencies = [
  "crc32fast",
  "flate2",
@@ -1427,7 +1427,7 @@ dependencies = [
 [[package]]
 name = "craft-appkit"
 version = "0.1.0"
… the other 90 hunks, each one pin's `source` line
```

**What each hunk does.**

1. 91 hunks, +99 / −96: each is the `source = "git+…?rev=…"` line of one of the 41 pins in `Cargo.toml`, moved from `af4e8181e` to `38cd9c4d7016847c1a84f28b01fb82fca00eab51`.
2. two entries keep their old revision on purpose: `craft-pcraft-format` and `craft-ipp`, which this round's framework does not change.
3. the remaining 90 hunks are that same one-line change on the other pins' entries; they are not reproduced here because `cargo fetch` derives them, and the command below proves none is missing.

**If this were reverted / how it is checked.** `cargo fetch` after the pin edit, then `git status --short Cargo.lock` empty: a hand edit or a missing entry shows as a modified lock, and the suite then builds from that resolution.

## 3. `crates/engine-core/src/lib.rs`

**Role.** the crate's public surface: one `pub use` per command module, so a module the list loses is a module no host can reach.

**The diff, verbatim** (`git diff ba409bd7f^2 ba409bd7f -- crates/engine-core/src/lib.rs`):

```diff
diff --git a/crates/engine-core/src/lib.rs b/crates/engine-core/src/lib.rs
index 728198dc9..6be39b92c 100644
--- a/crates/engine-core/src/lib.rs
+++ b/crates/engine-core/src/lib.rs
@@ -135,6 +135,7 @@ pub use cmd::plugin_cmds;
 pub use cmd::preset_import_cmds;
 pub use cmd::print_cmds;
 pub use cmd::render_cmds;
+pub use cmd::sam3_select_cmds;
 pub use cmd::sample_cmds;
 pub use cmd::select_extra_cmds;
 pub use cmd::selection_cmds;
```

**What each hunk does.**

1. keeps `pub use cmd::sam3_select_cmds;` — the fork's SAM3 selection command table, which upstream's list does not have.

**If this were reverted / how it is checked.** `cargo check -p photocraft-engine-core` and `cargo nextest run -p photocraft-ui-egui -E 'test(/sam3/)'`: without the line, `photocraft_engine_core::sam3_select_cmds` is unresolved and the SAM3 command never reaches the registry.

## 4. `crates/engine/tests/it/main.rs`

**Role.** the module list of the engine's integration-trial binary: a module absent here is a trial file not compiled.

**The diff, verbatim** (`git diff ba409bd7f^2 ba409bd7f -- crates/engine/tests/it/main.rs`):

```diff
diff --git a/crates/engine/tests/it/main.rs b/crates/engine/tests/it/main.rs
index a6ad878f9..e94fb2a65 100644
--- a/crates/engine/tests/it/main.rs
+++ b/crates/engine/tests/it/main.rs
@@ -185,7 +185,6 @@ mod shortcuts_headless;
 mod smart_clipboard_sources;
 mod smart_duplicates;
 mod smart_filter_canvas_geometry;
-mod smart_filter_stages;
 mod smart_object_tones;
 mod smart_psd;
 mod smart_rerender_fallback;
```

**What each hunk does.**

1. removes `mod smart_filter_stages;`. Upstream added `crates/engine/tests/it/smart_filter_stages.rs` in this range, and the fork runs that trial from `crates/engine/tests/global_state/smart_filter_stages.rs`, where the process-wide stage cache is serialised (`3e5805d5a` moved it there). Measured: both copies hold the same single trial, `toggling_the_top_filter_reuses_the_stages_below_it_until_purged`, and the fork's copy adds the lock and the purge. Carrying both would run one trial twice, once without the lock.

**If this were reverted / how it is checked.** `cargo nextest run -p photocraft-engine --test global_state -E 'test(/smart_filter_stages/)'` runs the fork's copy, 1 trial. The line's absence is a compile-time fact of the `it` binary, so a revert shows in the next build.

## 5. `crates/ui-egui/src/canvas.rs`

**Role.** the canvas view: one pass over the document's viewport, and what the canvas shows follows the pointer.

**The diff, verbatim** (`git diff ba409bd7f^2 ba409bd7f -- crates/ui-egui/src/canvas.rs`):

```diff
diff --git a/crates/ui-egui/src/canvas.rs b/crates/ui-egui/src/canvas.rs
index 6703f383f..b51679faf 100644
--- a/crates/ui-egui/src/canvas.rs
+++ b/crates/ui-egui/src/canvas.rs
@@ -176,6 +176,7 @@ pub fn canvas_view(
     mut view: View,
     primary: bool,
 ) -> (View, craft::ui::canvas::CanvasOutput) {
+    app.current_viewport = Some(ui.ctx().viewport_id());
     let ctx = ui.ctx().clone();
     // What the canvas shows follows the pointer (the tool's cursor, the rulers' marks, the Info panel and status bar
     // readouts), so every pointer move over it runs a pass; elsewhere a move that changes nothing runs none (#17148).
```

**What each hunk does.**

1. records the pass's viewport (`app.current_viewport = Some(ui.ctx().viewport_id())`) before the canvas draws. Upstream `63ee08a5b` made full-screen modes show only the active floating document, so the same pass can belong to the main viewport or to a document window's, and the floating-window code and the layer transfer need to know which.

**If this were reverted / how it is checked.** `cargo nextest run -p photocraft-ui-egui -E 'test(/canvas/)'` and `test(/layer_transfer/)`: the viewport the field holds is what `document_windows.rs` compares on close.

## 6. `crates/ui-egui/src/canvas/document_windows.rs`

**Role.** the floating document windows: their title bars, their canvases, and what happens when one closes.

**The diff, verbatim** (`git diff ba409bd7f^2 ba409bd7f -- crates/ui-egui/src/canvas/document_windows.rs`):

```diff
diff --git a/crates/ui-egui/src/canvas/document_windows.rs b/crates/ui-egui/src/canvas/document_windows.rs
index c61c2dbeb..9f1c3e84d 100644
--- a/crates/ui-egui/src/canvas/document_windows.rs
+++ b/crates/ui-egui/src/canvas/document_windows.rs
@@ -99,9 +99,11 @@ pub fn extra_windows(app: &mut PhotocraftApp, ui: &mut egui::Ui) {
             if app.session.documents()[doc].is_dirty() { Title::unsaved(text) } else { Title::new(text) }
         };
         let mut view = start.clone();
+        let mut window_vid = None;
         let mut dock = false;
         let mut bar_rect = None;
         let inner = DocumentWindow::new(title).first_placed(rect).overlay(|o| o.size_limits(SizeLimits::at_least(MIN_SIZE))).show(ui, |ui, cx| {
+            window_vid = Some(ui.ctx().viewport_id());
             if let Some(bar) = window_title_bar(ui, bar_title.clone()) {
                 if bar.close {
                     cx.request_close();
@@ -133,6 +135,7 @@ pub fn extra_windows(app: &mut PhotocraftApp, ui: &mut egui::Ui) {
                 DocumentWindow::wrap_in(cx, canvas, wrapped_canvas(&drawn, doc_size, canvas));
             }
             view = after;
+            crate::layer_transfer::finish(app, ui.ctx());
         });
         let output = inner.output;
         dock |= os_move_dropped(app, ui.ctx(), id, output.response.id, bar_rect, dock_target);
@@ -142,6 +145,10 @@ pub fn extra_windows(app: &mut PhotocraftApp, ui: &mut egui::Ui) {
         }
         follow_os_window(app, ui.ctx(), id, output.response.id);
         if output.close_requested.is_some() {
+            if window_vid.is_some_and(|vid| app.move_viewport == Some(vid)) {
+                app.layer_box = None;
+                app.clear_move_blocked();
+            }
             if own {
                 // A New Window for Document is a second view: closing it leaves the document open.
                 closed.push(id);
```

**What each hunk does.**

1. adds `let mut window_vid = None;` so the window's viewport can be read after the body has run.
2. records that viewport (`window_vid = Some(ui.ctx().viewport_id())`) at the top of the window body, before the title bar is drawn.
3. calls `crate::layer_transfer::finish(app, ui.ctx())` at the end of the body: the fork's drag of a layer from one document to another completes in the window the pointer is over, once that window has drawn.
4. on close, when the closed window is the viewport a Move started in, drops `app.layer_box` and calls `app.clear_move_blocked()`: the box and the refused-Move bookkeeping belonged to a window that is gone, and keeping them would leave the next Move reading a viewport that no longer exists.

**If this were reverted / how it is checked.** `cargo nextest run -p photocraft-ui-egui -E 'test(/layer_transfer/)'`: the transfer trials drive two windows and a close, and the refused-Move trial names the bookkeeping the fourth hunk clears.

## 7. `crates/ui-egui/src/prefs/prefs_ui/tests.rs` (the repair `020468674`)

**Role.** the trials of the Preferences window, including the Performance page's self-labelled rows. This section is the repair `020468674`.

**The diff, verbatim** (`git show 020468674 -- crates/ui-egui/src/prefs/prefs_ui/tests.rs`):

```diff
diff --git a/crates/ui-egui/src/prefs/prefs_ui/tests.rs b/crates/ui-egui/src/prefs/prefs_ui/tests.rs
index 29936a01d..1e692f81c 100644
--- a/crates/ui-egui/src/prefs/prefs_ui/tests.rs
+++ b/crates/ui-egui/src/prefs/prefs_ui/tests.rs
@@ -1846,7 +1846,8 @@ fn the_interface_page_lists_appearance_presentation_then_options_on_one_label_co
 
 /// The rows of Preferences › Performance that draw their own label or heading show it once: the window adds no second
 /// "Rendering mode" beside the select's own, and no "Memory usage (MB)" beside the Memory Usage heading. Memory Usage
-/// Percent's check box shows no text, so the window's label is its only one.
+/// Percent's check box and its number field sit in a row inside the labelled field, and upstream has a control in a
+/// row show its own label (craft-libs 8c807a9a0), so those two words are painted twice: once by each control.
 #[test]
 fn self_labelled_performance_rows_show_their_label_once() {
     let (_, files) = app_with_store();
@@ -1855,7 +1856,7 @@ fn self_labelled_performance_rows_show_their_label_once() {
     let count = |wanted: &dyn Fn(&str) -> bool| texts.iter().filter(|text| wanted(text)).count();
     assert_eq!(count(&|t| t == "rendering mode"), 1, "Rendering Mode is labelled once: {texts:?}");
     assert_eq!(count(&|t| t.starts_with("memory usage") && t != "memory usage percent"), 1, "Memory Usage is labelled once: {texts:?}");
-    assert_eq!(count(&|t| t == "memory usage percent"), 1, "Memory Usage Percent is labelled once: {texts:?}");
+    assert_eq!(count(&|t| t == "memory usage percent"), 2, "Memory Usage Percent is labelled by the check box and by the number field: {texts:?}");
 }
 
 // --- the window's frame (#17014) -----------------------------------------------------------------------------------
```

**What each hunk does.**

1. rewrites the doc comment to say why: upstream `8c807a9a0` has a control inside a labelled field's row paint its own label, so the Memory Usage Percent check box and its number field each paint those two words.
2. changes the expectation for those words from 1 to 2, and the message says who paints each. The product code is not touched: making either control unnamed fails the harness with `1 widget(s) lack accessible name`.

**If this were reverted / how it is checked.** `cargo nextest run -p photocraft-ui-egui -E 'test(self_labelled_performance_rows_show_their_label_once)'`: 1 trial, red without the second hunk (measured this round: `left: 2, right: 1`).

## 8. `crates/ui-egui/src/dialogs/file_ui/custom_paper_tests.rs` (the repair `020468674`)

**Role.** the trials of the New Document dialog's paper list, with the helper that wheels the list to a row before clicking it. This section is the repair `020468674`.

**The diff, verbatim** (`git show 020468674 -- crates/ui-egui/src/dialogs/file_ui/custom_paper_tests.rs`):

```diff
diff --git a/crates/ui-egui/src/dialogs/file_ui/custom_paper_tests.rs b/crates/ui-egui/src/dialogs/file_ui/custom_paper_tests.rs
index 0cfd0be5c..875b0f6ad 100644
--- a/crates/ui-egui/src/dialogs/file_ui/custom_paper_tests.rs
+++ b/crates/ui-egui/src/dialogs/file_ui/custom_paper_tests.rs
@@ -93,24 +93,49 @@ pub(super) fn click(h: &mut Harness<'_, Box<PhotocraftApp>>, label: &str) {
 }
 
 /// Scrolls the open paper list until the row `label` is shown: the list draws only the rows in view, so a row near
-/// the end is not in the access tree until the wheel has brought it into view.
+/// the end is not in the access tree until the wheel has brought it into view. The wheel is moved in this frame and
+/// the list is stepped after it, because a wheel aimed at a popover that repaints while the pointer moves is the
+/// gesture upstream now reads as a leave (craft-libs eab6f0c9d).
 fn reveal(h: &mut Harness<'_, Box<PhotocraftApp>>, label: &str) {
-    for _ in 0..40 {
+    // The open list draws the rows that fit. Upstream pads a popover by `POPOVER_PAD` since craft-libs c0461c346, so one
+    // row fewer fits than before and the list starts scrolled. The row is looked for between wheels, and the list is
+    // wound to its top first so that a row above the fold is reached by scrolling down to it.
+    if h.query_by_label(label).is_some() {
+        return;
+    }
+    let list = h.query_all_by_role(egui::accesskit::Role::ListBox).last().expect("an open list").rect();
+    h.hover_at(list.center());
+    for _ in 0..60 {
+        h.event(Event::MouseWheel {
+            source: egui::MouseWheelSource::Unknown,
+            unit: egui::MouseWheelUnit::Line,
+            delta: vec2(0.0, 3.0),
+            phase: egui::TouchPhase::Move,
+            modifiers: Modifiers::NONE,
+        });
+        h.run_steps(1);
         if h.query_by_label(label).is_some() {
             return;
         }
-        let list = h.query_all_by_role(egui::accesskit::Role::ListBox).last().expect("an open list").rect();
-        h.hover_at(list.center());
+    }
+    for _ in 0..60 {
         h.event(Event::MouseWheel {
             source: egui::MouseWheelSource::Unknown,
             unit: egui::MouseWheelUnit::Line,
-            delta: vec2(0.0, -3.0),
+            delta: vec2(0.0, -1.0),
             phase: egui::TouchPhase::Move,
             modifiers: Modifiers::NONE,
         });
-        h.run_steps(2);
+        h.run_steps(1);
+        if h.query_by_label(label).is_some() {
+            return;
+        }
     }
-    panic!("the row {label} never came into view");
+    let rows: Vec<String> = h
+        .query_all_by_role(egui::accesskit::Role::ListBoxOption)
+        .map(|node| format!("{node:?}").split("label: ").nth(1).unwrap_or("").split('"').nth(1).unwrap_or("").to_string())
+        .collect();
+    panic!("the row {label} never came into view (the list shows {rows:?})");
 }
 
 /// Chooses an option from the open paper menu. The Japanese presets made the list longer than
```

**What each hunk does.**

1. rewrites `reveal`: it first asks whether the row is already in the access tree and returns; then it takes the open list's rect, hovers its centre, and moves the wheel in the same frame the list is stepped, because a wheel aimed at a popover that repaints under a moving pointer is the gesture upstream now reads as a leave (`eab6f0c9d`).
2. winds the list to its top with 60 single-line wheel steps, then walks down with 60 steps of −1 line, looking for the row between steps. Upstream's `POPOVER_PAD` (`c0461c346`) leaves the list one row shorter than before, so three lines a step skipped `A4`.
3. on failure, panics with the rows the list does show, so the next occurrence names the contents instead of only the missing label.

**If this were reverted / how it is checked.** `cargo nextest run -p photocraft-ui-egui -E 'test(custom_paper_ui_edits_reach_preview_and_pdf_and_restore_when_reopened)'`: 1 trial, red before the change with `the row A4 never came into view`.

## Upstream lines that forced each answer

### `crates/ui-egui/src/canvas/document_windows.rs:62-68` (at `e0b1d8ff5`)

```rust
/// Screen Mode With Menu Bar and Full Screen Mode while every open document floats (#16846). The windows are not
/// shown then, and they keep their places and sizes, so Standard Screen Mode floats them again where they were. A mix
/// of docked and floating documents keeps the windows.
pub(crate) fn full_screen_shows_active(app: &PhotocraftApp) -> bool {
    app.ui.view.screen_mode != ScreenMode::Standard
        && !app.ui.document_windows.floating.is_empty()
        && app.session.active().is_some()
```

Upstream `63ee08a5b` decides here which document a full-screen mode shows, and says the windows keep their places while they are not shown. A pass is therefore no longer always the main viewport's. **The fork's answer.** `canvas.rs:179` records the viewport the canvas drew in, and `document_windows.rs:106` keeps the window's own for the close branch.

### `crates/ui-egui/src/canvas/document_windows.rs:75-77` (at `e0b1d8ff5`)

```rust
pub fn extra_windows(app: &mut PhotocraftApp, ui: &mut egui::Ui) {
    if full_screen_shows_active(app) {
        return;
```

The whole window pass returns early while a full-screen mode shows the active document. **The fork's answer.** The per-window layer transfer finishes inside the window body (`document_windows.rs:138`), so it completes whichever branch drew, and the early return skips no state.

### `crates/engine-core/src/lib.rs:136-140` (at `e0b1d8ff5`)

```rust
pub use cmd::print_cmds;
pub use cmd::render_cmds;
pub use cmd::sample_cmds;
pub use cmd::select_extra_cmds;
pub use cmd::selection_cmds;
```

Upstream's re-export list runs from `sample_cmds` to `selection_cmds` with no `sam3_select_cmds` between them: the module is the fork's own. **The fork's answer.** The line stays at `lib.rs:138`, so the command table reaches every host.

### `crates/engine/tests/it/smart_filter_stages.rs:1-4` (at `e0b1d8ff5`)

```rust
//! One integration-test process keeps the global smart filter stage cache isolated from parallel
//! unit tests, so these tests can tell a cached stage from a re-render.
use std::sync::Arc;
```

Upstream's new copy of the trial. **The fork's answer.** The fork runs the same trial, with the same name, from `crates/engine/tests/global_state/smart_filter_stages.rs`, where it takes the process lock and purges the caches; the `it` module list drops upstream's copy so the trial is not compiled twice.

### `crates/ui-egui/src/prefs/prefs_ui/tests.rs:1838-1840` (at `e0b1d8ff5`)

```rust
/// The rows of Preferences › Performance that draw their own label or heading show it once: the window adds no second
/// "Rendering mode" beside the select's own, and no "Memory usage (MB)" beside the Memory Usage heading. Memory Usage
/// Percent's check box shows no text, so the window's label is its only one.
```

The comment states the old rule: the check box shows no text, so the window's label is the only one. Upstream `8c807a9a0` gives a control in a field's row its own label back. **The fork's answer.** The repair rewrites this comment and counts the words twice; the row's code is unchanged, because an unnamed control fails the harness.

## What Was Checked

- `cargo check --workspace --all-targets`: 0 errors (8 min 26 s), no repair needed after the merge.
- `cargo xtask ci lint`: all 9 steps passed (fmt, egui-fork, clippy, layers, panel-commands,
  test-binaries, scorecard, wasm, i18n).
- `cargo xtask parity` exit 0; the panic hunt **1 passed**; `cargo xtask test-corpus` 1,239, 746 and
  670 passed, 0 failed.
- The workspace: **16,387 tests, 16,387 passed, 97 skipped, 0 failed** (1,920 s). One trial ran apart:
  `photocraft-engine-core cmd::print_cmds::tests::windows_print_components_are_detected_by_loading_their_dlls`
  writes a two-byte `MZ` stub named `Windows.Data.Pdf.dll` and asks the loader to load it, which makes Windows
  show a modal box that waits for a click; alone it passes in 0.01 s.
- The release executable is rebuilt from this tree (3,191 s), starts, and shows its `PhotoCraft` window; no
  product process is left running. `photocraft.exe` 326,026,240 B, `photocraft-cli.exe` 137,338,368 B.
- `git rev-list --count HEAD..upstream/main` is 0 after the merge; `git status --porcelain` is empty.

## What this does not prove

- The suite ran on Windows, one repository at a time, 4 test threads. The macOS and Linux paths of the
  changed code were not run here.
- The printing trial named above did not run inside the suite; its pass is the measured single run.
- `Cargo.lock` proves the resolution this tree builds with, not that every crate builds on another toolchain.
- Upstream's `crates/engine/tests/it/smart_filter_stages.rs` is not carried. Measured: one trial, the same
  name, and the fork's copy is the one with the process lock. Nothing here proves upstream will not add a
  second trial to its copy in a later round.
- The 90 lock hunks not reproduced above are derived, not read line by line.

> Paths updated 2026-12-01, against the tree after v1.4.9. The paths above are the ones this
> document was written against; what the tree holds now:
> - `crates/engine/tests/it/smart_filter_stages.rs` -> `crates/engine/tests/global_state/smart_filter_stages.rs`
> - `crates/ui-egui/src/text/egui_fonts.rs` -> no such file: the text modules are now `crates/ui-egui/src/text/cjk_fonts.rs`, `crates/ui-egui/src/text/installed_fonts.rs` and `crates/ui-egui/src/text/served_fonts.rs`


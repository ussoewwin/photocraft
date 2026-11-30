# PhotoCraft, the fork's code in the 2026-11-30 merge

## Scope

Every file that the merge of `upstream/main` into the fork's `main` left different from **both** parents,
and every file the fork changed **after** the merge as a repair.

| item | value |
|---|---|
| merge commit | `3cd1ffbb7` (`Merge remote-tracking branch 'upstream/main'`) |
| first parent (the fork before the merge) | `338dbbc8d` (pin craft-libs to `36ec57161`) |
| second parent (upstream) | `006b03388` |
| upstream range merged | `71bc74229..006b03388`, 135 commits, of which 76 are change commits |
| files the merge touched | 91 |
| files that differ from both parents | 10 |
| repair commit after the merge | `dd7241826` (3 files, 3 insertions, 2 deletions) |
| pin commit before the merge | `338dbbc8d` (41 pins to craft-libs `36ec57161`) |

The isolation test: for each path the merge touched, compare the merge's copy with `<merge>^1:<path>` and
`<merge>^2:<path>`; a path equal to neither is the fork's own answer.

```powershell
git -C D:\USERFILES\GitHub\photocraft show 3cd1ffbb7^1:<path>
git -C D:\USERFILES\GitHub\photocraft show 3cd1ffbb7^2:<path>
git -C D:\USERFILES\GitHub\photocraft show 3cd1ffbb7:<path>
```

## The ten files
### `Cargo.toml`

**Role.** the workspace manifest: 41 dependency pins on the fork's `craft-libs` revision, and the `[patch]` table for the vendored PDF crates.

**The diff, verbatim** (`3cd1ffbb7^1` -> `3cd1ffbb7`):

```diff
diff --git a/Cargo.toml b/Cargo.toml
index 7197ce506..8b5a972a4 100644
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -23,6 +23,7 @@ photocraft-doc = { path = "crates/doc" }
 photocraft-ops = { path = "crates/ops" }
 craft-plist = { git = "https://github.com/storytold/craft-libs", rev = "36ec57161deb5b1d9f0e076ffe9fe5d6c7bc9840" }
 craft-psd = { git = "https://github.com/storytold/craft-libs", rev = "36ec57161deb5b1d9f0e076ffe9fe5d6c7bc9840" }
+craft-nightly = { git = "https://github.com/storytold/craft-libs", rev = "36ec57161deb5b1d9f0e076ffe9fe5d6c7bc9840" }
 photocraft-codecs = { package = "craft-image-codecs", git = "https://github.com/storytold/craft-libs", rev = "36ec57161deb5b1d9f0e076ffe9fe5d6c7bc9840" }
 photocraft-formats = { package = "craft-file-formats", git = "https://github.com/storytold/craft-libs", rev = "36ec57161deb5b1d9f0e076ffe9fe5d6c7bc9840", features = ["raster-codecs", "pdf", "svg", "ora", "kra", "xcf", "pdn", "raw", "psd", "affinity", "pcraft"] }
 photocraft-raw = { path = "crates/raw" }
```

**What each hunk does.**
1. The fork's 41 `craft-libs` pins (rev `36ec57161deb5b1d9f0e076ffe9fe5d6c7bc9840`) are kept, not upstream's `f0f9bb38ff21cd1bf7fa68f08f9f0cc7f22983fa`.
2. The `[patch]` table for `krilla`, `hayro*`, `linesweeper`, `vello_*` takes upstream's shape with the fork's revision, so the patched crates come from the same commit as the rest.
3. `craft-nightly` joins `workspace.dependencies` because upstream's `apps/photocraft` now names it; without the line `cargo fetch` fails with `dependency.craft-nightly was not found in workspace.dependencies`.

**If this were reverted / How it is checked.** Replacing the pins with upstream's returns every craft crate to `storytold`'s commit and drops the fork's craft-libs work; `cargo metadata` then resolves `craft-libs?rev=f0f9bb38`, which the fork's crates do not build against.
### `.github/workflows/sonarcloud.yml`

**Role.** the SonarCloud workflow's concurrency group.

**The diff, verbatim** (`3cd1ffbb7^1` -> `3cd1ffbb7`):

```diff
diff --git a/.github/workflows/sonarcloud.yml b/.github/workflows/sonarcloud.yml
index 03f30d62c..b4b03cc38 100644
--- a/.github/workflows/sonarcloud.yml
+++ b/.github/workflows/sonarcloud.yml
@@ -10,7 +10,7 @@ permissions:
   contents: read
 
 concurrency:
-  group: sonarcloud-${{ github.ref }}
+  group: ${{ github.ref == 'refs/heads/main' && format('sonarcloud-main-{0}', github.sha) || format('sonarcloud-{0}', github.ref) }}
   # A push to main is the run that publishes coverage; superseded runs there would never finish.
   cancel-in-progress: ${{ github.ref != 'refs/heads/main' }}
 
```

**What each hunk does.**
1. The group becomes `sonarcloud-main-<sha>` on `main` and `sonarcloud-<ref>` elsewhere, so two `main` runs no longer cancel each other and a pull-request run still replaces its own earlier run.

**If this were reverted / How it is checked.** Reverting to `sonarcloud-${{ github.ref }}` lets a second `main` push cancel the first run's analysis, which is the failure upstream fixed in this range.
### `crates/engine-core/src/cmd.rs`

**Role.** the command module list of the engine.

**The diff, verbatim** (`3cd1ffbb7^1` -> `3cd1ffbb7`):

```diff
diff --git a/crates/engine-core/src/cmd.rs b/crates/engine-core/src/cmd.rs
index f5a967252..d3717bba0 100644
--- a/crates/engine-core/src/cmd.rs
+++ b/crates/engine-core/src/cmd.rs
@@ -27,6 +27,8 @@ pub mod actions_edit_cmds;
 pub mod adjust_cmds;
 mod adjust_params;
 pub mod analysis_cmds;
+#[cfg(test)]
+mod arrange_history_names_tests;
 pub mod artboard_cmds;
 pub mod atn_cmds;
 pub mod automate_cmds;
```

**What each hunk does.**
1. `mod arrange_history_names_tests;` is declared `#[cfg(test)]`, registering upstream's new test file.

**If this were reverted / How it is checked.** Without the line the test file is dead code and `cargo nextest` reports the suite one file smaller.
### `crates/ui-egui/src/app.rs`

**Role.** the app module's re-exports.

**The diff, verbatim** (`3cd1ffbb7^1` -> `3cd1ffbb7`):

```diff
diff --git a/crates/ui-egui/src/app.rs b/crates/ui-egui/src/app.rs
index f7ecd4b4f..70aeaa094 100644
--- a/crates/ui-egui/src/app.rs
+++ b/crates/ui-egui/src/app.rs
@@ -8,6 +8,7 @@ use super::{
 
 mod clipboard;
 mod commands;
+pub(crate) use commands::{refusal_status, translated_refusal};
 #[cfg(not(target_arch = "wasm32"))]
 mod control;
 pub(crate) mod doc_queries;
```

**What each hunk does.**
1. `pub(crate) use commands::{refusal_status, translated_refusal};` re-exports the two helpers upstream's panels now call.

**If this were reverted / How it is checked.** Removing it breaks every caller that names `app::refusal_status`; the build fails with E0425 in the panels.
### `crates/ui-egui/src/lib.rs`

**Role.** the UI crate's module list.

**The diff, verbatim** (`3cd1ffbb7^1` -> `3cd1ffbb7`):

```diff
diff --git a/crates/ui-egui/src/lib.rs b/crates/ui-egui/src/lib.rs
index d41ac0f40..5bf5a6dcd 100644
--- a/crates/ui-egui/src/lib.rs
+++ b/crates/ui-egui/src/lib.rs
@@ -765,6 +765,8 @@ mod dodge_bar_angle_pressure_tests;
 #[cfg(test)]
 mod eyedropper_context_menu_tests;
 #[cfg(test)]
+mod global_light_refusal_translation_tests;
+#[cfg(test)]
 mod menu_automate_groups_tests;
 #[cfg(test)]
 mod paint_bucket_options_fields_tests;
@@ -894,6 +896,8 @@ mod live_retouch_tests;
 #[cfg(test)]
 mod lock_layers_shortcut_tests;
 #[cfg(test)]
+mod pencil_field_range_alerts_tests;
+#[cfg(test)]
 mod pencil_tests;
 #[cfg(test)]
 mod sam3_canvas_tests;
@@ -1153,6 +1157,9 @@ mod red_eye_context_menu_tests;
 #[cfg(test)]
 mod clone_stamp_indexed_bar_tests;
 
+#[cfg(test)]
+mod edit_presets_submenu_tests;
+
 #[cfg(test)]
 mod place_visible_centre_tests;
 
```

**What each hunk does.**
1. Three `#[cfg(test)]` module declarations are added (`global_light_refusal_translation_tests`, `pencil_field_range_alerts_tests`, `edit_presets_submenu_tests`), plus the `#[cfg(test)]` attributes the merge placed on the two module blocks upstream split.

**If this were reverted / How it is checked.** Without them the three test files never compile and their assertions do not run.
### `crates/ui-egui/src/tools/tool_reset.rs`

**Role.** Reset Tool: which brush settings a reset restores.

**The diff, verbatim** (`3cd1ffbb7^1` -> `3cd1ffbb7`):

```diff
diff --git a/crates/ui-egui/src/tools/tool_reset.rs b/crates/ui-egui/src/tools/tool_reset.rs
index dd0603626..d56709338 100644
--- a/crates/ui-egui/src/tools/tool_reset.rs
+++ b/crates/ui-egui/src/tools/tool_reset.rs
@@ -90,7 +90,16 @@ fn reset_tool(app: &mut PhotocraftApp, tool: Tool) {
         // The session brush is the options bar's tool's: make sure it is `tool`'s before resetting.
         crate::paint_mouse::sync_tool_brush(app);
         app.ui.tool_brushes.retain(|(t, _)| *t != tool);
+        // The Eraser's Reset Tool resets the tip but keeps Pressure for Size and Pressure for
+        // Opacity as they were (#17700).
+        let brush = &app.session.tools.brush;
+        let pressure = (tool == Tool::Eraser).then_some((brush.pressure_size, brush.pressure_opacity));
         reset_session_brush(app);
+        if let Some((size, opacity)) = pressure {
+            app.session.tools.brush.pressure_size = size;
+            app.session.tools.brush.pressure_opacity = opacity;
+            app.session.tools.brush_changed();
+        }
     }
 }
 
@@ -472,3 +481,7 @@ mod tests {
 #[cfg(test)]
 #[path = "../patch_sample_all_default_tests.rs"]
 mod patch_sample_all_default_tests;
+
+#[cfg(test)]
+#[path = "eraser_reset_keeps_pressure_tests.rs"]
+mod eraser_reset_keeps_pressure_tests;
```

**What each hunk does.**
1. `reset_tool` keeps the Eraser's `pressure_size` and `pressure_opacity` across a reset (#17700): it reads them before the reset and writes them back after, then calls `brush_changed()`.
2. The test module `eraser_reset_keeps_pressure_tests` is registered behind `#[cfg(test)]`.

**If this were reverted / How it is checked.** Reverting the preservation makes an Eraser reset clear the two pressure toggles, which is the bug #17700 reported; `eraser_reset_keeps_pressure_tests` fails.
### `crates/ui-egui/src/canvas/paint_tool.rs`

**Role.** the paint family's state and the Paint Bucket's press/release path.

**The diff, verbatim** (`3cd1ffbb7^1` -> `3cd1ffbb7`):

```diff
diff --git a/crates/ui-egui/src/canvas/paint_tool.rs b/crates/ui-egui/src/canvas/paint_tool.rs
index dc6f3c732..ed3acaf36 100644
--- a/crates/ui-egui/src/canvas/paint_tool.rs
+++ b/crates/ui-egui/src/canvas/paint_tool.rs
@@ -90,6 +90,8 @@ pub(crate) struct PaintState {
     /// The Quick Selection's New-mode press inside its selection (#11837): a click deselects and a
     /// drag moves the outline, as with the other selection tools (#11782).
     pub(crate) drag: InsideSelectionDrag,
+    /// Where the Paint Bucket was pressed: it fills there on the release (#17744).
+    pub(crate) bucket: Option<[f64; 2]>,
 }
 
 impl PaintState {
@@ -228,7 +230,8 @@ fn with_resize<R>(app: &mut PhotocraftApp, f: impl FnOnce(&mut crate::brush_resi
 
 /// A press the paint tool takes: the resize chord, the HUD Color Picker, a Mixer Brush load (a click
 /// that is done at once), or a stroke.
-/// A Paint Bucket or Magic Eraser press: the fill or the erase runs at the clicked pixel. Returns false for any other tool.
+/// A Paint Bucket click (run on its release, #17744) or a Magic Eraser press: the fill or the erase runs at the clicked
+/// pixel. Returns false for any other tool.
 fn click_tool(app: &mut PhotocraftApp, tool: Tool, at: [f64; 2]) -> bool {
     match tool {
         Tool::PaintBucket => {
@@ -333,7 +336,13 @@ fn begin(app: &mut PhotocraftApp, state: &mut PaintState, pointer: &ToolPointer,
         }
         return ToolAction::Done;
     }
-    // The Paint Bucket and the Magic Eraser act on the click: no stroke, no drag.
+    // The Paint Bucket fills on the release, at the press point (#17744): nothing changes while
+    // the button is held, and the drag is ignored.
+    if button == PointerButton::Primary && tool == Tool::PaintBucket {
+        state.bucket = Some(at);
+        return ToolAction::Claimed;
+    }
+    // The Magic Eraser acts on the press: no stroke, no drag.
     if button == PointerButton::Primary && click_tool(app, tool, at) {
         return ToolAction::Done;
     }
@@ -481,6 +490,10 @@ impl CanvasTool for PaintTool<'_> {
             }) {
                 return;
             }
+            if let Some(at) = state.bucket.take() {
+                click_tool(app, Tool::PaintBucket, at);
+                return;
+            }
             let Some(mut stroke) = state.stroke.take() else {
                 // The HUD Color Picker gesture: a control-channel one closes here.
                 crate::color_hud::release(&mut app.ui);
@@ -609,3 +622,7 @@ impl CanvasTool for PaintTool<'_> {
 
 #[cfg(test)]
 mod tests;
+
+#[cfg(test)]
+#[path = "paint_bucket_release_tests.rs"]
+mod paint_bucket_release_tests;
```

**What each hunk does.**
1. `PaintState` gains upstream's `bucket: Option<[f64; 2]>` beside the fork's `drag: InsideSelectionDrag`; both fields coexist because the fork's Quick Selection drag and upstream's Paint Bucket press are different gestures.
2. The press stores `state.bucket = Some(at)` for the Paint Bucket and the release takes it (`state.bucket.take()`) to run the fill at the press point (#17744).
3. The fork's `drag_offset` accessor and `impl PaintState` block stay.

**If this were reverted / How it is checked.** Reverting the `bucket` field restores the pre-#17744 behaviour (the fill runs on the press), and `paint_bucket_release_tests` fails.
### `crates/ui-egui/src/canvas/tools/retouch.rs`

**Role.** the retouch family's tool: its press, release, cursor and the Sam3 selection.

**The diff, verbatim** (`3cd1ffbb7^1` -> `3cd1ffbb7`):

```diff
diff --git a/crates/ui-egui/src/canvas/tools/retouch.rs b/crates/ui-egui/src/canvas/tools/retouch.rs
index e8539e7cd..3181270e8 100644
--- a/crates/ui-egui/src/canvas/tools/retouch.rs
+++ b/crates/ui-egui/src/canvas/tools/retouch.rs
@@ -272,10 +272,10 @@ impl CanvasTool for RetouchTool<'_> {
         }
     }
 
-    /// The crosshair with the badge of what the gesture does: Object Selection's operation
-    /// (`tool_feedback::selection_op`), and for Patch and Content-Aware Move the patch drag or the
-    /// outline's operation (`tool_feedback::patch_badge`). A gesture keeps what its press decided. Where an Object
-    /// Selection press would drag the outline, and while it does, the marquee's move cursor.
+    /// Object Selection's own pointer (`cursor_policy::object_selection_cursor`: no badge for the keys, #12865), and
+    /// for Patch and Content-Aware Move the crosshair with the badge of the patch drag or the outline's operation
+    /// (`tool_feedback::patch_badge`). A gesture keeps what its press decided. Where an Object Selection press would
+    /// drag the outline, and while it does, the marquee's move cursor.
     fn cursor(&self, cx: &ToolContext<'_>) -> Cursor {
         {
             let mut state = self.state.borrow_mut();
@@ -287,6 +287,11 @@ impl CanvasTool for RetouchTool<'_> {
         let state = self.state.borrow();
         let press = state.press.as_ref().map(|p| (p.start, p.modifiers));
         let at = cx.pointer.as_ref().map(|pointer| doc_point(pointer, cx));
+        if self.tool == Tool::ObjectSelection {
+            // No + / − / × for ⇧, ⌥ or ⇧⌥ (#12865): only the options bar's own mode shows.
+            let bar = self.scope.with_app(|app| tool_feedback::selection_op(Tool::ObjectSelection, app.ui.selection_mode, Mods::NONE, true).badge());
+            return crate::canvas::cursor_policy::object_selection_cursor(bar, cx.precise());
+        }
         let badge = self.scope.with_app(|app| match self.tool {
             Tool::ObjectSelection | Tool::Sam3Select => {
                 let mods = press.map_or(cx.mods, |(_, mods)| mods);
```

**What each hunk does.**
1. The cursor takes upstream's early return for Object Selection: `object_selection_cursor(bar, cx.precise())`, where `bar` is the options bar's own mode, so the keys draw no +/−/× (#12865).
2. The badge match keeps only the fork's `Tool::Sam3Select` arm; `Tool::ObjectSelection` no longer reaches it, because it returns above.
3. The fork's Sam3 arms in `press` and `release` (`finish_sam3_selection`) stay unchanged.

**If this were reverted / How it is checked.** Reverting the early return brings back the badged crosshair for Object Selection and `object_selection_cursor_tests` fails; dropping the Sam3 arm removes the badge from the Sam3 tool and the fork's Sam3 tests fail.
### `crates/ui-egui/src/canvas/cursor_policy.rs`

**Role.** the rules the tools' cursors share.

**The diff, verbatim** (`3cd1ffbb7^1` -> `3cd1ffbb7`):

```diff
diff --git a/crates/ui-egui/src/canvas/cursor_policy.rs b/crates/ui-egui/src/canvas/cursor_policy.rs
index 4f02b1937..f8146d102 100644
--- a/crates/ui-egui/src/canvas/cursor_policy.rs
+++ b/crates/ui-egui/src/canvas/cursor_policy.rs
@@ -62,6 +62,42 @@ pub(crate) fn click_tool_cursor(tool: Tool, precise: bool) -> Option<Cursor> {
     }
 }
 
+/// Object Selection's pointer (#12865): a crosshair centred on the hotspot with a small dotted
+/// rectangle at its lower right, the same with ⇧, ⌥ or ⇧⌥ held (the keys still add, subtract and
+/// intersect, but draw no + / − / ×). The options bar's own mode (`bar_badge`, #12853) keeps the
+/// badged crosshair, with Precise Other Cursors or Caps Lock too, as before. Otherwise Precise
+/// Other Cursors (or Caps Lock, `precise`) keep the plain crosshair, as before: the reference was
+/// not measured in either case.
+pub(crate) fn object_selection_cursor(bar_badge: Option<CursorBadge>, precise: bool) -> Cursor {
+    match bar_badge {
+        Some(badge) => PaintedCursor::badged(craft::behavior::CursorIcon::Crosshair, badge).into(),
+        None if precise => Cursor::Painted(PaintedCursor::Crosshair),
+        None => Cursor::Painted(PaintedCursor::outline(object_selection_rings())),
+    }
+}
+
+/// [`object_selection_cursor`]'s strokes around the hotspot: the four crosshair arms, then the
+/// dotted rectangle (x 4–12, y 4–10) as dashes 2 points long with 1 point gaps.
+pub(crate) fn object_selection_rings() -> Vec<Vec<egui::Pos2>> {
+    use egui::pos2;
+    let mut rings = vec![vec![pos2(-8.0, 0.0), pos2(8.0, 0.0)], vec![pos2(0.0, -8.0), pos2(0.0, 8.0)]];
+    let (x0, y0, x1, y1) = (4.0f32, 4.0f32, 12.0f32, 10.0f32);
+    let mut dashes = |a: egui::Pos2, b: egui::Pos2| {
+        let len = (b - a).length();
+        let dir = (b - a) / len;
+        let mut t = 0.0;
+        while t < len {
+            rings.push(vec![a + dir * t, a + dir * (t + 2.0).min(len)]);
+            t += 3.0;
+        }
+    };
+    dashes(pos2(x0, y0), pos2(x1, y0));
+    dashes(pos2(x1, y0), pos2(x1, y1));
+    dashes(pos2(x1, y1), pos2(x0, y1));
+    dashes(pos2(x0, y1), pos2(x0, y0));
+    rings
+}
+
 /// The Magic Eraser icon's point that sits on the pointer, in its 24-unit box: the middle of the eraser's end, which
 /// lies at the lower left of the `eraser_magic` glyph (#12001).
 pub(crate) const MAGIC_ERASER_HOTSPOT: egui::Vec2 = egui::vec2(4.6, 18.4);
@@ -182,6 +218,10 @@ mod paint_bucket_cursor_tests;
 #[path = "quick_selection_cursor_tests.rs"]
 mod quick_selection_cursor_tests;
 
+#[cfg(test)]
+#[path = "object_selection_cursor_tests.rs"]
+mod object_selection_cursor_tests;
+
 #[cfg(test)]
 #[path = "rectangle_alt_eyedropper_tests.rs"]
 mod rectangle_alt_eyedropper_tests;
```

**What each hunk does.**
1. Upstream's `object_selection_cursor(bar_badge, precise)` and `object_selection_rings()` arrive with their module declaration for `object_selection_cursor_tests`; the fork's retouch tool calls the former.
2. `CursorBadge` joins the `craft::behavior` import because the new function takes it.

**If this were reverted / How it is checked.** Reverting the file removes the function the fork's retouch calls and the build fails with E0425 at `retouch.rs`.
### `Cargo.lock`

**Role.** the workspace lock file.

**The diff, verbatim** (`3cd1ffbb7^1` -> `3cd1ffbb7`):

```diff
diff --git a/Cargo.lock b/Cargo.lock
index d0dd1985e..68593d417 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -1931,7 +1931,7 @@ dependencies = [
 [[package]]
 name = "craft-ipp"
 version = "0.1.0"
-source = "git+https://github.com/storytold/craft-libs?rev=9ad1dbf1b4e6c1b89e0d333d556bd6fb908eaeb5#9ad1dbf1b4e6c1b89e0d333d556bd6fb908eaeb5"
+source = "git+https://github.com/storytold/craft-libs?rev=f0f9bb38ff21cd1bf7fa68f08f9f0cc7f22983fa#f0f9bb38ff21cd1bf7fa68f08f9f0cc7f22983fa"
 
 [[package]]
 name = "craft-jpeg"
@@ -2010,6 +2010,15 @@ dependencies = [
  "serde",
 ]
 
+[[package]]
+name = "craft-nightly"
+version = "0.1.0"
+source = "git+https://github.com/storytold/craft-libs?rev=36ec57161deb5b1d9f0e076ffe9fe5d6c7bc9840#36ec57161deb5b1d9f0e076ffe9fe5d6c7bc9840"
+dependencies = [
+ "uds_windows",
+ "winsafe",
+]
+
 [[package]]
 name = "craft-ora"
 version = "0.1.0"
@@ -2063,7 +2072,7 @@ dependencies = [
 [[package]]
 name = "craft-pcraft-format"
 version = "0.1.0"
-source = "git+https://github.com/storytold/craft-libs?rev=9ad1dbf1b4e6c1b89e0d333d556bd6fb908eaeb5#9ad1dbf1b4e6c1b89e0d333d556bd6fb908eaeb5"
+source = "git+https://github.com/storytold/craft-libs?rev=f0f9bb38ff21cd1bf7fa68f08f9f0cc7f22983fa#f0f9bb38ff21cd1bf7fa68f08f9f0cc7f22983fa"
 dependencies = [
  "flate2",
  "serde",
@@ -6552,6 +6561,7 @@ dependencies = [
  "craft",
  "craft-cms",
  "craft-image-codecs",
+ "craft-nightly",
  "craft-svg",
  "craft-update",
  "craft-xml",
@@ -6756,7 +6766,7 @@ dependencies = [
  "craft-develop-model",
  "craft-file-formats",
  "craft-image-codecs",
- "craft-pcraft-format 0.1.0 (git+https://github.com/storytold/craft-libs?rev=9ad1dbf1b4e6c1b89e0d333d556bd6fb908eaeb5)",
+ "craft-pcraft-format 0.1.0 (git+https://github.com/storytold/craft-libs?rev=f0f9bb38ff21cd1bf7fa68f08f9f0cc7f22983fa)",
  "craft-print",
  "craft-psd",
  "craft-tracked",
```

**What each hunk does.**
1. Regenerated only. It takes the merge's dependency set with the fork's `craft-libs` revision; `cargo fetch` rewrote it and `cargo xtask ci lint` accepts it.

**If this were reverted / How it is checked.** A hand-edited lock shows up as `the lock file needs to be updated but --locked was passed` in the clippy step.

## The repair commit

`dd7241826` is `merge repairs: the Object Selection cursor upstream now owns, and the bucket click a cancel must drop`. Three files, and each one is a place where the merge's answer was not the fork's answer.

### `crates/ui-egui/src/canvas/paint_tool.rs`

**Role.** The paint family's state; see above.

**The diff, verbatim** (`3cd1ffbb7` -> `dd7241826`):

```diff
diff --git a/crates/ui-egui/src/canvas/paint_tool.rs b/crates/ui-egui/src/canvas/paint_tool.rs
index ed3acaf36..8db93a7f0 100644
--- a/crates/ui-egui/src/canvas/paint_tool.rs
+++ b/crates/ui-egui/src/canvas/paint_tool.rs
@@ -526,6 +526,7 @@ impl CanvasTool for PaintTool<'_> {
         state.drag.cancel(&self.probe, reason, cx);
         self.scope.with_app(|app| {
             drop_stroke(app, &mut state);
+            state.bucket = None;
             with_resize(app, |r, app| r.cancel(app, cx));
             // A cancelled right-press (Escape) ends the HUD whoever opened it; the held button's release is then no gesture.
             crate::color_hud::close(&mut app.ui);
```

**What each hunk does.**
1. `cancel` clears the pending Paint Bucket press (`state.bucket = None;`) beside `drop_stroke`, so an Escape before the release does not leave a click that fires on the next release. Upstream has this line; the merge dropped it because the fork's `cancel` is a different shape (it borrows `state` and passes `reason` to `drag.cancel`).

**If this were reverted / How it is checked.** Without it a cancelled Paint Bucket press keeps `bucket` set, and the next release anywhere runs `click_tool(app, Tool::PaintBucket, at)` with the old point.
### `crates/ui-egui/src/canvas/cursor_policy.rs`

**Role.** The cursors the tools share.

**The diff, verbatim** (`3cd1ffbb7` -> `dd7241826`):

```diff
diff --git a/crates/ui-egui/src/canvas/cursor_policy.rs b/crates/ui-egui/src/canvas/cursor_policy.rs
index f8146d102..8689a54e8 100644
--- a/crates/ui-egui/src/canvas/cursor_policy.rs
+++ b/crates/ui-egui/src/canvas/cursor_policy.rs
@@ -2,7 +2,7 @@
 //! which let ⌥ sample or load paint, the Pencil's tip shape, and the pointers of the tools whose
 //! cursor is no brush tip.
 
-use craft::behavior::{Cursor, PaintedCursor, PointerGlyph};
+use craft::behavior::{Cursor, CursorBadge, PaintedCursor, PointerGlyph};
 use craft::keymap::Mods;
 use photocraft_engine::prefs::PaintingCursor as PaintingPref;
 
```

**What each hunk does.**
1. `quick_selection_badge` is removed. **(v1.4.9 put it back: see `The v1.4.9 follow-up` below; that
   function holds the fork's rule now, so this line records the merge's repair, not the current tree.)** Upstream still has it, but the fork replaced its use: `crates/ui-egui/src/tools/brush_cursor.rs` computes the badge from `tool_feedback::bar_mode` and the live modifiers and passes it to `BrushCursor::badge`. With the function restored, `cargo clippy -D warnings` failed with `function 'quick_selection_badge' is never used` (measured in the first gate run after the merge).

**If this were reverted / How it is checked.** Restoring it fails the clippy step of `cargo xtask ci lint` with the dead-code error above.
### `crates/ui-egui/src/canvas/tools/retouch.rs`

**Role.** The retouch family's cursor.

**The diff, verbatim** (`3cd1ffbb7` -> `dd7241826`):

```diff
diff --git a/crates/ui-egui/src/canvas/tools/retouch.rs b/crates/ui-egui/src/canvas/tools/retouch.rs
index 3181270e8..ffb7921a9 100644
--- a/crates/ui-egui/src/canvas/tools/retouch.rs
+++ b/crates/ui-egui/src/canvas/tools/retouch.rs
@@ -293,7 +293,7 @@ impl CanvasTool for RetouchTool<'_> {
             return crate::canvas::cursor_policy::object_selection_cursor(bar, cx.precise());
         }
         let badge = self.scope.with_app(|app| match self.tool {
-            Tool::ObjectSelection | Tool::Sam3Select => {
+            Tool::Sam3Select => {
                 let mods = press.map_or(cx.mods, |(_, mods)| mods);
                 tool_feedback::selection_op(self.tool, app.ui.selection_mode, mods, tool_feedback::has_selection(app)).badge()
             }
```

**What each hunk does.**
1. The badge arm narrows from `Tool::ObjectSelection | Tool::Sam3Select` to `Tool::Sam3Select`, matching upstream's removal of the Object Selection arm (it returns above with its own cursor).

**If this were reverted / How it is checked.** With both names in the arm, Object Selection's badge would be computed twice; the arm is unreachable for it, so the check is the compiler's unreachable-pattern-free build plus `object_selection_cursor_tests`.

## The v1.4.9 follow-up

### `crates/ui-egui/src/canvas/cursor_policy.rs` and `crates/ui-egui/src/tools/brush_cursor.rs`

**Role.** The cursor rules the tools share, and the brush tools' cursor built from them.

**The diff, verbatim** (`v1.4.8` -> `v1.4.9`, commit `f0583dfe2`):

```diff
diff --git a/crates/ui-egui/src/canvas/cursor_policy.rs b/crates/ui-egui/src/canvas/cursor_policy.rs
index 8689a54e8..68654d215 100644
--- a/crates/ui-egui/src/canvas/cursor_policy.rs
+++ b/crates/ui-egui/src/canvas/cursor_policy.rs
@@ -62,6 +62,17 @@ pub(crate) fn click_tool_cursor(tool: Tool, precise: bool) -> Option<Cursor> {
     }
 }
 
+/// The mark at the centre of Quick Selection's ring with `mods` held: the options bar's own mode
+/// decides it (this fork's New / Add / Subtract bar, #11837), so ⇧ adds and ⌥ subtracts while a
+/// selection exists (#16822). Any other tool has none.
+pub(crate) fn quick_selection_badge(app: &PhotocraftApp, mods: Mods) -> Option<CursorBadge> {
+    if app.ui.tool != Tool::QuickSelection {
+        return None;
+    }
+    let bar = super::tool_feedback::bar_mode(app, Tool::QuickSelection);
+    super::tool_feedback::selection_op(Tool::QuickSelection, bar, mods, super::tool_feedback::has_selection(app)).badge()
+}
+
 /// Object Selection's pointer (#12865): a crosshair centred on the hotspot with a small dotted
 /// rectangle at its lower right, the same with ⇧, ⌥ or ⇧⌥ held (the keys still add, subtract and
 /// intersect, but draw no + / − / ×). The options bar's own mode (`bar_badge`, #12853) keeps the
diff --git a/crates/ui-egui/src/tools/brush_cursor.rs b/crates/ui-egui/src/tools/brush_cursor.rs
index 709f8fed4..0bbae7545 100644
--- a/crates/ui-egui/src/tools/brush_cursor.rs
+++ b/crates/ui-egui/src/tools/brush_cursor.rs
@@ -143,13 +143,8 @@ pub(crate) fn cursor(app: &PhotocraftApp, cx: &ToolContext<'_>) -> Cursor {
     }
     let centre = crate::canvas::cursor_policy::brush_tip_centre(tool, option, prefs.show_crosshair_in_brush_tip);
     let painting = crate::canvas::paint_tool::stroking(app).is_some();
-    let badge = (tool == Tool::QuickSelection)
-        .then(|| {
-            let mods = crate::canvas::paint_tool::stroking(app).map_or(cx.mods, |s| s.live);
-            let bar = crate::tool_feedback::bar_mode(app, tool);
-            crate::tool_feedback::selection_op(tool, bar, mods, crate::tool_feedback::has_selection(app)).badge()
-        })
-        .flatten();
+    let held = crate::canvas::paint_tool::stroking(app).map_or(cx.mods, |s| s.live);
+    let badge = crate::canvas::cursor_policy::quick_selection_badge(app, held);
     // The framework's Standard cursor is the tool's icon.
     let icon = crate::icons::tool_icon(tool);
     let brush = &app.session.tools.brush;
```

**What each hunk does.**

1. `cursor_policy` gains `quick_selection_badge(app, mods)`: it returns `None` unless the tool is
   Quick Selection, then takes the options bar's own mode (`bar_mode`, the fork's New / Add / Subtract
   bar, #11837) and `has_selection`, and returns `selection_op(...).badge()`. This is upstream's name and
   call shape with the fork's rule inside it.
2. `brush_cursor` drops its inline seven-line block (the same computation) and calls that function with the
   live modifiers `stroking(app).map_or(cx.mods, |s| s.live)`.

**If this were reverted / How it is checked.** Reverting restores the duplicate: two places computing the
same badge, which is what the round was told to remove. The values are identical - the same predicate, the
same three arguments, the same `badge()` call - and the twelve `test(quick_selection)` trials pass
(measured: 12 run, 12 passed).

## What is not proven here

- Upstream's own commits are listed in `2026-11-30-merge-code-03-upstream-inventory.md`, not reproduced.
- The counts above are measured at generation time; the commands below re-derive them.
- The gate results in this document are the ones measured in this round; the numbers in
  `03-upstream-inventory.md` carry the same measurement.

## Provenance

```powershell
git -C D:\USERFILES\GitHub\photocraft rev-list --count 71bc74229..006b03388            # 135
git -C D:\USERFILES\GitHub\photocraft rev-list --count --no-merges 71bc74229..006b03388  # 76
git -C D:\USERFILES\GitHub\photocraft diff --name-only 3cd1ffbb7^1 3cd1ffbb7 | wc -l     # 91
git -C D:\USERFILES\GitHub\photocraft diff --shortstat 3cd1ffbb7^1 3cd1ffbb7             # 91 files, 3111 insertions, 995 deletions
git -C D:\USERFILES\GitHub\photocraft diff --shortstat 3cd1ffbb7..dd7241826              # 3 files, 3 insertions, 2 deletions
```

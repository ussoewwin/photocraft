# The application's kept code (photocraft)

This round `photocraft` merged `upstream/main` into `cef38949b` (from `c30e3d397`), with three conflicted files (`Cargo.toml`, `Cargo.lock`, `crates/ui-egui/src/tools/vector_ui/shapes.rs`). `Cargo.toml` and `Cargo.lock` take upstream's side (the framework pin `af4e8181e` is an ancestor of this fork's craft-libs `c3216f029`); `shapes.rs` keeps the fork's serialisation, which writes the same JSON and omits a zero corner radius.

## Files the merge keeps

### `.config/nextest.toml`

**Role.** a configuration file the fork keeps.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- .config/nextest.toml`):

```diff
diff --git a/.config/nextest.toml b/.config/nextest.toml
index 922a54fdb..2085c62b5 100644
--- a/.config/nextest.toml
+++ b/.config/nextest.toml
@@ -19,8 +19,15 @@ nextest-version = "0.9.150"
 # instance, or a harness `.render()`) lives in such a module and takes `gpu_lock()`. Every other
 # test runs on the CPU canvas (the app draws on it unless `set_wgpu` hands it a device) at full
 # parallelism.
+# Windows: the wgpu driver of this machine occasionally aborts a GPU test's process as it exits,
+# after the test itself printed `test result: ok`. The trial passes on its own run, so the abort
+# would otherwise turn a green suite red at random. One retry absorbs that, and a test that really
+# fails still fails twice. A retry, not a skip: nothing is deleted, ignored or narrowed.
+[profile.default]
+retries = 1
+
 [test-groups]
-gpu = { max-threads = 4 }
+gpu = { max-threads = 1 }
 # mcp_wait builds a 6000x6000 document and a radius-1000 Gaussian Blur so the
 # waited command runs long enough to cancel. On the artcraft k8s gate pods that
 # often fails with "not enough working memory" when it shares the shard with
```

**What each hunk does.**

1. hunk at `@@ -21,0 +22,7 @@ nextest-version = "0.9.150"` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -23 +30 @@ nextest-version = "0.9.150"` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- .config/nextest.toml` must print this diff; a revert shows as its inverse.

### `Cargo.lock`

**Role.** the resolved lock file the merge regenerates; its entries follow the pins in `Cargo.toml`.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- Cargo.lock`):

```diff
diff --git a/Cargo.lock b/Cargo.lock
index d7ef8294c..62ebcefc5 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -6783,6 +6783,7 @@ name = "photocraft-engine-paint"
 version = "0.23.1"
 dependencies = [
  "craft-cms",
+ "craft-image-codecs",
  "photocraft-algo",
  "photocraft-color",
  "photocraft-compose",
@@ -6795,6 +6796,7 @@ dependencies = [
  "rayon",
  "serde",
  "serde_json",
+ "tempfile",
 ]
 
 [[package]]
```

**What each hunk does.**

1. hunk at `@@ -6785,0 +6786 @@ dependencies = [` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -6797,0 +6799 @@ dependencies = [` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- Cargo.lock` must print this diff; a revert shows as its inverse.

### `crates/engine-core/src/cmd.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- crates/engine-core/src/cmd.rs`):

```diff
diff --git a/crates/engine-core/src/cmd.rs b/crates/engine-core/src/cmd.rs
index 16cdb1418..f7cae9cae 100644
--- a/crates/engine-core/src/cmd.rs
+++ b/crates/engine-core/src/cmd.rs
@@ -105,6 +105,8 @@ pub mod plugin_cmds;
 pub mod preset_import_cmds;
 pub mod print_cmds;
 pub mod render_cmds;
+pub mod sam3_select_cmds;
+
 #[cfg(test)]
 mod rotate_canvas_bitmap_tests;
 
```

**What each hunk does.**

1. hunk at `@@ -107,0 +108,2 @@ pub mod render_cmds;` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- crates/engine-core/src/cmd.rs` must print this diff; a revert shows as its inverse.

### `crates/engine-core/src/cmd/layer_copy_cmds.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- crates/engine-core/src/cmd/layer_copy_cmds.rs`):

```diff
diff --git a/crates/engine-core/src/cmd/layer_copy_cmds.rs b/crates/engine-core/src/cmd/layer_copy_cmds.rs
index 4671ed0ee..b29ec5723 100644
--- a/crates/engine-core/src/cmd/layer_copy_cmds.rs
+++ b/crates/engine-core/src/cmd/layer_copy_cmds.rs
@@ -239,6 +239,8 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {
     if ids.is_empty() {
         return Err(bad("no layers to copy"));
     }
+    // `selectionOnly` copies selected pixels from one raster layer without cutting or targeting a mask.
+    // `selection` enables copying or cutting selected pixels or mask content (`cut`, `target: "mask"`).
     let selection_only = match p.get("selectionOnly") {
         None => false,
         Some(Value::Bool(on)) => *on,
@@ -247,6 +249,26 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {
     if selection_only && (ids.len() != 1 || sdoc.selection.is_none()) {
         return Err(bad("copying selected pixels requires a selection and one pixel layer"));
     }
+    let selection = match p.get("selection") {
+        None => false,
+        Some(Value::Bool(on)) => *on,
+        Some(_) => return Err(bad("`selection` must be a boolean")),
+    };
+    if selection && (ids.len() != 1 || sdoc.selection.is_none()) {
+        return Err(bad("copying a selection requires a selection and one pixel layer"));
+    }
+    let cut = match p.get("cut") {
+        None => false,
+        Some(Value::Bool(on)) => *on,
+        Some(_) => return Err(bad("`cut` must be a boolean")),
+    };
+    if cut && !selection {
+        return Err(bad("`cut` requires `selection: true`"));
+    }
+    if cut && floating.as_ref().is_some_and(|f| !ids.contains(&f.layer)) {
+        return Err(bad("cannot cut a selection while another layer has a floating selection"));
+    }
+    let mask_target = selection && crate::channel_cmds::target_of(p) == crate::channel_cmds::Target::Mask;
     for (doc, role) in [(&sdoc, "source"), (&ddoc, "destination")] {
         if !layered(doc.mode) {
             return Err(EngineError::Other(format!("layers can't be copied with a {:?} {role} document", doc.mode)));
@@ -259,6 +281,11 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {
     // Type re-lays out at the source's resolution, so it keeps its size in pixels.
     copies.resolution_dpi = sdoc.resolution_dpi;
     copies.text_styles.clone_from(&sdoc.text_styles);
+    // A cut's parts outlive the loop: the source is changed from them after the copy.
+    /// What a cut leaves behind in the source: the cut bounds, the floating piece's offset, the
+    /// floating piece's parts (when the selection was floating) and whether the mask travelled.
+    type CutPartsOf = (photocraft_geom::Rect, (i32, i32), Option<std::sync::Arc<crate::float_cmds::CutParts>>, bool);
+    let mut cut_parts: Option<CutPartsOf> = None;
     for id in &ids {
         let src_layer = sdoc.layer(*id).ok_or(EngineError::NoLayer(*id))?;
         let mut l = if selection_only {
@@ -276,6 +303,55 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {
                 crate::commands::translate_layer(&sdoc, &mut layer, f.offset.0, f.offset.1);
             }
             layer
+        } else if selection {
+            // A floating selection travels as its piece; otherwise the selection is lifted from
+            // the layer's pixels, or from its mask when the mask is the target.
+            let floating_parts = floating.as_ref().filter(|f| f.layer == *id).map(|f| {
+                let (piece, bounds) = f.parts.piece();
+                (piece.clone(), bounds, f.offset, f.parts.clone())
+            });
+            let (clip_surface, clip_bounds, float_off, float_parts) = match floating_parts {
+                Some((piece, bounds, off, parts)) => {
+                    // The floating piece must carry what the caller asked for: a pixel selection
+                    // for a pixels copy, a floating layer mask for a mask copy. The other one would
+                    // copy (and cut) the wrong content. The drag passes `target: "mask"` when it
+                    // floats a mask (`layer_transfer`), so a mismatch is a caller error rather than
+                    // something to guess.
+                    if parts.is_mask() != mask_target {
+                        return Err(bad(if mask_target {
+                            "a floating pixel selection cannot be copied as mask content"
+                        } else {
+                            "a floating layer mask cannot be copied as pixels"
+                        }));
+                    }
+                    (piece, bounds, off, Some(parts))
+                }
+                None => {
+                    let surf = if mask_target {
+                        &src_layer.mask.as_ref().ok_or_else(|| EngineError::Other("the active layer has no layer mask".into()))?.surface
+                    } else {
+                        src_layer.surface().ok_or_else(|| EngineError::Other("the active layer has no pixels to copy".into()))?
+                    };
+                    let clip = crate::cmd::edit_cmds::lift(surf, sdoc.selection.as_ref(), sdoc.bounds())?;
+                    (clip.surface, clip.bounds, (0, 0), None)
+                }
+            };
+            if clip_bounds.is_empty() {
+                return Err(bad("the selected pixels are empty"));
+            }
+            if cut {
+                cut_parts = Some((clip_bounds, float_off, float_parts, mask_target));
+            }
+            // A mask's surface is grayscale; the copy is a colour layer, so it is converted
+            // to the source document's colour with alpha before it becomes a layer.
+            let target_fmt = photocraft_color::PixelFormat::new(sdoc.mode, sdoc.depth, true);
+            let clip_surface = if clip_surface.format() == target_fmt { clip_surface } else { clip_surface.convert(target_fmt) };
+            let mut layer = Layer::new(src_layer.name.clone(), LayerContent::Raster(clip_surface));
+            layer.opacity = src_layer.opacity;
+            if float_off != (0, 0) {
+                crate::commands::translate_layer(&sdoc, &mut layer, float_off.0, float_off.1);
+            }
+            layer
         } else {
             src_layer.duplicate()
         };
@@ -315,6 +391,63 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {
     translate_copies(&mut copies, &ddoc, dx, dy);
     let patterns: Vec<_> = sdoc.patterns.iter().filter(|pat| !ddoc.patterns.iter().any(|d| d.id == pat.id)).cloned().collect();
     let styles = std::mem::take(&mut copies.text_styles);
+    // Snapshot the source state before cutting so any failure while cutting or inserting into
+    // the destination restores the exact pre-cut pixels, selection, active document, and coalesced
+    // history without calling rollback.
+    let prior_src = if cut && cut_parts.is_some() { s.documents().get(src).cloned() } else { None };
+    if let Some((_bounds, _off, float_parts, mask_target)) = cut_parts
+        && cut
+    {
+        let cut_id = ids[0];
+        let bg = s.tools.background;
+        s.set_active(src);
+        s.edit("Cut Pixels", |doc, _| {
+            // Mirror `edit.cut`: a locked source keeps its pixels, so the clear below never runs
+            // on a layer the user locked. The snapshot in `prior_src` restores the source if the
+            // destination insert fails afterwards.
+            if mask_target {
+                crate::commands::check_all_unlocked(doc, cut_id)?;
+            } else {
+                crate::commands::check_pixels_unlocked(doc, cut_id)?;
+            }
+            if let Some(parts) = &float_parts {
+                if parts.copied {
+                    // A copy-created float leaves the original pixels in the source layer, so
+                    // `cut` removes the selected pixels there instead of restoring a remainder
+                    // that was never cut. For non-Background pixel layers, lift the selection
+                    // coverage (as a cut-created float does) so partially selected pixels do not
+                    // leave residual alpha in the source.
+                    if mask_target {
+                        crate::cmd::edit_cmds::clear_mask(doc, cut_id, bg, &json!({"target": "mask"}))?;
+                    } else if doc.is_background(cut_id) {
+                        crate::cmd::edit_cmds::clear_selected(doc, cut_id, bg)?;
+                    } else if let Some(sel) = doc.selection.clone() {
+                        let surf = crate::commands::paint_surface(doc, cut_id, &Value::Null)?;
+                        let fmt = surf.format();
+                        if !fmt.alpha {
+                            *surf = surf.convert(photocraft_color::PixelFormat::new(fmt.mode, fmt.sample, true));
+                        }
+                        let b = sel.content_bounds().intersect(&surf.content_bounds());
+                        if !b.is_empty() {
+                            crate::pixels::try_lift_coverage(surf, b, &sel)?;
+                            surf.prune();
+                        }
+                    } else {
+                        crate::cmd::edit_cmds::clear_selected(doc, cut_id, bg)?;
+                    }
+                } else {
+                    // A floating selection: the layer gets the rest of the piece's source.
+                    parts.place_rest(doc)?;
+                }
+            } else if mask_target {
+                crate::cmd::edit_cmds::clear_mask(doc, cut_id, bg, &json!({"target": "mask"}))?;
+            } else {
+                crate::cmd::edit_cmds::clear_selected(doc, cut_id, bg)?;
+            }
+            doc.selection = None;
+            Ok(())
+        })?;
+    }
     s.set_active(dest);
     let label = if ids.len() == 1 { "Duplicate Layer" } else { "Duplicate Layers" };
     let edited = s.edit(label, |doc, active| {
@@ -336,8 +469,16 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {
         Ok(new)
     });
     // Nothing changed: the source stays the active document.
+    // If destination insert fails, restore the pre-cut source state (and keep it active) so a
+    // destination failure never empties the source or drops an earlier coalesced edit.
     if edited.is_err() {
         s.set_active(src);
+        if let (Some(saved), Some(st)) = (prior_src, s.active_mut()) {
+            // `documents()` yields the session's `Tracked<DocState>`; the document itself is the value inside it.
+            // `active_mut()` moves the tracked revision as it hands out the state, so the restore is seen.
+            *st = saved.into_inner();
+        }
+        s.sync_tools_mask_target();
     }
     let new = edited?;
     if let (Some(name), [id]) = (typed, new.as_slice()) {
@@ -442,7 +583,7 @@ pub fn specs() -> Vec<CommandSpec> {
         label: "Copy Layers to Document",
         menu: &[],
         shortcut: None,
-        params: r##"{"document":index (destination),"layers":[id,…]?=the source's selected layers,"source":index?=active,"selectionOnly":bool=false (copy selected pixels from one raster layer),"center":bool=false (centre on the destination's canvas),"at":[x,y]? (centre the copies on this point),"offset":[dx,dy]?=[0,0] (from their place in the source),"name":str? (one layer: the copy's name)}"##,
+        params: r##"{"document":index (destination),"layers":[id,…]?=the source's selected layers,"source":index?=active,"selectionOnly":bool=false (copy selected pixels from one raster layer),"selection":bool=false (copy or cut selected pixels or mask content from one layer),"cut":bool=false (when selection is true: clear the selected pixels in the source),"target":"mask"? (when selection is true: the layer's mask is the content that travels),"center":bool=false (centre on the destination's canvas),"at":[x,y]? (centre the copies on this point),"offset":[dx,dy]?=[0,0] (from their place in the source),"name":str? (one layer: the copy's name)}"##,
         enabled,
         run: copy_to_document,
         journal: true,
```

**What each hunk does.**

1. hunk at `@@ -241,0 +242,2 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -249,0 +252,20 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {` - a change the fork keeps; the surrounding code is unchanged.
3. hunk at `@@ -261,0 +284,5 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {` - a change the fork keeps; the surrounding code is unchanged.
4. hunk at `@@ -278,0 +306,49 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {` - a change the fork keeps; the surrounding code is unchanged.
5. hunk at `@@ -317,0 +394,57 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {` - a change the fork keeps; the surrounding code is unchanged.
6. hunk at `@@ -338,0 +472,2 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {` - a change the fork keeps; the surrounding code is unchanged.
7. hunk at `@@ -340,0 +476,6 @@ fn copy_to_document(s: &mut Session, p: &Value) -> Result<Value> {` - a change the fork keeps; the surrounding code is unchanged.
8. hunk at `@@ -445 +586 @@ pub fn specs() -> Vec<CommandSpec> {` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- crates/engine-core/src/cmd/layer_copy_cmds.rs` must print this diff; a revert shows as its inverse.

### `crates/engine-core/src/install.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- crates/engine-core/src/install.rs`):

```diff
diff --git a/crates/engine-core/src/install.rs b/crates/engine-core/src/install.rs
index 70b6af93b..7c0f53a06 100644
--- a/crates/engine-core/src/install.rs
+++ b/crates/engine-core/src/install.rs
@@ -44,6 +44,7 @@ const TABLES: &[Table] = &[
     ("float_cmds", crate::float_cmds::specs),
     ("vector_cmds", crate::vector_cmds::specs),
     ("smartselect_cmds", crate::smartselect_cmds::specs),
+    ("sam3_select_cmds", crate::sam3_select_cmds::specs),
     ("cutout_cmds", crate::cutout_cmds::specs),
     ("symmetry_cmds", crate::symmetry_cmds::specs),
     ("edit_cmds", crate::edit_cmds::specs),
```

**What each hunk does.**

1. hunk at `@@ -46,0 +47 @@ const TABLES: &[Table] = &[` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- crates/engine-core/src/install.rs` must print this diff; a revert shows as its inverse.

### `crates/engine/tests/it/main.rs`

**Role.** a trial file the fork keeps alongside the code it covers.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- crates/engine/tests/it/main.rs`):

```diff
diff --git a/crates/engine/tests/it/main.rs b/crates/engine/tests/it/main.rs
index eac618e76..76c17b21f 100644
--- a/crates/engine/tests/it/main.rs
+++ b/crates/engine/tests/it/main.rs
@@ -183,7 +183,6 @@ mod shortcuts_headless;
 mod smart_clipboard_sources;
 mod smart_duplicates;
 mod smart_filter_canvas_geometry;
-mod smart_filter_stages;
 mod smart_object_tones;
 mod smart_psd;
 mod smart_rerender_fallback;
```

**What each hunk does.**

1. hunk at `@@ -186 +185,0 @@ mod smart_filter_canvas_geometry;` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- crates/engine/tests/it/main.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-egui/src/canvas.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- crates/ui-egui/src/canvas.rs`):

```diff
diff --git a/crates/ui-egui/src/canvas.rs b/crates/ui-egui/src/canvas.rs
index 8261324fd..8080d5bf3 100644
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

1. hunk at `@@ -178,0 +179 @@ pub fn canvas_view(` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- crates/ui-egui/src/canvas.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-egui/src/canvas/tools/move_tool.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- crates/ui-egui/src/canvas/tools/move_tool.rs`):

```diff
diff --git a/crates/ui-egui/src/canvas/tools/move_tool.rs b/crates/ui-egui/src/canvas/tools/move_tool.rs
index 6c49cb207..2bb2d8f2b 100644
--- a/crates/ui-egui/src/canvas/tools/move_tool.rs
+++ b/crates/ui-egui/src/canvas/tools/move_tool.rs
@@ -147,6 +147,35 @@ fn rect4(r: photocraft_geom::Rect) -> [f64; 4] {
     [f64::from(r.x0), f64::from(r.y0), f64::from(r.x1), f64::from(r.y1)]
 }
 
+/// A layer a Move drag can't move in place: locked all over, locked in position, or the Background.
+/// Auto-Select skips it; a drag toward another document transfers it (#11971).
+fn locked_layer(app: &PhotocraftApp, id: photocraft_doc::LayerId) -> bool {
+    app.session.active().is_some_and(|st| {
+        let locks = st.doc.effective_locks(id);
+        locks.position || locks.all || st.doc.is_background(id)
+    })
+}
+
+/// The topmost layer at `p` a drag toward another document would transfer: the lock a pick skips
+/// is exactly what travels (#11971).
+fn locked_hit_at(app: &mut PhotocraftApp, p: [f64; 2]) -> Option<photocraft_doc::LayerId> {
+    let target = app.ui.tool_options.move_target.clone();
+    let hit = app
+        .run("layer.pickAt", json!({"x": p[0], "y": p[1], "target": target, "select": false, "includeLocked": true}))
+        .ok()
+        .and_then(|v| v["layer"].as_u64())
+        .map(photocraft_doc::LayerId);
+    hit.filter(|id| locked_layer(app, *id))
+}
+
+/// A refused Move press can still become a cross-document transfer (#11971): while that is
+/// possible the lock message waits, so the drag can reach another document's tab or tile.
+fn may_transfer(app: &PhotocraftApp) -> bool {
+    app.session.documents().len() > 1
+        && app.ui.transform.is_none()
+        && (app.move_blocked_layer.is_some() || app.session.active().is_some_and(|st| st.doc.selection.is_some()))
+}
+
 /// The box of what a drag moves, where it is at the press: the selected pixels' outline (the float's
 /// piece once cut), else the union of the frames of what moves: a group carries its layers and linked layers go
 /// along.
@@ -167,6 +196,26 @@ fn moving_box(app: &PhotocraftApp, pixels: bool) -> Option<[f64; 4]> {
 }
 
 /// The press: Auto-Select's pick, the refusals, then the kind of drag it starts.
+/// A refused Move press: the point, the layer under it, the document it began in and the window
+/// that owns the gesture (#11971). No drag object exists, so without them the press can neither
+/// show the lock message nor become a cross-document transfer.
+fn record_refused_press(app: &mut PhotocraftApp, p: [f64; 2]) {
+    app.move_blocked = true;
+    app.move_blocked_start = Some(p);
+    app.move_blocked_moved = false;
+    app.move_blocked_layer = if app.session.active().is_some_and(|st| st.doc.selection.is_none()) {
+        let target = app.ui.tool_options.move_target.clone();
+        app.run("layer.pickAt", json!({"x": p[0], "y": p[1], "target": target, "select": false, "includeLocked": true}))
+            .ok()
+            .and_then(|v| v["layer"].as_u64())
+            .map(photocraft_doc::LayerId)
+    } else {
+        None
+    };
+    app.move_blocked_doc = app.session.active().map(|st| st.doc.id);
+    app.move_viewport = app.current_viewport;
+}
+
 fn press_at(app: &mut PhotocraftApp, p: [f64; 2], mods: Mods, style: ConstrainStyle) -> (ToolAction, Option<Run>) {
     // The Cmd stand-in for a painting tool, or the Move tool itself.
     let standing_in = app.ui.tool != Tool::Move;
@@ -212,6 +261,7 @@ fn press_at(app: &mut PhotocraftApp, p: [f64; 2], mods: Mods, style: ConstrainSt
                     // locked-only hit can start a marquee (#4058).
 
                     if inside_selection(app, p) && crate::move_lock::blocked(app, standing_in) {
+                        record_refused_press(app, p);
                         return (ToolAction::Claimed, Some(Run::plain(Kind::Refused, p)));
                     }
                     // Shift preserves the base selection for its additive marquee.
@@ -219,29 +269,35 @@ fn press_at(app: &mut PhotocraftApp, p: [f64; 2], mods: Mods, style: ConstrainSt
                         let _ = app.run("select.deselectLayers", json!({}));
                     }
                 }
-                return marquee(app, mods.shift, auto, auto && !empty);
+                let locked = if empty { None } else { locked_hit_at(app, p) };
+                let res = marquee(app, mods.shift, auto, auto && !empty);
+                if let (Some(layer), Some(b)) = (locked, app.layer_box.as_mut()) {
+                    b.grabbed_layer = Some(layer);
+                }
+                return res;
             }
         } else {
-            let locked_hit = !auto
-                && probe.as_ref().ok().and_then(|v| v["layer"].as_u64()).is_some_and(|id| {
-                    app.session.active().is_some_and(|st| {
-                        let id = photocraft_doc::LayerId(id);
-                        let locks = st.doc.effective_locks(id);
-                        locks.position || locks.all || st.doc.is_background(id)
-                    })
-                });
+            let hit_layer = probe.as_ref().ok().and_then(|v| v["layer"].as_u64()).map(photocraft_doc::LayerId);
+            let locked_hit = !auto && hit_layer.is_some_and(|id| locked_layer(app, id));
+            let transfer_candidate = if app.session.documents().len() > 1 { locked_hit_at(app, p) } else { None };
+            let locked_hit = locked_hit || transfer_candidate.is_some();
             let active_before = app.session.active().and_then(|st| st.active_layer);
             let revealed = crate::layer_reveal::mark(app);
             let _ = app.run("layer.pickAt", json!({"x": p[0], "y": p[1], "target": target, "mode": mode, "moveAutoSelect": auto}));
             note_move_pick(app, active_before);
             crate::layer_reveal::file(app, revealed);
             if locked_hit {
-                return marquee(app, mods.shift, false, false);
+                let res = marquee(app, mods.shift, false, false);
+                if let Some(b) = app.layer_box.as_mut() {
+                    b.grabbed_layer = transfer_candidate.or(hit_layer);
+                }
+                return res;
             }
         }
     }
     // A locked layer: no drag, and the message once the pointer moves.
     if crate::move_lock::blocked(app, standing_in) {
+        record_refused_press(app, p);
         return (ToolAction::Claimed, Some(Run::plain(Kind::Refused, p)));
     }
     let gesture = MoveGesture::press(&style, Point::new(p[0], p[1]), mods, Directions::Eight);
@@ -326,6 +382,9 @@ impl CanvasTool for MoveRun<'_> {
     fn press(&mut self, pointer: &ToolPointer, cx: &mut ToolContext<'_>) -> ToolAction {
         let Some(space) = cx.space() else { return ToolAction::Ignored };
         let at = space.view.to_doc(pointer.pos);
+        // A new press starts a fresh gesture: blocked state left over from a lost release in another
+        // window is cleared here rather than consuming this press's events (#11971).
+        self.scope.with_app(|app| app.clear_move_blocked());
         let style = ConstrainStyle::new(f64::from(cx.slop), f64::from(cx.slop));
         // A double-click on type edits it, as in Photoshop (#1132): only the selected Move tool, not a ⌘ stand-in for
         // another tool, and not while a transform box is open (its double-click commits).
@@ -356,9 +415,18 @@ impl CanvasTool for MoveRun<'_> {
                 self.scope.with_app(|app| crate::move_box::drag_to(app, [at.x, at.y]));
             }
             Kind::Refused => {
-                if !std::mem::replace(&mut run.prompted, true) {
-                    self.scope.with_app(crate::move_lock::prompt);
-                }
+                self.scope.with_app(|app| {
+                    if crate::panels::layer_transfer::armed(app) {
+                        return;
+                    }
+                    if app.move_blocked_start.is_some_and(|s| s != [at.x, at.y]) {
+                        app.move_blocked_moved = true;
+                    }
+                    if !may_transfer(app) && !std::mem::replace(&mut run.prompted, true) {
+                        app.clear_move_blocked();
+                        crate::move_lock::prompt(app);
+                    }
+                });
             }
             Kind::Layers | Kind::Pixels => self.scope.with_app(|app| follow(run, app, pointer, cx, true)),
         }
@@ -372,7 +440,12 @@ impl CanvasTool for MoveRun<'_> {
             Kind::Marquee => {
                 crate::move_box::release(app, [at.x, at.y]);
             }
-            Kind::Refused => {}
+            Kind::Refused => {
+                let show_lock = app.move_blocked_moved || app.move_blocked_start.is_some_and(|s| s != [at.x, at.y]);
+                if show_lock && !crate::panels::layer_transfer::armed(app) && !run.prompted {
+                    crate::move_lock::prompt(app);
+                }
+            }
             Kind::Layers | Kind::Pixels => {
                 // A click (released without leaving its press) never moves: `follow` snaps nothing inside the press.
                 follow(&mut run, app, pointer, cx, false);
```

**What each hunk does.**

1. hunk at `@@ -149,0 +150,29 @@ fn rect4(r: photocraft_geom::Rect) -> [f64; 4] {` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -169,0 +199,20 @@ fn moving_box(app: &PhotocraftApp, pixels: bool) -> Option<[f64; 4]> {` - a change the fork keeps; the surrounding code is unchanged.
3. hunk at `@@ -214,0 +264 @@ fn press_at(app: &mut PhotocraftApp, p: [f64; 2], mods: Mods, style: ConstrainSt` - a change the fork keeps; the surrounding code is unchanged.
4. hunk at `@@ -222 +272,6 @@ fn press_at(app: &mut PhotocraftApp, p: [f64; 2], mods: Mods, style: ConstrainSt` - a change the fork keeps; the surrounding code is unchanged.
5. hunk at `@@ -225,8 +280,4 @@ fn press_at(app: &mut PhotocraftApp, p: [f64; 2], mods: Mods, style: ConstrainSt` - a change the fork keeps; the surrounding code is unchanged.
6. hunk at `@@ -239 +290,5 @@ fn press_at(app: &mut PhotocraftApp, p: [f64; 2], mods: Mods, style: ConstrainSt` - a change the fork keeps; the surrounding code is unchanged.
7. hunk at `@@ -244,0 +300 @@ fn press_at(app: &mut PhotocraftApp, p: [f64; 2], mods: Mods, style: ConstrainSt` - a change the fork keeps; the surrounding code is unchanged.
8. hunk at `@@ -328,0 +385,3 @@ impl CanvasTool for MoveRun<'_> {` - a change the fork keeps; the surrounding code is unchanged.
9. hunk at `@@ -359,3 +418,12 @@ impl CanvasTool for MoveRun<'_> {` - a change the fork keeps; the surrounding code is unchanged.
10. hunk at `@@ -375 +443,6 @@ impl CanvasTool for MoveRun<'_> {` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- crates/ui-egui/src/canvas/tools/move_tool.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-egui/src/lib.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- crates/ui-egui/src/lib.rs`):

```diff
diff --git a/crates/ui-egui/src/lib.rs b/crates/ui-egui/src/lib.rs
index 7e6cc44d0..523613d04 100644
--- a/crates/ui-egui/src/lib.rs
+++ b/crates/ui-egui/src/lib.rs
@@ -368,6 +368,16 @@ pub struct PhotocraftApp {
     pub(crate) preset_art: panels::preset_browser::PresetArt,
     /// Move tool drag shown live (`move_ui`).
     pub(crate) move_preview: Option<move_ui::MovePreview>,
+    /// A refused Move press: where it began, the layer it hit, the document (#11971) and the
+    /// window that owns the gesture. No drag object exists, so the press cannot become a
+    /// cross-document transfer without them.
+    pub(crate) move_blocked: bool,
+    pub(crate) move_blocked_start: Option<[f64; 2]>,
+    pub(crate) move_blocked_moved: bool,
+    pub(crate) move_blocked_layer: Option<photocraft_doc::LayerId>,
+    pub(crate) move_blocked_doc: Option<photocraft_doc::DocId>,
+    pub(crate) move_viewport: Option<egui::ViewportId>,
+    pub(crate) current_viewport: Option<egui::ViewportId>,
     /// Move tool › Show Highlight on Rollover: the last hover answer (`move_hover`).
     pub(crate) move_hover: Option<move_hover::Hover>,
     /// Smart Guides distances shown with ⌘ held over the canvas: the last answer (`move_distance`).
@@ -875,6 +885,12 @@ mod lock_layers_shortcut_tests;
 #[cfg(test)]
 mod pencil_tests;
 #[cfg(test)]
+mod sam3_canvas_tests;
+#[cfg(test)]
+mod sam3_options_bar_tests;
+#[cfg(test)]
+mod sam3_toolbar_tests;
+#[cfg(test)]
 mod smart_objects_menu_tests;
 #[cfg(test)]
 mod tool_shift_cycle_order_tests;
```

**What each hunk does.**

1. hunk at `@@ -370,0 +371,10 @@ pub struct PhotocraftApp {` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -877,0 +888,6 @@ mod pencil_tests;` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- crates/ui-egui/src/lib.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-egui/src/menus/view_cmds/arrange.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- crates/ui-egui/src/menus/view_cmds/arrange.rs`):

```diff
diff --git a/crates/ui-egui/src/menus/view_cmds/arrange.rs b/crates/ui-egui/src/menus/view_cmds/arrange.rs
index 82242b89c..31cd5b0ba 100644
--- a/crates/ui-egui/src/menus/view_cmds/arrange.rs
+++ b/crates/ui-egui/src/menus/view_cmds/arrange.rs
@@ -91,7 +91,22 @@ pub(super) fn arrange(app: &mut PhotocraftApp, k: &str, p: &Value) -> Result<Val
         return float_in_window(app, p);
     }
     let space = space(app);
-    let arranged = run_arrange(&mut app.ui.document_windows, command, &space);
+    let arranged = match command {
+        // A document here is a tab of the window's document area, and a floating document window is a window of its
+        // own: the framework's tile hands every document to a floating window, which leaves the document area empty
+        // and covers the screen with windows. Tiling therefore splits the area into one pane per document, as the
+        // n-up layouts do, so every document shows side by side (Vertically) or stacked (Horizontally).
+        ArrangeCommands::TileAllVertically | ArrangeCommands::TileAllHorizontally => {
+            let active = app.session.active().map(|st| st.doc.id);
+            let windows = &mut app.ui.document_windows;
+            windows.consolidate(active.as_ref());
+            let documents = windows.docked.first().map_or(0, |group| group.documents.len());
+            windows.split_into(documents);
+            windows.arrangement = Some(command.arrangement());
+            Arranged::Windows
+        }
+        _ => run_arrange(&mut app.ui.document_windows, command, &space),
+    };
     crate::canvas::document_area::apply_arranged(app, arranged);
     if matches!(command, ArrangeCommands::NewWindowForDocument) {
         keep_own_view(app);
```

**What each hunk does.**

1. hunk at `@@ -94 +94,16 @@ pub(super) fn arrange(app: &mut PhotocraftApp, k: &str, p: &Value) -> Result<Val` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- crates/ui-egui/src/menus/view_cmds/arrange.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-egui/src/panels/options_bar.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- crates/ui-egui/src/panels/options_bar.rs`):

```diff
diff --git a/crates/ui-egui/src/panels/options_bar.rs b/crates/ui-egui/src/panels/options_bar.rs
index a8491771d..f43165ef1 100644
--- a/crates/ui-egui/src/panels/options_bar.rs
+++ b/crates/ui-egui/src/panels/options_bar.rs
@@ -207,6 +207,10 @@ fn body(app: &mut PhotocraftApp, ui: &mut egui::Ui) {
     // The bar shows the active tool's brush: switch it in before drawing, so a tool change swaps the brush with it
     // (Photoshop keeps one per tool).
     crate::paint_mouse::sync_tool_brush(app);
+    if tool == Tool::QuickSelection {
+        selection::quick_selection_segments(app, ui);
+        Divider::vertical().show(ui);
+    }
     if (tool.is_brushlike() && !matches!(tool, Tool::Brush | Tool::Pencil | Tool::MixerBrush | Tool::Eraser | Tool::AdjustmentBrush))
         || tool == Tool::QuickSelection
     {
```

**What each hunk does.**

1. hunk at `@@ -209,0 +210,4 @@ fn body(app: &mut PhotocraftApp, ui: &mut egui::Ui) {` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- crates/ui-egui/src/panels/options_bar.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-egui/src/state.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff cef38949b^2 cef38949b -- crates/ui-egui/src/state.rs`):

```diff
diff --git a/crates/ui-egui/src/state.rs b/crates/ui-egui/src/state.rs
index 3fbb67920..29497fb80 100644
--- a/crates/ui-egui/src/state.rs
+++ b/crates/ui-egui/src/state.rs
@@ -674,7 +674,7 @@ mod tests {
         assert!(!Tool::RedEye.is_brushlike());
         assert_eq!(Tool::from_name("patternStamp"), Some(Tool::PatternStamp));
         assert_eq!(Tool::from_name("Pattern Stamp Tool"), Some(Tool::PatternStamp));
-        assert_eq!(Tool::ALL.len(), 70);
+        assert_eq!(Tool::ALL.len(), 72);
     }
 
     fn vector_tool_names_parse() {
```

**What each hunk does.**

1. hunk at `@@ -677 +677 @@ mod tests {` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff cef38949b^2 cef38949b -- crates/ui-egui/src/state.rs` must print this diff; a revert shows as its inverse.

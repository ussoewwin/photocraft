# The framework's kept code (craft-libs)

This round `craft-libs` took `upstream/main` `c7c5e27ae`'s parent side into merge `c7c5e27ae` (the fork's `075cfdc29` and upstream's `1abc877a4`), then repaired what the new framework APIs broke in commit `c3216f029`. Two files conflicted (`crates/print/src/lib.rs`, `crates/ui-contract/src/primitives/text_input.rs`); both take upstream's side, because upstream removed the re-export at layer 2 and rewrote the printer listing around a `Clock`.

## Files the merge keeps

### `Cargo.lock`

**Role.** the resolved lock file the merge regenerates; its entries follow the pins in `Cargo.toml`.

**The diff, verbatim** (`git diff c7c5e27ae^2 c7c5e27ae -- Cargo.lock`):

```diff
diff --git a/Cargo.lock b/Cargo.lock
index 07c3fd7ab..2485c907b 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -1423,9 +1423,9 @@ dependencies = [
 
 [[package]]
 name = "clap_lex"
-version = "1.1.1"
+version = "1.1.2"
 source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "1c133bc6a41be0d194c306b5506d15e6feeea7b1d6604bd3f8310dfb2ca96486"
+checksum = "e0921b3876b3a1df8a1c9f912e7f94342458022c2e84288015893d83c4d62a79"
 
 [[package]]
 name = "clipboard-win"
```

**What each hunk does.**

1. hunk at `@@ -1426 +1426 @@ name = "clap_lex"` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -1428 +1428 @@ source = "registry+https://github.com/rust-lang/crates.io-index"` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae^2 c7c5e27ae -- Cargo.lock` must print this diff; a revert shows as its inverse.

### `crates/automation/tests/it/control.rs`

**Role.** a trial file the fork keeps alongside the code it covers.

**The diff, verbatim** (`git diff c7c5e27ae^2 c7c5e27ae -- crates/automation/tests/it/control.rs`):

```diff
diff --git a/crates/automation/tests/it/control.rs b/crates/automation/tests/it/control.rs
index 6e1dc700f..80676816a 100644
--- a/crates/automation/tests/it/control.rs
+++ b/crates/automation/tests/it/control.rs
@@ -243,7 +243,13 @@ fn a_browser_post_never_reaches_the_app() {
     stream.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
     let mut reader = BufReader::new(stream.try_clone().expect("cloned"));
     let body = format!("{}\n{}\n", json!({"id": 1, "method": "auth", "params": {"token": TOKEN}}), json!({"id": 2, "method": "test.ping"}));
-    write!(stream, "POST / HTTP/1.1\r\n").expect("written");
+    // The whole head in one write, blank line last: a host's HTTP inspection (ESET's filter driver on the
+    // machine this was measured on) holds an incomplete request head and never passes it on - a bare request
+    // line arrived after 0 bytes in 10 seconds, the same line with the blank line after it in 13 ms. The head
+    // is what a browser sends, so the trial tests a valid POST; what it asserts is unchanged: the refusal
+    // answers the request line, and the body below, sent afterwards, is never dispatched.
+    let head = format!("POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n", body.len());
+    write!(stream, "{head}").expect("written");
     let refused = read_json(&mut reader).expect("a reply to the request line");
     assert_eq!(refused["ok"], false, "{refused}");
     assert_eq!(refused["error"], "authentication required", "{refused}");
```

**What each hunk does.**

1. hunk at `@@ -246 +246,7 @@ fn a_browser_post_never_reaches_the_app() {` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae^2 c7c5e27ae -- crates/automation/tests/it/control.rs` must print this diff; a revert shows as its inverse.

### `crates/print/src/lib.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff c7c5e27ae^2 c7c5e27ae -- crates/print/src/lib.rs`):

```diff
diff --git a/crates/print/src/lib.rs b/crates/print/src/lib.rs
index 52ab060cb..89eaab664 100644
--- a/crates/print/src/lib.rs
+++ b/crates/print/src/lib.rs
@@ -647,6 +647,19 @@ fn printers_via(
     available_limit: std::time::Duration,
     clock: &Clock<'_>,
 ) -> Vec<Printer> {
+    printers_via_checked(queues, queues_limit, available, available_limit, clock).unwrap_or_default()
+}
+
+/// [`printers_via`], keeping a listing that could not be asked as `None`: a spooler that did not
+/// answer is not a system without printers, and the callers that must not confuse the two read it.
+#[cfg(all(unix, not(target_arch = "wasm32")))]
+fn printers_via_checked(
+    queues: &mut std::process::Command,
+    queues_limit: std::time::Duration,
+    available: &mut std::process::Command,
+    available_limit: std::time::Duration,
+    clock: &Clock<'_>,
+) -> Option<Vec<Printer>> {
     // Exits 1 with only driverless printers ("No destinations added"); `-e` still finds them, so
     // the exit status isn't checked.
     let queues = match output_within(queues, queues_limit, clock) {
@@ -654,11 +667,11 @@ fn printers_via(
         Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
             // A Flatpak needs lpstat/lp bundled plus the CUPS socket and Avahi (see README).
             log::warn!("no printers: lpstat could not run ({e}); install the CUPS client tools");
-            return Vec::new();
+            return None;
         }
         Err(e) => {
             log::warn!("no printers: the CUPS scheduler did not list its queues ({e}); is cupsd running and answering?");
-            return Vec::new();
+            return None;
         }
     };
     // A spooler without `-e`, or one whose discovery doesn't answer in time, only loses the
@@ -670,7 +683,14 @@ fn printers_via(
             None
         }
     };
-    printers_parsed(&queues, available.as_deref())
+    Some(printers_parsed(&queues, available.as_deref()))
+}
+
+/// [`printers`] keeping a failed listing as `None`, for a caller that must not read a failure as an
+/// empty system.
+#[cfg(all(unix, not(target_arch = "wasm32")))]
+fn printers_checked() -> Option<Vec<Printer>> {
+    printers_via_checked(&mut lpstat_command(), QUEUES_LIMIT, &mut lpstat_e_command(), DISCOVERY_LIMIT, &Clock::REAL)
 }
 
 /// The queue's current choices from `lpoptions -p NAME -l`, run like the `lpstat` commands: its
@@ -705,31 +725,42 @@ impl Clock<'static> {
 fn output_within(command: &mut std::process::Command, limit: std::time::Duration, clock: &Clock<'_>) -> std::io::Result<Vec<u8>> {
     use std::io::Read as _;
     use std::process::Stdio;
-    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
+    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
     let stop = |child: &mut std::process::Child| {
         let _ = child.kill();
         let _ = child.wait();
     };
-    let Some(mut stdout) = child.stdout.take() else {
+    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
         stop(&mut child);
         return Err(std::io::Error::other("the command's output could not be read"));
     };
-    // Read on a thread of its own, so a full pipe never holds the command while the deadline is
-    // kept here. Past the cap the rest is drained and dropped, so the command still finishes.
-    // The output comes back over a channel rather than through `join`: a process the command
-    // started can keep the pipe open after the command itself has exited or been killed, and the
-    // wait for the output must end at the deadline too. Such a reader is left to finish on its
-    // own when that process closes the pipe.
+    // Each pipe is read on a thread of its own, so neither a full pipe holds the command while the
+    // deadline is kept here. Past the cap the rest is drained and dropped, so the command finishes.
+    // The output comes back over channels rather than through `join`: a process the command started
+    // can keep a pipe open after the command itself has exited or been killed, and the wait for the
+    // output must end at the deadline too. Such a reader is left to finish on its own when that
+    // process closes its pipe.
     let (tx, rx) = std::sync::mpsc::channel();
-    let reader = std::thread::Builder::new().name("command output".into()).spawn(move || {
+    let out_reader = std::thread::Builder::new().name("command output".into()).spawn(move || {
         let mut out = Vec::new();
-        let read = (&mut stdout).take(OUTPUT_CAP).read_to_end(&mut out);
-        let _ = std::io::copy(&mut stdout, &mut std::io::sink());
+        let mut pipe = stdout;
+        let read = (&mut pipe).take(OUTPUT_CAP).read_to_end(&mut out);
+        let _ = std::io::copy(&mut pipe, &mut std::io::sink());
         let _ = tx.send(read.map(|_| out));
     });
-    if let Err(e) = reader {
-        stop(&mut child);
-        return Err(e);
+    let (etx, erx) = std::sync::mpsc::channel();
+    let err_reader = std::thread::Builder::new().name("command errors".into()).spawn(move || {
+        let mut err = Vec::new();
+        let mut pipe = stderr;
+        let read = (&mut pipe).take(OUTPUT_CAP).read_to_end(&mut err);
+        let _ = std::io::copy(&mut pipe, &mut std::io::sink());
+        let _ = etx.send(read.map(|_| err));
+    });
+    for reader in [out_reader, err_reader] {
+        if let Err(e) = reader {
+            stop(&mut child);
+            return Err(e);
+        }
     }
     let timed_out = || std::io::Error::new(std::io::ErrorKind::TimedOut, format!("the command did not answer within {limit:?}"));
     let deadline = (clock.now)() + limit;
@@ -773,6 +804,24 @@ pub fn printer_queues() -> Vec<Printer> {
     }
 }
 
+/// The queues as [`printer_queues`] lists them, or `None` when the platform could not list them: a
+/// failed listing is not an empty list, and the print dialog keeps the remembered printer when the
+/// listing failed.
+pub(crate) fn printer_queues_checked() -> Option<Vec<Printer>> {
+    #[cfg(windows)]
+    {
+        windows::printer_queues_checked()
+    }
+    #[cfg(all(unix, not(target_arch = "wasm32")))]
+    {
+        printers_checked()
+    }
+    #[cfg(not(any(windows, all(unix, not(target_arch = "wasm32")))))]
+    {
+        None
+    }
+}
+
 /// Whether `printer`'s driver takes two-sided settings, read for that one printer: the answer
 /// [`printers`] gives for it, without asking every other driver too. On Windows that is its
 /// PrintCapabilities; `None` when they can't be read or no queue has that name. Elsewhere `None`,
```

**What each hunk does.**

1. hunk at `@@ -649,0 +650,13 @@ fn printers_via(` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -657 +670 @@ fn printers_via(` - a change the fork keeps; the surrounding code is unchanged.
3. hunk at `@@ -661 +674 @@ fn printers_via(` - a change the fork keeps; the surrounding code is unchanged.
4. hunk at `@@ -673 +686,8 @@ fn printers_via(` - a change the fork keeps; the surrounding code is unchanged.
5. hunk at `@@ -708 +728 @@ fn output_within(command: &mut std::process::Command, limit: std::time::Duration` - a change the fork keeps; the surrounding code is unchanged.
6. hunk at `@@ -713 +733 @@ fn output_within(command: &mut std::process::Command, limit: std::time::Duration` - a change the fork keeps; the surrounding code is unchanged.
7. hunk at `@@ -717,6 +737,6 @@ fn output_within(command: &mut std::process::Command, limit: std::time::Duration` - a change the fork keeps; the surrounding code is unchanged.
8. hunk at `@@ -724 +744 @@ fn output_within(command: &mut std::process::Command, limit: std::time::Duration` - a change the fork keeps; the surrounding code is unchanged.
9. hunk at `@@ -726,2 +746,3 @@ fn output_within(command: &mut std::process::Command, limit: std::time::Duration` - a change the fork keeps; the surrounding code is unchanged.
10. hunk at `@@ -730,3 +751,13 @@ fn output_within(command: &mut std::process::Command, limit: std::time::Duration` - a change the fork keeps; the surrounding code is unchanged.
11. hunk at `@@ -775,0 +807,18 @@ pub fn printer_queues() -> Vec<Printer> {` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae^2 c7c5e27ae -- crates/print/src/lib.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-contract/src/primitives/mod.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/primitives/mod.rs`):

```diff
diff --git a/crates/ui-contract/src/primitives/mod.rs b/crates/ui-contract/src/primitives/mod.rs
index 07651d967..84ae2668d 100644
--- a/crates/ui-contract/src/primitives/mod.rs
+++ b/crates/ui-contract/src/primitives/mod.rs
@@ -2,7 +2,6 @@
 
 mod auto_scroll_mark;
 pub mod backdrop;
-mod color_ranges;
 mod content;
 mod draw;
 mod face;
@@ -36,7 +35,7 @@ pub mod textures;
 mod tool;
 
 pub use auto_scroll_mark::AutoScrollMark;
-pub use color_ranges::{COLORED_TEXT_LIMIT, ColorRange, ColorRanges, RangeInk};
+pub use crate::runtime::egui::text_ink::{COLORED_TEXT_LIMIT, ColorRange, ColorRanges, RangeInk};
 pub use content::{ContentPainterCx, DocRun, DocText, FaceRun};
 pub use draw::{Dashes, DataStrokeWidth, DataWidth, Draw, PaintShape, StrokeColor, StrokePlace, StrokeWidth, WellFill};
 pub use face::FacePaint;
```

**What each hunk does.**

1. hunk at `@@ -5 +4,0 @@ pub mod backdrop;` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -39 +38 @@ pub use auto_scroll_mark::AutoScrollMark;` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/primitives/mod.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-contract/src/runtime/egui/response.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/runtime/egui/response.rs`):

```diff
diff --git a/crates/ui-contract/src/runtime/egui/response.rs b/crates/ui-contract/src/runtime/egui/response.rs
index 707bf63e2..2379560e6 100644
--- a/crates/ui-contract/src/runtime/egui/response.rs
+++ b/crates/ui-contract/src/runtime/egui/response.rs
@@ -39,7 +39,12 @@ pub(crate) fn widget(ui: &Ui, id: Id, rect: Rect, sense: Sense) -> Response {
     let rect = if rect.any_nan() { Rect::NOTHING } else { rect };
     let ctx = ui.ctx();
     let held = ctx.memory(|memory| memory.has_focus(id));
-    let response = ui.interact(rect, id, to_egui(sense));
+    // Enter activates the focused widget; Space does not. egui makes Space the keyboard's activation of
+    // whatever widget holds the focus, and it drops that focus as it does, so a canvas's Hand key would press
+    // a toolbar button or a panel row that was clicked last instead of taking the key — and only sometimes,
+    // depending on what was clicked before. Enter keeps every control reachable from the keyboard.
+    let options = egui::InteractOptions { activate_on_space: false, ..Default::default() };
+    let response = ui.interact_opt(rect, id, to_egui(sense), options);
     if sense.contains(Sense::FOCUS) && !ui.is_enabled() {
         ctx.memory_mut(|memory| {
             memory.interested_in_focus(id, ui.layer_id());
```

**What each hunk does.**

1. hunk at `@@ -42 +42,6 @@ pub(crate) fn widget(ui: &Ui, id: Id, rect: Rect, sense: Sense) -> Response {` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/runtime/egui/response.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-contract/src/runtime/egui/text_edit.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/runtime/egui/text_edit.rs`):

```diff
diff --git a/crates/ui-contract/src/runtime/egui/text_edit.rs b/crates/ui-contract/src/runtime/egui/text_edit.rs
index f64ccd547..481e07db4 100644
--- a/crates/ui-contract/src/runtime/egui/text_edit.rs
+++ b/crates/ui-contract/src/runtime/egui/text_edit.rs
@@ -1,6 +1,6 @@
 //! Building `TextEdit` and its state: the one caller of egui's text editing.
 
-use crate::primitives::{COLORED_TEXT_LIMIT, ColorRange, ColorRanges, RangeInk};
+use crate::runtime::egui::text_ink::{COLORED_TEXT_LIMIT, ColorRange, ColorRanges, RangeInk};
 use crate::runtime::env::Env;
 use craft_theme::TypeRole;
 use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
```

**What each hunk does.**

1. hunk at `@@ -3 +3 @@` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/runtime/egui/text_edit.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-contract/src/runtime/keys.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/runtime/keys.rs`):

```diff
diff --git a/crates/ui-contract/src/runtime/keys.rs b/crates/ui-contract/src/runtime/keys.rs
index c4a14badd..1f165a3d8 100644
--- a/crates/ui-contract/src/runtime/keys.rs
+++ b/crates/ui-contract/src/runtime/keys.rs
@@ -209,6 +209,11 @@ struct Batch {
     tabs: Vec<TabPress>,
     /// A lone Alt in a field that holds drafts was refused: the input hook calls `frame::refuse`.
     refused: bool,
+    /// A bare Space release of the pass: it ends a held Space activation (`route::space_held`).
+    space_released: bool,
+    /// A Space release the pass skipped because its press had not come yet: the hook reads it once, so it waits for
+    /// a press in a later pass (`route::space_held`).
+    space_release_pending: bool,
     /// The place of the event the strip reads now among the events the IME engine left in the frame's input: the
     /// engine places its edits by the same count (`ime::take_placed`), so an editor part reads the two in the order
     /// they arrived.
```

**What each hunk does.**

1. hunk at `@@ -211,0 +212,5 @@ struct Batch {` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/runtime/keys.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-contract/src/runtime/keys/input.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/runtime/keys/input.rs`):

```diff
diff --git a/crates/ui-contract/src/runtime/keys/input.rs b/crates/ui-contract/src/runtime/keys/input.rs
index 87b961533..c2eaca60b 100644
--- a/crates/ui-contract/src/runtime/keys/input.rs
+++ b/crates/ui-contract/src/runtime/keys/input.rs
@@ -128,9 +128,20 @@ impl Strip<'_> {
     ///
     /// `consumed` holds the keys whose press the strip took and whose release has not come yet: the release goes
     /// with the press, in this pass or a later one. `down` holds the keys down before the event; a press of a key
-    /// already down is a repeat, as egui reads it, whatever the platform said.
+    /// already down is a repeat, as egui reads it, whatever the platform said. `at` is the event's arrival time (`Arrival::at`).
     fn event(&self, batch: &mut Batch, alt: &mut AltTrack, consumed: &mut Vec<Key>, down: &[Key], event: KeyEvent, arrival: Arrival) -> bool {
         let at = arrival.at;
+        // A Space release ends a Space activation the focused stop held (`route::space_held`); the canvas's
+        // Space keeps its release, since that release ends its command. It waits for a press when the release comes in
+        // the pass before it, since the hook reads this pass's keys once. The modifiers down at the release do not
+        // matter: the press is what had to be bare, and a Shift pressed before the key came up must not leave the hold
+        // behind to fire on a later, unrelated Space.
+        if let KeyEvent::Release { input } = &event {
+            let key = input.physical.or(input.typed);
+            if key == Some(Key::Space) && !self.canvas_space {
+                batch.space_release_pending = true;
+            }
+        }
         if matches!(event, KeyEvent::Clip { .. }) {
             // A clipboard event stands for its chord's press, which types nothing.
             batch.last_press = None;
@@ -185,6 +196,7 @@ impl Strip<'_> {
                     consumed.swap_remove(at);
                     return false;
                 }
+
                 batch.shortcuts.push(Shortcut { input, phase: FirePhase::Release, press: None, canvas: false, at, place: batch.place });
                 true
             }
@@ -523,6 +535,8 @@ impl Strip<'_> {
     /// component runs, so the press and every event after it wait for the next frame (`HeldInput`): the component
     /// reads what came before the move, and the move and what follows it apply in the order they arrived.
     fn ends_pass(&self, batch: &Batch, event: &KeyEvent) -> bool {
+        // A Space press is not deferred for its release: the press holds the stop and the pass with the release
+        // activates it (`route::space_held`), so deferring the pair made it wait on every pass instead.
         let KeyEvent::Press { key, input, .. } = event else { return false };
         let typed =
             !batch.texts.is_empty() || !batch.presses.is_empty() || !batch.clips.is_empty() || !batch.claimed.is_empty() || !batch.escapes.is_empty();
@@ -686,6 +700,17 @@ pub(crate) fn input_hook(ctx: &Context, input: &RawInput, events: &mut Vec<Arriv
     let repeats = Env::root_for(ctx, viewport).is_some_and(|env| env.shortcuts_repeat);
     let tab_in_egui = record.tab_in_egui || focus::tab_has_no_stop(ctx, viewport);
     let (batch, visible, later) = with(ctx, viewport, |stage| {
+        // The pass's bare Space release, read from the input itself: a press the one-press rule or an input sweep held
+        // back must still hand its release to the stop it pressed (`route::space_held`).
+        let space_releases = events
+            .iter()
+            .filter(|arrived| {
+                matches!(&raw_input::key_event(&arrived.event, os, latin, stage.alt.last.unwrap_or(Mods::NONE)), KeyEvent::Release { input }
+                if input.physical.or(input.typed) == Some(Key::Space))
+            })
+            .count()
+            > 0;
+
         let claims = stage_claims(&record, target_canvas.as_ref(), stage);
         let edits = |command| !record.host && keys.is_some_and(|keys| keys.edits.contains(command));
         stage.layout.set_latin(input.keyboard_layout_is_latin);
@@ -716,7 +741,10 @@ pub(crate) fn input_hook(ctx: &Context, input: &RawInput, events: &mut Vec<Arriv
             bound: &bound,
             repeats,
         };
-        let mut batch = Batch::default();
+        let mut batch = Batch {
+            space_release_pending: space_releases && !hole.as_ref().is_some_and(|hole| hole.space || hole.space_pressed),
+            ..Batch::default()
+        };
         let mut visible = None;
         let mut later = Vec::new();
         let mut released = false;
@@ -741,6 +769,8 @@ pub(crate) fn input_hook(ctx: &Context, input: &RawInput, events: &mut Vec<Arriv
                 released && matches!(&read, KeyEvent::Press { key, input, .. } if matches!(strip.use_of(*key, input), PressUse::Escape));
             if !later.is_empty() || escape_after_release || strip.ends_pass(&batch, &read) {
                 later.push(arrived.clone());
+                // A held press does not take this pass's Space release with it: the stop it was pressed on activates
+                // now, and the press waits for the pass after.
                 return false;
             }
             released |= matches!(arrived.event, egui::Event::PointerButton { pressed: false, .. });
```

**What each hunk does.**

1. hunk at `@@ -131 +131 @@ impl Strip<'_> {` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -133,0 +134,11 @@ impl Strip<'_> {` - a change the fork keeps; the surrounding code is unchanged.
3. hunk at `@@ -187,0 +199 @@ impl Strip<'_> {` - a change the fork keeps; the surrounding code is unchanged.
4. hunk at `@@ -525,0 +538,2 @@ impl Strip<'_> {` - a change the fork keeps; the surrounding code is unchanged.
5. hunk at `@@ -688,0 +703,11 @@ pub(crate) fn input_hook(ctx: &Context, input: &RawInput, events: &mut Vec<Arriv` - a change the fork keeps; the surrounding code is unchanged.
6. hunk at `@@ -719 +744,4 @@ pub(crate) fn input_hook(ctx: &Context, input: &RawInput, events: &mut Vec<Arriv` - a change the fork keeps; the surrounding code is unchanged.
7. hunk at `@@ -743,0 +772,2 @@ pub(crate) fn input_hook(ctx: &Context, input: &RawInput, events: &mut Vec<Arriv` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/runtime/keys/input.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-contract/src/runtime/keys/route.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/runtime/keys/route.rs`):

```diff
diff --git a/crates/ui-contract/src/runtime/keys/route.rs b/crates/ui-contract/src/runtime/keys/route.rs
index ef45f9095..030b86103 100644
--- a/crates/ui-contract/src/runtime/keys/route.rs
+++ b/crates/ui-contract/src/runtime/keys/route.rs
@@ -19,6 +19,19 @@ use std::sync::Arc;
 /// The begin hook's intents: the pass's key events, AccessKit requests and claimed chords, routed to the
 /// focused component (or to the component that owns a requested node). Returns how the pass's Escapes split
 /// between the captured press and the components.
+/// A held Space: a pass with neither a release nor a pending one clears the hold (a Space pressed in an earlier pass
+/// is still down), and the pass that brings the release activates the stop that was pressed - as a mouse release
+/// clicks, and even when the focus has moved since, since the held stop's member and root are what the release has.
+fn space_release(ctx: &Context, batch: &Batch, routed: &mut HashMap<Option<Id>, Routed>, activated: &mut IdMap<Id>) {
+    if !batch.space_release_pending && !batch.space_released {
+        return;
+    }
+    if let Some(held) = space_held::held(ctx) {
+        space_held::clear(ctx);
+        route_activate(ctx, &held.record(), routed, activated);
+    }
+}
+
 pub(crate) fn begin(ctx: &Context, press_captured: bool) -> EscapeRouting {
     let os = crate::runtime::windows::os_of(ctx);
     let target = focus::focused_rec(ctx);
@@ -95,6 +108,10 @@ pub(crate) fn begin(ctx: &Context, press_captured: bool) -> EscapeRouting {
         .map(|(at, _)| at)
         .chain(batch.presses.iter().filter(|press| held_press(press)).filter_map(|press| press.text))
         .collect();
+    // The release ends a Space hold whatever holds the focus, and with no stop focused at all: the stop
+    // that took the press is the one the release activates, and leaving the hold behind would let a later,
+    // unrelated Space release activate it.
+    space_release(ctx, &batch, &mut routed, &mut activated);
     if let Some(rec) = &target {
         for (press, taken) in batch.presses.iter().zip(&mut consumed).filter(|(press, _)| !press.canvas) {
             *taken = if let Some(id) = hover_delete.filter(|id| Some(*id) != target.as_ref().map(|rec| rec.stop.id))
@@ -846,6 +863,8 @@ enum PressRoute {
     Move(NavMove, MoveMods),
     /// The stop's activation.
     Activate,
+    /// The press of Space on a stop that activates on it: the release is the activation.
+    Space,
     /// A close of the dropdown layer whose opener has the focus.
     Close(Id),
     /// An intent of the stop.
@@ -905,7 +924,13 @@ fn press_route(ctx: &Context, os: Os, rec: &StopRec, press: &Press, driven: Opti
         // app's.
         None if press.key == Key::Enter && stop.keys.activate.enter() && (plain || !commands::binds_scoped(ctx, &chord)) => PressRoute::Activate,
         None if press.key == Key::Enter && !press.mods.cmd && !press.mods.ctrl => PressRoute::Intent(Intent::Submit),
-        None if press.key == Key::Space && plain && stop.keys.activate.space() => PressRoute::Activate,
+        // Space activates only a stop that asks for it (a button, a rail tool, a member of a roving group): the
+        // release activates, as a mouse release does, and the press alone does nothing. `apply_press` holds the
+        // button down for the frames between. Every other stop leaves Space to the app, where it is the canvas's Hand
+        // key.
+        // Space activates a stop that asks for it, as a button does, whether it names Space there
+        // (`space_activates`) or among its activation keys (`ActivateKeys::Space`/`Both`).
+        None if press.key == Key::Space && plain && (stop.keys.space_activates || stop.keys.activate.space()) => PressRoute::Space,
         None if press.key == Key::Tab && plain && stop.keys.keep == focus::KeepKeys::Tab => PressRoute::Intent(Intent::Tab),
         // A document canvas's editor reads Shift+Tab itself (a word processor's outdent, the previous slot of an
         // equation). No other stop that keeps Tab gets it as an intent.
@@ -956,7 +981,19 @@ fn apply_press(
                 push(routed, id, Intent::Move(mv, mods), horizontal);
             }
         }
-        PressRoute::Activate => route_activate(ctx, rec, routed, activated),
+        PressRoute::Activate => {
+            space_held::clear(ctx);
+            route_activate(ctx, rec, routed, activated);
+        }
+        // The Space key activates on its release, as a click does: the press holds the stop, and the pass that brings
+        // the release activates it once (`space_release`), even when the focus moved in between.
+        // An auto-repeat keeps the hold it found: the stop that took the press is the one the release
+        // activates, so a repeat must neither create a hold nor replace one with a stop focused since.
+        PressRoute::Space => {
+            if !press.repeat {
+                space_held::hold(ctx, &rec.stop);
+            }
+        }
         PressRoute::Close(layer) => overlay::request_close(ctx, layer, overlay::CloseReason::Requested),
         PressRoute::Intent(intent) => push(routed, id, intent, false),
         PressRoute::Nudge(nudge) => routed.entry(id).or_default().nudge = Some(nudge),
@@ -964,6 +1001,56 @@ fn apply_press(
     Taken::Yes
 }
 
+/// The stop whose Space is down: the press takes nothing, and the pass that brings the release activates the stop,
+/// which is what a mouse release does. A button that pressed its widget down here would stay pressed forever when the
+/// key up came before that widget was drawn.
+mod space_held {
+    use crate::runtime::egui::memory;
+    use crate::runtime::focus::{Stop, StopRec};
+    use egui::{Context, Id};
+
+    /// The stop a Space is down on. The runtime keeps it rather than that pass's record: the release may come with
+    /// another stop focused, and the activation belongs to the one that was pressed.
+    #[derive(Clone, Debug)]
+    pub(super) struct Held {
+        pub(super) id: Id,
+        pub(super) root: Id,
+        pub(super) group: Option<Id>,
+    }
+
+    /// The key of the hold in the context's memory: one per context, so two fixtures never share a hold.
+    fn key(ctx: &Context) -> Id {
+        memory::unique(("craft_ui.keys.space_held", ctx.viewport_id()))
+    }
+
+    /// The stop whose Space was released this pass.
+    pub(super) fn held(ctx: &Context) -> Option<Held> {
+        memory::peek_clone(ctx, key(ctx))
+    }
+
+    /// Holds `stop` until its Space release arrives: the press activates nothing on its own.
+    pub(super) fn hold(ctx: &Context, stop: &Stop) {
+        let held = Held { id: stop.id, root: stop.root, group: stop.group };
+        memory::put(ctx, key(ctx), held);
+    }
+
+    /// The pass is over: the stop is no longer the one being activated.
+    pub(super) fn clear(ctx: &Context) {
+        memory::take::<Held>(ctx, key(ctx));
+    }
+
+    impl Held {
+        /// The stop the release activates, as a record of its own: the release may come with nothing focused or with
+        /// another stop focused.
+        pub(super) fn record(&self) -> StopRec {
+            let mut stop = Stop::new(self.id, crate::runtime::focus::KeyUse::of(craft_behavior::Input::Pointer));
+            stop.root = self.root;
+            stop.group = self.group;
+            StopRec { stop, scope: None, group_position: false }
+        }
+    }
+}
+
 /// `Activate` of a group member goes to the group's root, which reads `activated_member`. A child or part of a
 /// collection row activates itself.
 fn route_activate(ctx: &Context, rec: &StopRec, routed: &mut HashMap<Option<Id>, Routed>, activated: &mut IdMap<Id>) {
```

**What each hunk does.**

1. hunk at `@@ -21,0 +22,13 @@ use std::sync::Arc;` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -97,0 +111,4 @@ pub(crate) fn begin(ctx: &Context, press_captured: bool) -> EscapeRouting {` - a change the fork keeps; the surrounding code is unchanged.
3. hunk at `@@ -848,0 +866,2 @@ enum PressRoute {` - a change the fork keeps; the surrounding code is unchanged.
4. hunk at `@@ -908 +927,7 @@ fn press_route(ctx: &Context, os: Os, rec: &StopRec, press: &Press, driven: Opti` - a change the fork keeps; the surrounding code is unchanged.
5. hunk at `@@ -959 +984,13 @@ fn apply_press(` - a change the fork keeps; the surrounding code is unchanged.
6. hunk at `@@ -966,0 +1004,50 @@ fn apply_press(` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/src/runtime/keys/route.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-contract/tests/it/runtime/mod.rs`

**Role.** a trial file the fork keeps alongside the code it covers.

**The diff, verbatim** (`git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/tests/it/runtime/mod.rs`):

```diff
diff --git a/crates/ui-contract/tests/it/runtime/mod.rs b/crates/ui-contract/tests/it/runtime/mod.rs
index 9b4a733b4..f50461638 100644
--- a/crates/ui-contract/tests/it/runtime/mod.rs
+++ b/crates/ui-contract/tests/it/runtime/mod.rs
@@ -1,3 +1,4 @@
+pub(crate) mod activation;
 pub(crate) mod alt_code;
 pub(crate) mod chord_fallthrough;
 pub(crate) mod command_states;
```

**What each hunk does.**

1. hunk at `@@ -0,0 +1 @@` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae^2 c7c5e27ae -- crates/ui-contract/tests/it/runtime/mod.rs` must print this diff; a revert shows as its inverse.

## The repair commit

### `crates/color-ui/src/ui/picker/channel.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff c7c5e27ae..c3216f029 -- crates/color-ui/src/ui/picker/channel.rs`):

```diff
diff --git a/crates/color-ui/src/ui/picker/channel.rs b/crates/color-ui/src/ui/picker/channel.rs
index ccd97daa0..2267722b6 100644
--- a/crates/color-ui/src/ui/picker/channel.rs
+++ b/crates/color-ui/src/ui/picker/channel.rs
@@ -13,6 +13,7 @@ use craft_ui::contract::{
 use craft_ui::form::{Field, SliderField, SliderFieldLayout};
 use craft_ui::layout_components::Row;
 use craft_ui::primitives::{PaintShape, StrokeWidth};
+use craft_ui::runtime::egui::memory;
 use craft_ui::runtime::env::{Label, UnitKind};
 use craft_ui::runtime::pointer;
 use craft_ui::style::{ComponentStyle, DataColor, StyleColor, StyleCx};
@@ -354,18 +355,18 @@ impl Component for UnitsCell {
         // A press off the cell ends the cell's click run, even when it starts a new count that the next click on the
         // cell continues.
         if pointer::frame(ctx).press.is_some_and(|press| !cx.response.rect.contains(press.origin)) {
-            ctx.data_mut(|data| data.remove::<(f64, u32)>(first));
+            memory::take::<(f64, u32)>(ctx, first);
         }
         let PressPhase::Release { start, click: true, .. } = cx.part(UNITS).press.phase else { return };
         // The click count also counts a press just beside the cell, on the number field, so a click is the second of a
         // double click only when the click just before it, by the count, was a click on this cell.
-        let earlier = ctx.data(|data| data.get_temp::<(f64, u32)>(first));
+        let earlier = memory::peek_copy::<(f64, u32)>(ctx, first);
         let follows = earlier.is_some_and(|(time, clicks)| start.clicks == clicks + 1 && start.time - time <= MULTI_CLICK_TIME);
         if start.clicks >= 2 && follows {
             self.double_clicked = true;
-            ctx.data_mut(|data| data.remove::<(f64, u32)>(first));
+            memory::take::<(f64, u32)>(ctx, first);
         } else {
-            ctx.data_mut(|data| data.insert_temp(first, (start.time, start.clicks)));
+            memory::put(ctx, first, (start.time, start.clicks));
         }
     }
 
```

**What each hunk does.**

1. hunk at `@@ -15,0 +16 @@ use craft_ui::primitives::{PaintShape, StrokeWidth};` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -357 +358 @@ impl Component for UnitsCell {` - a change the fork keeps; the surrounding code is unchanged.
3. hunk at `@@ -362 +363 @@ impl Component for UnitsCell {` - a change the fork keeps; the surrounding code is unchanged.
4. hunk at `@@ -366 +367 @@ impl Component for UnitsCell {` - a change the fork keeps; the surrounding code is unchanged.
5. hunk at `@@ -368 +369 @@ impl Component for UnitsCell {` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae c3216f029 -- crates/color-ui/src/ui/picker/channel.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-contract/src/primitives/mod.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff c7c5e27ae..c3216f029 -- crates/ui-contract/src/primitives/mod.rs`):

```diff
diff --git a/crates/ui-contract/src/primitives/mod.rs b/crates/ui-contract/src/primitives/mod.rs
index 84ae2668d..1aba1098a 100644
--- a/crates/ui-contract/src/primitives/mod.rs
+++ b/crates/ui-contract/src/primitives/mod.rs
@@ -34,8 +34,8 @@ mod text_input;
 pub mod textures;
 mod tool;
 
-pub use auto_scroll_mark::AutoScrollMark;
 pub use crate::runtime::egui::text_ink::{COLORED_TEXT_LIMIT, ColorRange, ColorRanges, RangeInk};
+pub use auto_scroll_mark::AutoScrollMark;
 pub use content::{ContentPainterCx, DocRun, DocText, FaceRun};
 pub use draw::{Dashes, DataStrokeWidth, DataWidth, Draw, PaintShape, StrokeColor, StrokePlace, StrokeWidth, WellFill};
 pub use face::FacePaint;
```

**What each hunk does.**

1. hunk at `@@ -37 +36,0 @@ mod tool;` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -38,0 +38 @@ pub use crate::runtime::egui::text_ink::{COLORED_TEXT_LIMIT, ColorRange, ColorRa` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae c3216f029 -- crates/ui-contract/src/primitives/mod.rs` must print this diff; a revert shows as its inverse.

### `crates/ui-contract/src/runtime/egui/memory.rs`

**Role.** a source file the fork keeps that upstream does not have in that form.

**The diff, verbatim** (`git diff c7c5e27ae..c3216f029 -- crates/ui-contract/src/runtime/egui/memory.rs`):

```diff
diff --git a/crates/ui-contract/src/runtime/egui/memory.rs b/crates/ui-contract/src/runtime/egui/memory.rs
index 35e36dda3..b58e47eeb 100644
--- a/crates/ui-contract/src/runtime/egui/memory.rs
+++ b/crates/ui-contract/src/runtime/egui/memory.rs
@@ -30,13 +30,13 @@ fn remove(ctx: &Context, key: RawKey) -> Option<Removed> {
 }
 
 /// Moves the slot of type `T` under `id` out of context data.
-pub(crate) fn take<T: Any + Send + Sync>(ctx: &Context, id: Id) -> Option<T> {
+pub fn take<T: Any + Send + Sync>(ctx: &Context, id: Id) -> Option<T> {
     let boxed = take_boxed::<T>(ctx, id)?;
     boxed.downcast::<T>().ok().map(|value| *value)
 }
 
 /// Stores `value` under `id`. The entry it replaces is dropped after the data lock is released.
-pub(crate) fn put<T: Any + Clone + Send + Sync>(ctx: &Context, id: Id, value: T) {
+pub fn put<T: Any + Clone + Send + Sync>(ctx: &Context, id: Id, value: T) {
     let replaced = ctx.data_mut(|data| {
         let old = take_raw::<T>(data, id);
         data.insert_temp(id, value);
@@ -46,7 +46,7 @@ pub(crate) fn put<T: Any + Clone + Send + Sync>(ctx: &Context, id: Id, value: T)
 }
 
 /// A copy of the plain value under `id`, read in place: `Copy` means no slot code runs under the data lock.
-pub(crate) fn peek_copy<T: Any + Copy + Send + Sync>(ctx: &Context, id: Id) -> Option<T> {
+pub fn peek_copy<T: Any + Copy + Send + Sync>(ctx: &Context, id: Id) -> Option<T> {
     ctx.data(|data| data.get_temp::<T>(id))
 }
 
```

**What each hunk does.**

1. hunk at `@@ -33 +33 @@ fn remove(ctx: &Context, key: RawKey) -> Option<Removed> {` - a change the fork keeps; the surrounding code is unchanged.
2. hunk at `@@ -39 +39 @@ pub(crate) fn take<T: Any + Send + Sync>(ctx: &Context, id: Id) -> Option<T> {` - a change the fork keeps; the surrounding code is unchanged.
3. hunk at `@@ -49 +49 @@ pub(crate) fn put<T: Any + Clone + Send + Sync>(ctx: &Context, id: Id, value: T)` - a change the fork keeps; the surrounding code is unchanged.

**The check that catches a revert.** `git diff c7c5e27ae c3216f029 -- crates/ui-contract/src/runtime/egui/memory.rs` must print this diff; a revert shows as its inverse.

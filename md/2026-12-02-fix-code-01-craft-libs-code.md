# 2026-12-02 fix round: craft-libs code

## Role

`crates/ui-contract/src/runtime/windows.rs` turns the window system's button state into the input events each pass sees, including the recovery of a button the OS stopped reporting.

## The change, verbatim

```
diff --git a/crates/ui-contract/src/runtime/windows.rs b/crates/ui-contract/src/runtime/windows.rs
index e1ac098590..33ae700332 100644
--- a/crates/ui-contract/src/runtime/windows.rs
+++ b/crates/ui-contract/src/runtime/windows.rs
@@ -142,6 +142,9 @@ pub(crate) struct Record {
     hidden: bool,
     /// The buttons that are down as the viewport's events left the input hook.
     buttons_down: Vec<egui::PointerButton>,
+    /// The buttons the OS reported down since the last button event of the input: only a button it reported can be
+    /// lost between passes, so a press that came from injected or test input is never released behind the app's back.
+    os_reported: HeldButtons,
     /// Whether the user can resize the window; unknown for a window not opened by `show_viewport`.
     resizable: Option<bool>,
     /// Whether the window was opened hidden and its first pass has not run yet.
@@ -361,6 +364,7 @@ pub(crate) fn input_hook(ctx: &Context, input: &mut RawInput) -> bool {
         input.events.iter().any(|event| matches!(event, egui::Event::PointerButton { button: egui::PointerButton::Primary, pressed: false, .. }));
     let no_button_event = !input.events.iter().any(|event| matches!(event, egui::Event::PointerButton { .. }));
     let (buttons, command, tracked) = shared(ctx, |shared| (shared.system_buttons, shared.system_command, shared.tracked_move));
+    let os_held = buttons.unwrap_or(HeldButtons::NONE);
     let primary_held = buttons.is_some_and(|held| held.contains(HeldButtons::PRIMARY));
     if tracked.is_some()
         && let Some(command) = command
@@ -371,8 +375,12 @@ pub(crate) fn input_hook(ctx: &Context, input: &mut RawInput) -> bool {
     }
     let lost: Vec<egui::PointerButton> = match buttons {
         Some(held) if no_button_event => {
-            let down = PerViewport::<Record>::with(ctx, viewport, |record| record.buttons_down.clone());
-            down.into_iter().filter(|button| !held.contains(held_of(*button)) && !injected::held_button(ctx, viewport, *button)).collect()
+            let (down, reported) = PerViewport::<Record>::with(ctx, viewport, |record| (record.buttons_down.clone(), record.os_reported));
+            down.into_iter()
+                .filter(|button| {
+                    reported.contains(held_of(*button)) && !held.contains(held_of(*button)) && !injected::held_button(ctx, viewport, *button)
+                })
+                .collect()
         }
         _ => Vec::new(),
     };
@@ -406,6 +414,11 @@ pub(crate) fn input_hook(ctx: &Context, input: &mut RawInput) -> bool {
         if release {
             raw_input::push_release(input, primary, record.last_pos.unwrap_or(Pos2::ZERO));
         }
+        if no_button_event {
+            record.os_reported.insert(os_held);
+        } else {
+            record.os_reported = os_held;
+        }
         raw_input::follow_buttons(&input.events, &mut record.buttons_down, &mut record.last_pos);
         (release || !lost.is_empty(), handed_off)
     });
```

## What each hunk does

1. `Record::os_reported` records the buttons the OS reported down since the last button event of the input.
2. The lost-button filter requires `reported.contains(held_of(button))` before a button is treated as lost; a press that came from injected or harness input is no longer released behind the application's back.
3. `os_reported` is extended while the input carries no button event, and reset to the current OS report when a button event arrives, so a fresh press sequence starts from the OS's own state.

## If this were reverted

The canvas drag trials fail: the first pointer move after a press is delivered together with a synthesised release, and the layer commits before the real release.

Checked by `cargo nextest run -p craft-ui-contract -p craft-ui-canvas -p craft-window` (1,171 passed) and by the fork's twelve crates (3,902 passed, 0 failed).

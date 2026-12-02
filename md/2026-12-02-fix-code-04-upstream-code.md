# 2026-12-02 fix round: upstream code behind the change

## The OS button report

`crates/window/src/system.rs` added `physical_buttons`, so `buttons_held()` answers from `GetAsyncKeyState` on Windows. On a machine without a physical button down the answer is an empty set, which the earlier lost-button recovery read as "the button was released".

## The window layer

The lines in `crates/ui-contract/src/runtime/windows.rs` that decide a release:

```
370:         && let Some(command) = command
371:     {
372:         let mac = base.os == Os::Mac;
373:         let modifiers = egui::Modifiers { command, mac_cmd: command && mac, ctrl: command && !mac, ..egui::Modifiers::NONE };
374:         input.events.push(egui::Event::ModifiersChanged(modifiers));
375:     }
376:     let lost: Vec<egui::PointerButton> = match buttons {
377:         Some(held) if no_button_event => {
378:             let (down, reported) = PerViewport::<Record>::with(ctx, viewport, |record| (record.buttons_down.clone(), record.os_reported));
379:             down.into_iter()
380:                 .filter(|button| {
381:                     reported.contains(held_of(*button)) && !held.contains(held_of(*button)) && !injected::held_button(ctx, viewport, *button)
382:                 })
383:                 .collect()
384:         }
385:         _ => Vec::new(),
386:     };
387:     let (released, handed_off) = PerViewport::<Record>::with(ctx, viewport, |record| {
388:         let resized =
389:             record.resizable != Some(false) && matches!((record.last_inner_size, size), (Some(before), Some(now)) if size_changed(before, now));
390:         record.last_inner_size = size.or(record.last_inner_size);
391:         let handed_off = record.handoff.is_some_and(|handoff| handoff.released.is_none() && handoff.pass < pass) && !primary_held;
392:         if handed_off {
393:             record.handoff = record.handoff.map(|handoff| HandOff { released: Some(pass), ..handoff });
394:         }
395:         let primary = egui::PointerButton::Primary;
396:         // A lost primary release already ends the press.
397:         let release =
398:             record.buttons_down.contains(&primary) && !lost.contains(&primary) && ((undecorated && resized) || (handed_off && !os_released));
399:         if !lost.is_empty() {
400:             let at = input
401:                 .events
402:                 .iter()
403:                 .rev()
404:                 .find_map(|event| match event {
405:                     egui::Event::PointerMoved(pos) => Some(*pos),
406:                     _ => None,
407:                 })
408:                 .or(record.last_pos)
409:                 .unwrap_or(Pos2::ZERO);
410:             for button in &lost {
411:                 raw_input::push_release(input, *button, at);
412:             }
413:         }
414:         if release {
415:             raw_input::push_release(input, primary, record.last_pos.unwrap_or(Pos2::ZERO));
416:         }
417:         if no_button_event {
418:             record.os_reported.insert(os_held);
419:         } else {
420:             record.os_reported = os_held;
```

The recovery at line 372 synthesised a release whenever a pass carried no button event and the OS set lacked the button. Because a press delivered through injected or harness input never appears in the OS set, the release was synthesised on the first move after the press. The fork's answer is the `os_reported` gate in document 01.

## What forced the second correction

An earlier version of the fix also gated the undecorated-window resize release. `runtime::windows::a_press_is_released_after_an_os_resize_of_an_undecorated_window` failed, so that gate was removed and the path restored; the trial then passed 1/1.

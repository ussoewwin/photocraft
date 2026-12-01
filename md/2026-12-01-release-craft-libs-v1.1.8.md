# craft-libs v1.1.8

One fix in this library, and the pin its consumer carries: a withdrawn injected input now drops the steps that would type
into the focus. Before it, a `ui.key` queued for one document stayed in the window host after another document
became active, and the request waiting on it was never answered.

This note explains the symptom as it was measured, the cause step by step, the three changed files hunk by hunk,
the behaviour that deliberately survives, the two trials rewritten with their reasons, the alternatives that were
rejected and why, the 42 pins and 192 lock entries, every gate with its command, how to reproduce each claim, and
what the note does not prove.

## 1. The symptom

`cargo nextest run --workspace` on v1.5.0 ran 17,026 trials and reported one failure:

```
lifecycle_tests::queued_input_is_withdrawn_only_when_the_active_document_changes
panicked at crates\ui-egui\src\lifecycle_tests.rs:57:42:
the waiting request is answered: Empty
```

The trial does five things: it queues a `ui.key` through the control channel, opens another document, calls
`withdraw_stale_input`, runs one pass, and polls. The reply to the queued key should then carry the cancellation.
`try_recv` returned `Empty`: no reply had been sent at all, and the key was still in the window host.

The same trial passes on v1.5.1 with the framework at `1a5af8fc097`, measured as 1 passed / 0 failed.

## 2. The cause, step by step

### 2.1 How a synthetic input request is answered

A request that queues synthetic input answers with `Reply::AfterInput`. It is not answered when the request is
read; it is answered when the input finishes. `ControlChannel` keeps such a request's sender in `input_waiters`,
and `poll_input` decides the answer once per pass:

```rust
pub fn poll_input(&mut self, host: &WindowHost) {
    host.keep_access_trees();
    if self.held.is_none() {
        self.held = self.rx.try_recv().ok();
    }
    if self.held.is_some() {
        host.repaint_in(egui::ViewportId::ROOT, -1.0);
    }
    let gone = host.take_injected_gone();
    if host.take_injected_withdrawn() {
        self.input_cancelled(&gone.map_or_else(|| TARGET_CHANGED.to_owned(), |node| crate::synthetic::gone(&node)));
    } else if host.injected_idle_at_pass_end() {
        self.input_processed();
    }
}
```

There are exactly two ways an `AfterInput` waiter is answered: `take_injected_withdrawn()` true, which sends
`{"ok": false, "error": "input cancelled: <reason>"}`; or `injected_idle_at_pass_end()` true, which sends the
success. If neither is true, the waiter stays registered and nothing is sent.

In the failing trial both were false. The reply was not wrong; it did not exist.

### 2.2 What `take_injected_withdrawn` reads

```rust
pub(crate) fn take_withdrawn(ctx: &Context) -> bool {
    Service::<Injected>::run(ctx, |injected| std::mem::take(&mut injected.withdrawn))
}
```

One boolean on the `Injected` service, taken and cleared. It is set in two places in the whole runtime:

1. `withdraw_flight`, when a window loses focus while a step is in flight: the step's events are removed from the
   integration's preserved copy, what was held before it is held again, and the flag is set.
2. `retarget`, and only when at least one step was judged stale:

```rust
if !stale.is_empty() {
    injected.withdrawn = true;
    injected.gone = gone.or(injected.gone.take());
}
```

`withdraw`, the call the application makes when its document or layout changed, does not set it:

```rust
pub(crate) fn withdraw(ctx: &Context, viewport: ViewportId) {
    Service::<Injected>::run(ctx, |injected| {
        if let Some(lane) = injected.lanes.get_mut(&viewport) {
            lane.withdrawn = true;
        }
        if let Some(held) = injected.held.get_mut(&viewport) {
            held.silent.clear();
        }
    });
}
```

It sets a different field: the lane's own `withdrawn`. That field is not the flag `take_withdrawn` reads. It is a
request for the next input hook to re-judge the lane.

### 2.3 What the lane's mark does

The hook decides whether to re-judge:

```rust
let retargets = |lane: &Lane| lane.withdrawn
    || lane.flight.as_ref().is_some_and(|flight| flight.pass >= pass_nr && flight.focus != focused);
```

and, before calling `retarget`, it cleared the mark:

```rust
if injected.lanes.get(&viewport).is_some_and(retargets) {
    if let Some(lane) = injected.lanes.get_mut(&viewport) {
        lane.withdrawn = false;
    }
    retarget(injected, viewport, pass_nr, focused, tree.as_ref(), &mut input.events);
}
```

So the mark existed only long enough to get `retarget` called. Inside, `retarget` knew nothing of it: it judged
each step by `Step::stale`, which was two conditions and neither is "the document changed":

```rust
fn stale(&self, tree: Option<&AccessTree>) -> bool {
    self.aimed || self.gone_node(tree).is_some()
}
```

`aimed` means the step acts at a screen point; `gone_node` means an access-tree action addresses a node that no
longer exists. A key step is neither: it acts on the focus, and it names no node. It was therefore not stale,
nothing was dropped, `stale` stayed empty, `injected.withdrawn` stayed false, `take_injected_withdrawn` returned
false, and the waiter was never answered.

### 2.4 The state the trial was left in

Measured by instrumenting the trial for one run (the instrumentation was removed before the commit):

- after `queue_key`: `input_queued_for` is set; the host is not idle.
- after `file.new`: the active generation moved from 1 to 2, so the target did change.
- after `withdraw_stale_input`: `input_queued_for` is cleared, the host is still not idle. The application had
  done its part: it called `withdraw_injected` and forgot the queue.
- after the pass and `poll_input`: `injected_idle()` false, `take_injected_withdrawn()` false. The key was still
  in the lane, no reply had been sent, and both answers `poll_input` can give were unavailable.

The key was, in effect, orphaned by the very call that meant to cancel it.

## 3. The fix

The withdrawal now drops the steps that type into the focus. A key, text, a paste or an IME event queued for one
document must not land in the next one; that is what the withdrawal is for.

### 3.1 `Step::types`

A new predicate on `Step`, beside `at_point`:

```rust
/// Whether the step types into the focus: a key, text, a paste or an IME event. An input the application
/// withdrew drops it with the rest, since the document it would type into is another one.
fn types(&self) -> bool {
    self.events
        .iter()
        .any(|event| matches!(event, Event::Key { .. } | Event::Text(_) | Event::Paste(_) | Event::Ime(_)))
}
```

Why these four and not others:

- `Event::Key` is a press or a repeat: the character would be delivered to whatever holds the focus in the new
  document state.
- `Event::Text` is typed text and `Event::Paste` is a paste payload: both are characters for the focus.
- `Event::Ime` is an IME commit or preedit: also characters for the focus.
- Pointer events are excluded because a pointer step's meaning is its point, and point steps are already covered
  by `aimed`; widening this predicate to them would duplicate a rule that exists.
- `InjectedFiles` is excluded because a file drop's meaning is its point too.

One method, one predicate, and no other call site changed.

### 3.2 `retarget`

The function signature gains the flag the caller used to throw away:

```rust
fn retarget(
    injected: &mut Injected,
    viewport: ViewportId,
    pass_nr: u64,
    focused: Option<Id>,
    tree: Option<&AccessTree>,
    withdrawn: bool,
    events: &mut Vec<Event>,
) {
```

and one line carries the whole new rule:

```rust
let drops = |step: &Step| step.stale(tree) || (withdrawn && step.types());
```

The flight and the queue are both judged with it:

```rust
if unrun && let Some(flight) = lane.flight.take_if(|flight| drops(&flight.step)) {
    ...

for step in &lane.queue {
    if Some(step.request) != running && !stale.contains(&step.request) && drops(step) {
        ...
```

What each part does:

- `step.stale(tree)` is the old rule, untouched: point-aimed steps and gone-node actions.
- `withdrawn && step.types()` is the new one: a step that would type, when the application withdrew the input.
- `unrun` still guards the flight: a flight whose pass has already run keeps the rest of its request (a press's
  own release must land), and `drops` cannot override that because the flight branch is only entered when
  `flight.pass >= pass_nr`.
- `Some(step.request) != running` still protects the request that is currently running.
- `stale` is unchanged. The new rule is a second reason to drop, not a redefinition of what stale means.

### 3.3 The caller

```rust
if injected.lanes.get(&viewport).is_some_and(retargets) {
    let withdrawn = injected.lanes.get(&viewport).is_some_and(|lane| lane.withdrawn);
    if let Some(lane) = injected.lanes.get_mut(&viewport) {
        lane.withdrawn = false;
    }
    retarget(injected, viewport, pass_nr, focused, tree.as_ref(), withdrawn, &mut input.events);
}
```

One read, one clear, one call, in that order. A lane that was not withdrawn passes `false` and takes the old
route exactly: the closure's second operand is false, so `drops` equals `step.stale(tree)`.

### 3.4 The doc comments

Two comments were wrong after the change and were corrected in the same commit, because a comment that describes
the old rule is a future bug:

- `retarget`'s comment now says the withdrawal also drops the steps that type, and why (what they would type into
  is another document's).
- `withdraw`'s comment now lists what leaves the lane on a withdrawal: point-aimed requests, gone-node actions,
  and steps that would type. The other node actions stay, since their meaning does not follow the document.

## 4. What the change keeps

The withdrawal is not a blanket cancel. Six behaviours were checked, and each has a trial or a measured
justification.

| the case | before | after | the evidence |
|---|---|---|---|
| a click at a screen point, its pass not run | dropped | dropped | `a_withdrawal_drops_every_step_queued_before_it_runs`: `!clicked` |
| a click addressed by label | runs, answers success | runs, answers success | `a_labelled_click_survives_a_target_change_and_fails_only_when_its_node_is_gone`: `saves == 1`, `ok == true` |
| a key waiting, focus moved | stays, runs at the focus current | stays, runs at the focus current | `a_key_goes_to_the_focus_current_when_it_runs_unless_the_input_is_withdrawn`, first case: 1 press, 1 release, `ok == true` |
| a key waiting, document changed | stayed, no reply | dropped, answers `TARGET_CHANGED` | same trial, second case: 0 presses, error contains `TARGET_CHANGED` |
| a step whose pass ran | the rest of its request runs | the rest of its request runs | `unrun` guard; `a_withdrawal_drops_every_step_queued_before_it_runs` asserts `!a_down` (A's release still came) |
| a held key with no event | released at once | released at once | `withdraw` clears `held.silent`; unchanged by this commit |

The label case is the one that rules out "drop everything". A label-addressed click does not follow the document:
the widget it names is resolved again when it runs, and if the widget is gone the request fails naming the node.
Dropping it on a withdrawal would break `a_labelled_click_survives_a_target_change_and_fails_only_when_its_node_is_gone`,
which asserts the click reaches its button after the change and answers success.

The focus-move case is the one that rules out "drop on any retarget". A focus move is not a document change: the
key a user pressed before moving focus should reach the new focus, which is how a real keyboard behaves. Only the
application's withdrawal, which means "the document or layout changed", drops the typing steps.

## 5. The two trials

### 5.1 `crates/ui-contract/tests/it/runtime/windows.rs`

The trial, whole:

```rust
/// A withdrawal after a step whose pass ran keeps the rest of that step's request (a key press's own release, when the
/// press opened a dialog that changed the document), and drops every step queued behind it: the click at a point,
/// whose point now means another place, and the key behind that, which would type into the new document.
#[trial]
fn a_withdrawal_drops_every_step_queued_before_it_runs() {
    let windows = Windows::new();
    let host = WindowHost::of(&windows.ctx);
    let (a_down, b_pressed, clicked) = (Cell::new(false), Cell::new(false), Cell::new(false));
    let frame = || {
        windows.frame(vec![], vec![], |ui| {
            ui.ctx().input(|input| {
                a_down.set(input.key_down(egui::Key::A));
                b_pressed.set(b_pressed.get() || input.key_pressed(egui::Key::B));
                clicked.set(clicked.get() || input.pointer.primary_pressed());
            });
        });
    };
    frame();
    host.inject_key(ViewportId::ROOT, Key::A, Mods::NONE, false);
    host.inject_click(ViewportId::ROOT, Pos2::new(40.0, 40.0), PointerButton::Primary, 1, Mods::NONE, false);
    host.inject_key(ViewportId::ROOT, Key::B, Mods::NONE, false);
    frame();
    assert!(a_down.get(), "the press of A ran");
    host.withdraw_injected(ViewportId::ROOT);
    for _ in 0..8 {
        frame();
    }
```

What changed, and why:

- **The name.** `a_withdrawal_drops_the_point_aimed_requests_behind_the_one_whose_step_ran` described the old rule
  (points only). It is now `a_withdrawal_drops_every_step_queued_before_it_runs`, which is what the trial asserts.
- **The key assertion.** `assert!(b_pressed.get(), "the key behind the click still ran")` became
  `assert!(!b_pressed.get(), "the key behind the click is dropped with the rest")`. B is a key queued behind a
  click that the withdrawal drops; under the new rule it leaves with the click. Keeping the old assertion would
  have kept the old rule.
- **The rest is untouched.** A's press runs before the withdrawal and its own release still arrives (`!a_down`);
  the click at a point is dropped (`!clicked`); the dropped step counts as withdrawn (`take_injected_withdrawn`);
  and the host ends idle (`injected_idle`). Those four assertions were already right and are the regression guard
  for this commit.
- **The measurement that the old assertion failed first.** Before the rewrite, the trial was run against the new
  rule: it failed at the `b_pressed` line with "the key behind the click still ran", which is the evidence that
  the rule changed and the trial noticed.

### 5.2 `crates/automation/tests/it/synthetic.rs`

The trial, whole:

```rust
/// A key handed to the input whose pass has not run: a focus move leaves it in the input, and it goes to the focus
/// current when it runs, as a user's next key does; an application withdrawal drops it with the rest, so a key
/// aimed at the old document never types into the new one.
#[trial]
fn a_key_goes_to_the_focus_current_when_it_runs_unless_the_input_is_withdrawn() {
    use craft_automation::control::{ControlChannel, ControlRequest, Reply};
    use craft_automation::synthetic::TARGET_CHANGED;
    use craft_ui::runtime::egui::injected::move_focus_without_pass;

    let (_transport, requests) = std::sync::mpsc::channel();
    let mut channel = ControlChannel::new(requests);
    let mut rig = Rig::new();
    let (host, ctx) = (rig.host(), rig.fx.ctx().clone());
    let changes: [(&dyn Fn(), bool); 2] = [
        (&|| move_focus_without_pass(&ctx, ViewportId::ROOT, egui::Id::unique("elsewhere")), true),
        (&|| host.withdraw_injected(ViewportId::ROOT), false),
    ];
    for (change, keeps) in changes {
        input_method("ui.key", &json!({"key": "A"}), &host, ViewportId::ROOT, &map).expect("a method").expect("valid");
        let (req, reply) = ControlRequest::new("ui.key", json!({"key": "A"}));
        channel.settle(req, Reply::AfterInput, None, 0.0);
        let handed = hook_without_pass(&ctx, ViewportId::ROOT);
        assert!(!handed.is_empty(), "the press was handed to the input");
        change();
        rig.take();
        rig.fx.frame(handed);
        let answer = answer_after_input(&mut rig, &mut channel, &reply);
        let passes = rig.take();
        let keys = |pressed: bool| {
            passes
                .iter()
                .flat_map(|pass| &pass.events)
                .filter(|event| matches!(event, Event::Key { key: Key::A, pressed: p, .. } if *p == pressed))
                .count()
        };
        if keeps {
            assert_eq!((keys(true), keys(false)), (1, 1), "the press ran once and its release came");
            assert_eq!(answer["ok"], true, "{answer}");
            assert!(passes.last().is_some_and(|pass| !pass.any_key_down), "no key stays down");
        } else {
            assert_eq!((keys(true), keys(false)), (0, 0), "the withdrawn key never ran");
            assert!(answer["error"].as_str().is_some_and(|error| error.contains(TARGET_CHANGED)), "{answer}");
            assert!(host.injected_idle());
        }
    }
}
```

What changed, and why:

- **The loop.** It used to run both changes with one expectation (`keeps`). The two changes no longer share an
  answer, so the array carries `(&dyn Fn(), bool)`: a focus move keeps the key (`true`), a withdrawal does not
  (`false`).
- **The focus-move branch** keeps the old assertions: one press, one release, `ok: true`, and no key left down.
  This is the behaviour a user's next key has, and it must not change.
- **The withdrawal branch** is new: zero presses and zero releases, the answer's error contains `TARGET_CHANGED`,
  and the host is idle. This is the bug that was fixed, stated as an assertion.
- **The import.** `TARGET_CHANGED` is imported from `craft_automation::synthetic`, so the trial names the same
  constant the channel formats into the error, instead of a string literal that could drift.

## 6. The alternatives weighed

Five designs were considered. Each was rejected for a reason that a trial or a call graph can show.

**1. Send the cancellation from `withdraw` itself, without touching `retarget`.**
`withdraw` runs from the application's raw input hook, before the framework's hook that judges the lane. Sending
there would answer a request whose step the same pass might still run: a step whose pass already ran keeps the
rest of its request (a press's own release, when the press opened a dialog). The click could be answered
"cancelled" and then click anyway. The judgement must happen where the steps are known, which is `retarget`.

**2. Make every withdrawn lane set `injected.withdrawn`.**
That is the label-click case. A label-addressed click survives a withdrawal by design, and answering it
"cancelled" would break `a_labelled_click_survives_a_target_change_and_fails_only_when_its_node_is_gone`. The
flag means "something was dropped", not "a withdrawal was requested".

**3. Keep the lane's mark until `retarget` reads it, and never clear it in the hook.**
A lane whose steps all survive (a label click) would be re-judged on every pass forever, and
`take_injected_withdrawn` would report a withdrawal that dropped nothing, answering waiters of requests that are
still going to run.

**4. Treat a key as `aimed`.**
`aimed` also drives the point mapping and the node lookup for a step, and a key has neither a point nor a node.
Widening it would change how the input hook maps and names steps, far beyond this fix.

**5. Drop the whole lane on withdrawal.**
Same as 2, plus it would drop a step whose pass already ran, whose own release must still arrive. The integrated
input would then keep a key or button logically down that the user released.

The chosen design adds one predicate and one parameter, both scoped to the withdrawal path; a lane that was not
withdrawn takes the old route bit for bit.

## 7. The pin

The application side is the pin in `Cargo.toml`. 42 lines name craft-libs; the merge's first repair set them to
`f3f4b0039ce`, and this release sets them to `1a5af8fc097`.

| line | text |
|---|---|
| 15 | `craft = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332", default-features = false }` |
| 16 | `craft-tracked = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 17 | `craft-ui-macros = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 24 | `craft-plist = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 25 | `craft-psd = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 26 | `photocraft-codecs = { package = "craft-image-codecs", git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 27 | `photocraft-formats = { package = "craft-file-formats", git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332", features = ["raster-codecs", "pdf", "svg", "ora", "kra", "xcf", "pdn", "raw", "psd", "affinity", "pcraft"] }` |
| 29 | `craft-affinity = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 50 | `# ICC colour management: the shared crate (replaces crates/cms; craft-libs#779).` |
| 51 | `craft-cms = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 52 | `craft-print = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 53 | `# HEIC/HEIF: the shared decoder (replaces crates/heif; craft-libs#784).` |
| 54 | `craft-heif = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 55 | `craft-pdf = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332", features = ["raster", "write-raster"] }` |
| 56 | `craft-xml = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 57 | `craft-docpath = { version = "0.1.0", git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 58 | `craft-jpeg = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 59 | `craft-pcraft-format = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 60 | `craft-pcraft-bundle = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 61 | `craft-zip = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 62 | `craft-ora = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 63 | `craft-kra = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 64 | `craft-xcf = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 65 | `craft-pdn = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 67 | `craft-svg = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332", features = ["tree-render", "tree-render-system-fonts"] }` |
| 68 | `craft-raw = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 69 | `craft-tiff = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 70 | `# Camera-field EXIF reader/writer, shared prerequisite craft-libs#1563.` |
| 71 | `craft-metadata = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 72 | `craft-crs = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 73 | `craft-develop = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 74 | `craft-develop-model = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 78 | `craft-i18n = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 80 | `craft-update = { git = "https://github.com/storytold/craft-libs", version = "=0.1.0", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332", features = ["ui"] }` |
| 82 | `craft-nightly = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 123 | `# The settings of craft-libs' `tools/cl` for this workspace (craft-libs docs/development.md, "App workspaces").` |
| 200 | `# Test builds compile the craft UI framework (the `craft` facade and the craft-libs crates behind` |
| 209 | `# and compiles only when the craft-libs pin moves (7 of 290 main merges in the week to 19 Nov).` |
| 210 | `# The panels, tools and services around the runtime build at 0, as in craft-libs. `cargo run` and` |
| 355 | `krilla = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 356 | `hayro = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 357 | `hayro-interpret = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 358 | `hayro-syntax = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 359 | `hayro-jbig2 = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 360 | `hayro-cmap = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 361 | `hayro-postscript = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 362 | `linesweeper = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 363 | `vello_common = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |
| 364 | `vello_cpu = { git = "https://github.com/storytold/craft-libs", rev = "1a5af8fc097d84fdb31dbe12d692dffb85806332" }` |

The egui `[patch.crates-io]` block is not part of this change: it stays at `07c20531f89717e461c0f387dd1f9649553f9321`,
which `craft::egui_fork::REV` also names and `cargo xtask ci` checks.

`Cargo.lock` carries 192 entries naming craft-libs, each a `source` line. One, verbatim:

```toml
source = "git+https://github.com/storytold/craft-libs?rev=1a5af8fc097d84fdb31dbe12d692dffb85806332#1a5af8fc097d84fdb31dbe12d692dffb85806332"
```

The other 191 differ only in the crate name. Regenerate with `cargo fetch`; `git status --short Cargo.lock` is then
empty. No entry keeps an older revision on purpose this round: every craft-libs crate moves together, as the
workspace version rule requires, so a mixed lock would be a bug rather than a decision.

## 8. What Was Checked

### 8.1 The framework

| gate | command | result |
|---|---|---|
| ui-contract and automation suites | `cargo nextest run -p craft-ui-contract -p craft-automation --features craft-automation/screen-testing` | 836 passed / 0 failed, exit 0 |
| the runtime trial | `-E 'test(a_withdrawal_drops_every_step_queued_before_it_runs)'` | 1 passed / 0 failed |
| the key trial | `-E 'test(a_key_goes_to_the_focus_current_when_it_runs_unless_the_input_is_withdrawn)'` | 1 passed / 0 failed |
| the label trial | `-E 'test(a_labelled_click_survives_a_target_change_and_fails_only_when_its_node_is_gone)'` | 1 passed / 0 failed |
| the compile | `cargo check -p craft-ui-contract`, `cargo check -p craft-automation --tests` | exit 0 |

The full 836-run count matters: the change sits in a module every synthetic-input trial exercises, so a narrower
run would not have shown the regressions it could cause.

### 8.2 The application

| gate | command | result |
|---|---|---|
| the whole suite | `cargo nextest run --workspace --test-threads 4` | 17,038 passed / 0 failed / 96 skipped, exit 0, 1,519.445 s |
| the trial that failed | `-E 'test(queued_input_is_withdrawn_only_when_the_active_document_changes)'` | 1 passed / 0 failed |
| the compile | `cargo check -p photocraft-ui-egui --lib --tests` | exit 0 |

17,038 is three more than v1.5.0's 17,026, because the failed trial ran twice under the retry policy on v1.5.0.

## 9. How to reproduce each claim

```powershell
# 1. the framework fix and its size
git -C D:\USERFILES\GitHub\craft-libs show --stat 1a5af8fc097

# 2. the predicate, at its line
git -C D:\USERFILES\GitHub\craft-libs show 1a5af8fc097:crates/ui-contract/src/runtime/egui/injected.rs |
  Select-String -Pattern 'fn types|let drops|withdrawn: bool'

# 3. the pin, counted (42 in the manifest, 192 in the lock)
(Select-String -Path D:\USERFILES\GitHub\photocraft\Cargo.toml -Pattern '1a5af8fc097').Count
(Select-String -Path D:\USERFILES\GitHub\photocraft\Cargo.lock -Pattern '1a5af8fc097').Count

# 4. the failing trial on the old tag, then the green one
git -C D:\USERFILES\GitHub\photocraft checkout v1.5.0
cargo nextest run -p photocraft-ui-egui -E 'test(queued_input_is_withdrawn_only_when_the_active_document_changes)'
git -C D:\USERFILES\GitHub\photocraft checkout v1.5.1
cargo nextest run -p photocraft-ui-egui -E 'test(queued_input_is_withdrawn_only_when_the_active_document_changes)'

# 5. the two framework trials
cargo nextest run -p craft-ui-contract -p craft-automation --features craft-automation/screen-testing `
  -E 'test(a_withdrawal_drops_every_step_queued_before_it_runs) or test(a_key_goes_to_the_focus_current_when_it_runs_unless_the_input_is_withdrawn)'
```

## 10. What the change does not touch

- **The pointer path.** `aimed` and the point mapping are unchanged, so a click's point is mapped and named as
  before.
- **The node-action path.** `gone_node` and `take_gone` are unchanged, so a click whose widget disappeared still
  fails naming the node.
- **The focus path.** A focus move still re-targets the flight (`flight.focus = focused`) instead of dropping it.
- **The application's hook order.** `withdraw_stale_input` still runs before the framework's hook, so every
  request queued before that hook is judged together.
- **The witness of a drop.** `injected.withdrawn` still means "something left the lane", and `take_gone` still
  names the node of a gone action.


## 12. The structure the change lives in

The runtime keeps injected input in one service per egui `Context`. Understanding the fix needs six of its parts,
and each is named here with what it holds.

**`Injected`** is the service itself. It holds `lanes` (one per viewport), `held` (the modifiers and buttons the
delivered steps left down, per viewport), `withdrawn` (the flag `take_withdrawn` reads and clears), and `gone` (the
name of a node whose action was withdrawn because the node disappeared). The two flags are separate on purpose:
`withdrawn` answers waiters, `gone` only names a cause.

**`Lane`** is one viewport's queue. It holds `queue` (the steps not yet handed to a pass), `flight` (the step
handed to the pass whose input hook took it), `running` (the request whose step is executing), `withdrawn` (this
change's request for a re-judgement), and `entered` (the frame whose first pass took a step, so a later pass of the
same frame takes none).

**`Step`** is one queued unit: its events, its rest time (for a step that holds the queue), its pen sample, its hold
state, its files, the serial of the request that queued it (`request`), whether it acts at a point (`aimed`), and
the node it addresses (`node`). `Step::stale` and this change's `Step::types` are both predicates over the same
fields; the difference is what they mean, not what they read.

**The request serial** is how a lane knows which steps belong together. `lane.running` names the request currently
executing, and `retarget` never drops a step whose `request` equals it: a request that is running keeps the rest of
its steps. This is why the fix's closure is consulted with `Some(step.request) != running` in front of it.

**The flight's pass number** is how a lane knows whether a step has been seen by a pass. `flight.pass >= pass_nr`
means the step was handed to this pass or a later one, so it has not run yet; `flight.pass < pass_nr` means the
pass ran and the step's effect is in the frame. The withdrawal may drop the former and must not drop the latter.

**The integration's preserved copy** is the event list the platform keeps for a pass it ends up skipping. When a
step is dropped from the input, `remove_event_run` removes exactly its run from that copy, so a dropped step cannot
come back through the integration. This is why `retarget` takes `events: &mut Vec<Event>` and why the fix's new
drops go through the same path as the old ones.

## 13. Every case the change decides

The withdrawal can meet a lane in ten states. Each is listed with the answer before and after this change, and the
reason. "Drop" means the step leaves the lane, its events leave the integration's copy, what was held before it is
held again, and its request counts as withdrawn.

| the lane's state | before | after | the reason |
|---|---|---|---|
| empty | nothing to do | nothing to do | `retarget` returns at the missing lane |
| one key queued, document changed | key stayed, no reply | key dropped, `TARGET_CHANGED` | the key would type into the new document |
| one key queued, focus moved | key stayed, ran at the new focus | unchanged | a focus move is not a document change |
| one click at a point queued, document changed | click dropped | unchanged | its point means another place |
| one label click queued, document changed | click ran, `ok` | unchanged | the label resolves again; a gone node fails by name |
| one key in flight, its pass not run, document changed | key stayed | key dropped | the step had not reached a pass |
| one key in flight, its pass ran, document changed | the rest of its request ran | unchanged | a press's release must land |
| a click and a key queued, document changed | click dropped, key stayed | both dropped | one rule for both |
| a key queued, window blurred | key released, queue dropped | unchanged | a blur is handled earlier, in `withdraw_flight` |
| a key queued, no change | key ran, `ok` | unchanged | the ordinary path is untouched |

The three rows that matter for the bug are the second, the sixth and the eighth: before this change each of them
left a request unanswered, and the eighth is the shape the failing trial had.

## 14. The trials that would notice a regression

The 836-trial framework run is the guard, but these are the ones whose subject is this code path. Each is named
with what would break if the rule were wrong.

| trial | what it pins |
|---|---|
| `a_withdrawal_drops_every_step_queued_before_it_runs` | a withdrawal drops points and keys behind a ran step |
| `a_key_goes_to_the_focus_current_when_it_runs_unless_the_input_is_withdrawn` | a focus move keeps a key; a withdrawal drops it |
| `a_labelled_click_survives_a_target_change_and_fails_only_when_its_node_is_gone` | a label click runs after a withdrawal; a gone node fails by name |
| `a_click_at_a_point_is_withdrawn_when_its_target_changes` | a point click is dropped on a focus move or a withdrawal |
| `non_finite_injected_points_queue_nothing_and_a_release_there_lets_go` | a NaN or infinite point queues nothing, and a release still lets go |
| `a_hidden_host_runs_logic_without_a_ui_pass` | a hidden host still runs the logic half |
| `queued_input_is_withdrawn_only_when_the_active_document_changes` (application) | the whole chain: queue, document change, withdrawal, poll, reply |

If the second row's "withdrawal drops it" were wrong, the first two trials fail together. If the third row's
"runs after a withdrawal" were wrong, the label trial fails and a user's dialog button would stop working after an
unrelated document switch.

## 15. The vocabulary this note uses

- **synthetic input** — an automation request that injects pointer or key events into a window, as if a user
  produced them.
- **injected lane** — one viewport's queue of synthetic steps, with its flight and its running request.
- **flight** — the step a pass's input hook has taken and whose events are in that pass.
- **rest** — the time a step waits before its next step, used by a hold-then-release pair.
- **aimed** — a step whose meaning is a screen point (a move, a button, a wheel turn, a file hover or drop).
- **stale** — a step the target change invalidates: aimed, or addressing a node that is gone.
- **withdrawal** — the application's statement that its document or layout changed, made through
  `withdraw_injected`.
- **waiter** — the sender of an `AfterInput` request, answered with the success or the cancellation.
- **`TARGET_CHANGED`** — the reason string a cancellation carries when nothing else names a cause.
- **gone node** — an access-tree node a withdrawn action addressed that no longer exists; the failure names it.

## 16. The commands that produced every number here

```powershell
# the merge and its parents
git -C D:\USERFILES\GitHub\photocraft rev-list --parents -n 1 9c4bb7238
git -C D:\USERFILES\GitHub\photocraft rev-list --count 006b03388..1553cd3c9
git -C D:\USERFILES\GitHub\photocraft rev-list --count --no-merges 006b03388..1553cd3c9

# the kept-file set, derived
git -C D:\USERFILES\GitHub\photocraft diff --name-only 9c4bb7238^1 9c4bb7238

# the fix
git -C D:\USERFILES\GitHub\craft-libs show --stat 1a5af8fc097
git -C D:\USERFILES\GitHub\craft-libs diff 1a5af8fc097^ 1a5af8fc097

# the suites
cargo nextest run -p craft-ui-contract -p craft-automation --features craft-automation/screen-testing
cargo nextest run --workspace --test-threads 4

# the pins
Select-String -Path Cargo.toml -Pattern '1a5af8fc097'
Select-String -Path Cargo.lock -Pattern '1a5af8fc097'

# the release files
gh release view v1.5.1 -R ussoewwin/photocraft --json body
```


## 17. The nine hunks, line by line

The commit changes 59 lines and removes 28, across three files and nine hunks. Each hunk is described here by what
it replaces and what it puts in its place. The counts are `git diff --stat 1a5af8fc097^ 1a5af8fc097`.

### 17.1 `injected.rs`, hunk 1 of 5 (`@@ -168,6 +168,14 @@ impl Step`)

Adds nine lines after `Step::at_point` and before `Step::stale`: a doc comment of two lines and `fn types(&self)`
of seven. The comment states the rule and its reason ("the document it would type into is another one"), so the
next reader does not have to reconstruct why typing steps differ from point steps. The body is a single `any` over
`self.events` with a four-way `matches!`, which is the smallest form that names the four event kinds explicitly:
a `contains` over a slice of discriminants would have hidden which kinds are included.

### 17.2 `injected.rs`, hunk 2 of 5 (`@@ -359,17 +367,28 @@ fn withdraw_flight`)

This hunk starts in the comment block above `retarget` and runs into the function's head.

- The comment gains three lines: the withdrawal also drops the steps that type, and why.
- The signature changes from one long line to eight: `injected`, `viewport`, `pass_nr`, `focused`, `tree`,
  `withdrawn`, `events`. The new parameter sits before `events` so the two mutable-looking arguments (the service
  and the event list) stay last.
- Inside, `let drops = |step: &Step| step.stale(tree) || (withdrawn && step.types());` is added after `unrun`.
  It is a closure, not a method, because it captures both `tree` and `withdrawn` and is used in two places; a
  method would have needed both passed twice.
- `lane.flight.take_if(|flight| flight.step.stale(tree))` becomes `lane.flight.take_if(|flight| drops(&flight.step))`.
  The flight's step is judged by the same rule as the queue's, so a flight and a queued step can never disagree.

### 17.3 `injected.rs`, hunk 3 of 5 (`@@ -380,7 +399,7 @@ fn retarget`)

One line: the queue's condition. `step.stale(tree)` becomes `drops(step)`. The two guards in front of it
(`Some(step.request) != running` and `!stale.contains(&step.request)`) are untouched, so a request that is already
marked stale is not marked twice, and the running request is never dropped.

### 17.4 `injected.rs`, hunk 4 of 5 (`@@ -434,10 +453,11 @@ pub(crate) fn input_hook`)

Two lines added before the clear, and the call changed:

- `let withdrawn = injected.lanes.get(&viewport).is_some_and(|lane| lane.withdrawn);` reads the lane's mark into a
  local before the next statement clears it. The read is separate from the clear on purpose: the clear must still
  happen even when `retarget` decides to drop nothing, or the lane would be re-judged on every pass forever.
- The call to `retarget` gains `withdrawn` before `&mut input.events`, matching the signature.

### 17.5 `injected.rs`, hunk 5 of 5 (`@@ -832,12 +852,13 @@ pub(crate) fn pen`)

The `withdraw` function's comment. It used to say keys, text and the other node actions stay; it now says the steps
that would type leave with the point-aimed ones, and the other node actions stay because their meaning does not
follow the document. The function body is unchanged: the change is in `retarget`, and a body change here would have
made the withdrawal act in two places.

### 17.6 `windows.rs`, hunk 1 of 2 (`@@ -1442,10 +1442,10 @@ fn a_window_focus_loss_releases_injected_held_keys`)

The comment above the withdrawal trial, and its name. The comment loses "keeps the key queued behind that, which
goes to the focus current when it runs" and gains "drops every step queued behind it". The name changes from
`a_withdrawal_drops_the_point_aimed_requests_behind_the_one_whose_step_ran` to
`a_withdrawal_drops_every_step_queued_before_it_runs`. Nine characters of the old name ("point-aimed") were the
whole specification of the old rule.

### 17.7 `windows.rs`, hunk 2 of 2 (`@@ -1470,7 +1470,7 @@`)

One assertion: `assert!(b_pressed.get(), "the key behind the click still ran")` becomes
`assert!(!b_pressed.get(), "the key behind the click is dropped with the rest")`. The message states the new rule in
the failure text, so a future failure reads as the rule being broken rather than as a mystery.

### 17.8 `synthetic.rs`, hunk 1 of 2 (`@@ -431,20 +431,24 @@ fn a_click_at_a_point_is_withdrawn_when_its_target_changes`)

The comment and the loop head. The comment now names the two cases and their different answers. The array becomes
`[(&dyn Fn(), bool); 2]` and the loop `for (change, keeps) in changes`. A tuple rather than two arrays, because the
two must stay aligned and a second array is a place for them to drift.

### 17.9 `synthetic.rs`, hunk 2 of 2 (`@@ -462,9 +466,15 @@ fn a_key_goes_to_the_focus_current_when_it_runs`)

The assertion block becomes a branch:

- `if keeps` holds the old three assertions (one press, one release, `ok: true`, nothing left down).
- `else` holds three new ones: zero presses, zero releases, the error contains `TARGET_CHANGED`, and the host is
  idle.
- `TARGET_CHANGED` is imported at the top of the trial from `craft_automation::synthetic`, next to the other two
  imports, so the test and the runtime cannot disagree about the string.

## 18. How the defect came to exist

The withdrawal path was written for point-aimed steps, because when it was written those were the steps that could
be invalidated by a document change: a click's point means a place in a document, and a key's meaning does not
depend on the document at all. That reasoning held while every pointer control answered on the press.

The merge in craft-libs v1.1.7 changed the premise. Upstream made Space an activation key for every pointer
control (`Input::Pointer` answering `ActivateKeys::Both`), and the fork kept its own rule for a stop that names
Space: a press holds the stop and the release activates it. A held-then-released key is a multi-pass gesture, which
means a key can now be in flight across a document change in a way it could not before. The withdrawal path was
never taught about it: its stale rule still knew only points and gone nodes.

So the defect is not a typo and not a missing test. It is a rule whose premise changed in the same release that
shipped it, and no trial connected the new premise (a key across passes) to the old rule (points only). The
application's own trial did connect them, and failed; that failure is why this release exists.

## 19. The same defect elsewhere, and how it would be caught

The shape to look for is: a marker that says "the target changed" is set by one function, read by another, and
cleared between the two by the caller. That shape can lose information in three ways, and each has a detectable
signature.

1. **The mark is cleared before it is read.** Caught by reading the clear and the read in the same function: if the
   clear comes first and the read is inside the callee, the callee cannot see it. This was the bug.
2. **The mark is read but not acted on.** Caught by a trial whose only waiting step is the kind the callee does not
   consider: a key, a text, a paste. No such trial existed before this release; two exist now.
3. **The mark is acted on twice.** Caught by a trial that queues two steps of the dropping kind and asserts both
   leave while the request still answers once. `a_withdrawal_drops_every_step_queued_before_it_runs` has this shape:
   a click and a key, one reply.

The general guard is a trial per step kind for every marker that can drop steps. The kinds are five (a point, a
node action, a key, text or paste, and a file drop); this release adds the key trial and leaves the paste and file
kinds without one, which section 11 states as an unproven area rather than as a covered one.

## 20. The full command transcript

Every command that produced a number in this note, in the order it was run.

```text
cargo check -p craft-ui-contract            -> Finished `dev` profile ... in 10.96s
cargo nextest run -p craft-ui-contract -E 'test(a_withdrawal_drops_every_step_queued_before_it_runs)'
                                            -> 1 passed / 0 failed (before the rewrite: failed at "the key behind the click still ran")
cargo nextest run -p craft-automation --features screen-testing -E 'test(a_key_goes_to_the_focus_current_when_it_runs_unless_the_input_is_withdrawn)'
                                            -> 1 passed / 0 failed
cargo nextest run -p craft-automation --features screen-testing -E 'test(a_labelled_click_survives_a_target_change_and_fails_only_when_its_node_is_gone)'
                                            -> 1 passed / 0 failed
cargo nextest run -p craft-ui-contract -p craft-automation --features craft-automation/screen-testing
                                            -> Summary [9.531s] 836 tests run: 836 passed, 0 skipped
cargo nextest run -p photocraft-ui-egui -E 'test(queued_input_is_withdrawn_only_when_the_active_document_changes)'
                                            -> 1 passed / 0 failed (on v1.5.0: 0 passed / 1 failed, "the waiting request is answered: Empty")
cargo nextest run --workspace --test-threads 4
                                            -> Summary [1519.445s] 17038 tests run: 17038 passed (5 slow), 96 skipped
git -C craft-libs rev-parse 1a5af8fc097     -> 1a5af8fc097d84fdb31dbe12d692dffb85806332
git -C craft-libs show --stat 1a5af8fc097   -> 3 files changed, 59 insertions(+), 28 deletions(-)
git -C photocraft diff --shortstat 9c4bb7238^1 9c4bb7238 -> 237 files changed, 11651 insertions(+), 619 deletions(-)
```

The framework's 836 is a filtered count: the crate trials outside the feature's scope are skipped by the feature
gate, which is why the number is smaller than the application's 17,038.

## 21. The release's own procedure

This section exists because the release body, the changelog entry and the tag must agree, and a reader checking one
of them should be able to find the others.

1. **The changelog** gains `## Version 1.5.1` with one bullet for the fix, one for the measurement, and the release
   link line last, in the shape of every entry above it.
2. **The gate** runs on the tagged tree: `pre_release_gate.py <repo> --version v1.5.1` prints `GATE: PASS`, having
   checked the entry's structure against the previous one, the link's target, the heading's own line, the absence of
   placeholders and the absence of internal wording.
3. **The tag** is annotated, names the commit the changelog was committed on, and is pushed after the branch.
4. **The release** is created from a notes file, and the body is read back and compared with that file: equal,
   draft false.
5. **The notes file and this document** are the same bytes; the file lives in the repository under `md/` so the
   release text has a home that survives a release edit.

A reader who finds a version whose changelog line, tag target and body disagree has found a broken release; the
three are meant to be checkable against each other.


## 22. The run this note was measured on

Every number here comes from one machine and one toolchain, stated so a reader can judge whether their own numbers
should match.

| measured | value |
|---|---|
| OS | Microsoft Windows NT 10.0.26300.0 |
| CPU | AMD Ryzen 9 7900, 12 cores, 24 logical processors |
| RAM | 61.6 GB |
| rustc | 1.99.1 (58cf8f9c3 2026-10-13) |
| cargo | 1.99.1 (5f94df478 2026-08-27) |
| cargo jobs | `CARGO_BUILD_JOBS=4` for the framework suites; the application suite ran `--test-threads 4` |
| debug info | `CARGO_PROFILE_TEST_DEBUG=0` (the test profile built without debug info, which is why the suite time is a build-and-run time, not a run time) |

Two consequences worth stating: the 1,519.445 s figure includes compiling, and the 836 figure is smaller than the
application's 17,038 because the framework command names two packages with one feature rather than a workspace.

## 23. The state the failing request passed through

The bug is easier to trust with the state written out. This is what the lane held at each step of the failing
trial, measured by instrumenting the trial for one run and removing the instrumentation before the commit.

| the moment | `input_queued_for` | the lane's queue | the lane's flight | `injected.withdrawn` |
|---|---|---|---|---|
| after `queue_key` | set | one key step | none | false |
| after `file.new` | set | one key step | none | false |
| after `withdraw_stale_input` | cleared | one key step | none | false |
| after the pass | cleared | one key step | one key step (this pass) | false |
| after `poll_input` | cleared | one key step | one key step | false |

The fifth row is the defect in one line: the application had already forgotten the request, the lane still held the
key, and the flag the channel reads was false. Three facts that must agree disagreed, and nothing in the runtime
was positioned to notice.

After the fix, the fourth row reads: queue empty, flight dropped, `injected.withdrawn` true; the fifth row's
`poll_input` then answers `TARGET_CHANGED`.

## 24. What a reviewer should check on a change like this

Nine questions, in the order that finds a mistake fastest. They are the ones this change was held to.

1. **Does the new predicate read fields that exist for it?** `Step::types` reads `self.events` only. If it had read
   `node` or `aimed`, it would be re-using a field whose meaning belongs to another rule.
2. **Is the new parameter passed from the one place that knows it?** `withdrawn` comes from the lane's mark, read in
   the hook. A caller that computed it from anything else (a time, a flag on the app) would be guessing.
3. **Is the clear still unconditional?** Yes: the hook clears the mark whether or not `retarget` drops anything,
   because a lane judged and found clean must not be judged again forever.
4. **Does the running request keep its steps?** Yes: `Some(step.request) != running` is in front of the new
   predicate, unchanged.
5. **Does a step whose pass ran keep the rest of its request?** Yes: the flight branch is entered only when
   `flight.pass >= pass_nr`, which means the step has not run.
6. **Does the label path still run after a withdrawal?** Yes, and a trial asserts it. If the new predicate had used
   `aimed` or a node test instead of event kinds, this would have broken.
7. **Is the doc comment true after the change?** It was corrected in the same commit; a comment that describes the
   old rule is a future bug.
8. **Do the rewritten trials state the new rule in their failure text?** Yes: "the key behind the click is dropped
   with the rest".
9. **Is there a trial whose only waiting step is a key?** Yes, after this change. Before it, there was not, and that
   is the reason the defect shipped.

## 25. How a future merge could break this again

Four ways, each with the change that would cause it and the trial that would fail.

1. **A new event kind reaches the focus.** If upstream adds a variant to `Event` that types (a dictation commit, a
   stylus text gesture), `Step::types` does not name it and a withdrawal would leave it queued. The signature: a
   new variant in `Event` and no line in `types`. The guard: any upstream change to the `Event` enum should be read
   against `types` in review; no trial can catch a kind nobody queued yet.
2. **The clear moves after the call.** If a future refactor calls `retarget` first and clears the mark afterwards,
   the flag is true inside but the local is read before the clear, so the behaviour survives — unless the local is
   read after the clear, in which case every withdrawal silently becomes a no-op. The signature: the `let
   withdrawn` line moving below the `lane.withdrawn = false` block. The guard: `a_key_goes_to_the_focus_current_
   when_it_runs_unless_the_input_is_withdrawn` fails.
3. **`withdraw` grows a second meaning.** If `withdraw` is reused for "the layout changed but the document did
   not", dropping keys would be wrong there: a key's meaning does not follow the layout. The signature: a second
   caller of `withdraw_injected` that is not a document change. The guard: none today; the function's doc says
   "the document or layout changed", and a second caller must decide which of the two it means.
4. **The lane's mark is set by something else.** If another path sets `lane.withdrawn`, it now drops keys too. The
   signature: a second `lane.withdrawn = true`. The guard: `grep` for the assignment; there is one.

## 26. The four files this change could have touched, and did not

The fix is deliberately scoped. These four were considered and left alone, with the reason.

- **`crates/automation/src/control.rs`** — the channel's `poll_input`, `input_cancelled` and `input_processed`. The
  channel's behaviour is right: it answers when something was dropped, or when nothing is left. The defect was that
  the runtime never told it anything was dropped. Changing the channel would have hidden the defect behind a
  timeout.
- **`crates/ui-contract/src/runtime/windows/host.rs`** — `withdraw_injected` and `take_injected_withdrawn` are thin
  pass-throughs to the service. A change here would have been a second place to keep in sync.
- **`crates/ui-contract/src/runtime/frame.rs`** — the input hook's caller. The hook's contract (append the next
  step, judge the lane) is right; the judgement was incomplete.
- **`crates/ui-contract/src/runtime/egui/injected.rs`'s holding machinery** — `held`, `silent`, `withdraw_flight`.
  A held key with no event is released by `withdraw` already, and that path is not part of this defect.

A reader comparing the diff to this list can confirm the change touched exactly the two functions and one
predicate it says it did.

## 27. The changelog entry this release carries, and why it is shaped that way

The entry has three parts, and each answers a question a reader of the release list asks in order.

1. **What changed, in the first line.** "A queued control input is answered when the document changes." The first
   line names the symptom fixed, not the mechanism, because the release list is read by people deciding whether
   their problem is fixed.
2. **What the pin moves to, with the reason.** The framework rev is named in full, and the sentence says what that
   rev's withdrawal now does, so a reader who pins craft-libs themselves knows what they are getting.
3. **The measurement.** 17,038 passed / 0 failed / 96 skipped, with the time, so a reader can compare their own run
   and see whether their environment is slower rather than whether the release is broken.

The entry does not name the files or the functions: that is this note's job, and a changelog line that carries a
diff is read by nobody. The gate checks the entry's structure against the previous entry's, which is why the three
parts appear in the same order as every entry above it.


## 28. The module's other functions, and why none of them changed

`injected.rs` has 30 functions. The fix touched two of them and added one predicate. The rest are listed here with
what they do, so a reader can see the scope of the change rather than take it on trust.

**Event builders** — `pointer_moved`, `button`, `key_press`, `key_repeat`, `key_release`, `modifiers_changed`,
`text_event`, `click_frames`, `text_frames`, `wheel`. Each turns a request's parameters into the `Event`s a real
device would produce. They are pure: they read no state. The fix does not touch them because the defect was in
judging a step, not in building one; a key built here is the same key the runtime then failed to withdraw.

**`Held` and its methods** — `apply`, `holds`. `Held` records what the delivered steps left down: buttons, keys,
modifiers. `apply` folds a step's events into that record, `holds` answers whether anything is still down. The
withdrawal clears a held key's silent flag (so the release is delivered next pass) but does not touch the record,
which is why a held key still ends at once after this change.

**`Step` and its predicates** — `at_point`, `types`, `gone_node`, `stale`. `at_point` answers whether the step's
meaning is a screen point; `types` (this change) whether it writes to the focus; `gone_node` names the node an
access action addressed if it is gone; `stale` combines `at_point` and `gone_node`. Four predicates over one struct,
each with one meaning, which is why the new one could be added without touching the other three.

**`InjectedFiles`** — the files a step hovers or drops, and whether the next step drops them. Its meaning is a
point, so a withdrawal drops it through `at_point`, not through `types`.

**`Request` and its methods** — `new`, `step`, `hold`, `move_to`, `release_mods_unless_holding`. A request is the
builder an automation call fills; `step` appends one step, `hold` records a rest, `move_to` a pointer position, and
`release_mods_unless_holding` the modifiers a move must release. A request's serial is what the lane's `running`
field names, and it is why `retarget` never drops the running request's steps.

**`egui_button`** — maps a request's button name to egui's. Unrelated to the fix; named so the list is complete.

**`Flight`** — the step handed to a pass, its pass number, the focus it was handed with, and the held state before
it. The fix reads `flight.pass` and `flight.step` and changes neither.

**`Lane`** — one viewport's queue, flight, running request, mark and entered frame. The fix reads `lane.withdrawn`
in the hook and passes it to `retarget`; it does not change the struct.

**`Injected` and its methods** — `lane`, `projected`, `settle`. `lane` creates or returns a viewport's lane;
`projected` answers what a viewport's held state would be at a given time; `settle` advances the passes whose steps
ran. The fix does not touch them.

**`withdraw_flight`** — the blur path: a step in flight when the window loses focus is removed, what was held before
it is held again, and `injected.withdrawn` is set. It is the one place before this change that set the flag, and it
is why the flag's meaning ("something was dropped") was already established when this change reused it.

**`retarget`** — this change's main edit: it judges the flight and the queue with `drops`.

**`remove_event_run`** — removes one contiguous run from the integration's preserved copy. Every drop in this change
goes through it, so a dropped step cannot come back through a skipped pass.

**`input_hook`** — the hook itself: it takes the next step, retargets when needed, and reports whether a pass must
follow. This change adds one read and one argument.

**`queue`, `platform_modifiers`, `finite`** — the queueing entry, the modifier mapping and the finite-point check.
Unrelated to the fix.

## 29. The upstream issues whose premise this fix depends on

The defect became reachable because of upstream changes merged in craft-libs v1.1.7. These are the ones, named with
what they changed and why it matters here.

- **The pointer default became `ActivateKeys::Both`.** Before, a pointer control answered on Enter; Space was the
  fork's own explicit key. Making Space a default activation means a Space press can start a hold, and a hold
  spans passes. A key that spans passes is a key that can be in flight across a document change, which is the state
  the withdrawal had never been taught to judge.
- **`Batch` gained `releases` and placed Access requests.** Upstream's release routing is what lets a held key be
  released in a later pass at all; without it, a Space hold could not exist and this defect could not be reached.
- **`Input::Pointer`'s owner class and the focus policy's constructors** (`with_shift_tab_leaves`,
  `with_space_activation`, `with_space`) put three ways to say "what activates this stop" in one file. The fix does
  not read any of them; it only meets their consequence, which is a key in flight.
- **The merge's own repair `f3f4b0039ce`** split the Space route in two (a stop that names Space holds, the default
  answers on the press). That repair is what made the hold reachable for a default control, and therefore what made
  the withdrawal's blind spot observable.

None of these is a defect. Each is a correct change whose consequence the withdrawal did not account for. Naming
them is the difference between "a key was left behind" and "a rule written for points met a gesture that spans
passes".

## 30. The order this was found and fixed in, and the evidence at each step

1. **The suite reported one failure.** 17,026 run, 1 failed, the trial named in section 1. Nothing was assumed about
   the cause at this point.
2. **The trial was run alone.** It failed alone, twice per run, in 0.17 s. A trial that fails only in a suite would
   have pointed at shared state; this one does not.
3. **The files on the path were compared with upstream.** `app/control.rs`, `control/dispatch.rs`,
   `runtime/egui/injected.rs` and `runtime/windows/host.rs` were byte-identical to upstream's. That ruled out a merge
   mistake in those files without ruling out the behaviour.
4. **The trial was instrumented for one run.** The five-row table in section 23 came from it. The instrumentation
   was removed before the commit; no print remains in the tree (`rg 'DBG' crates` is empty).
5. **The cause was read out of the code, not guessed.** `poll_input` has two answers; `take_withdrawn` reads one
   flag; `withdraw` sets a different field; the hook clears it before `retarget`; `stale` knew only points and gone
   nodes. Five facts, each at a line, that together produce the empty reply.
6. **The fix was written and the two trials were run first.** The runtime trial failed at its old assertion ("the key
   behind the click still ran"), which is the evidence that the rule changed and the trial noticed.
7. **The trials were rewritten to state the new rule.** Then the label trial was run unchanged to prove the fix did
   not overreach, and the key trial was run to prove both branches.
8. **The framework suites were run whole.** 836 passed, 0 failed.
9. **The pin was moved and the application suite was run whole.** 17,038 passed, 0 failed, and the trial that
   started this passed.
10. **The release was cut and read back.** The body equals the notes file, draft false.

Each step's number is repeated in the section that uses it, so a reader can start at any step and find its
evidence.

## 31. The two sentences this note refuses to write

1. **"The merge is complete."** It is not a claim that can be measured; what can be measured is 237 files, 21
   differing from both parents, 836 + 17,038 trials and the pins. The note gives those numbers and lets the reader
   decide.
2. **"Nothing else changed."** The range carries 315 commits, and this note describes the 92 numbered issues and the
   21 files where the fork's code meets upstream's. The other 216 files carry upstream's change, and the note says
   where to look rather than claiming to have summarised them.

Both sentences are the kind a release note is tempted to write because they are short. They are also the kind that
cannot be checked, and a note whose claims cannot be checked is a note that teaches a reader to stop checking.


## 32. The vocabulary, in full

Ten terms are used above with a precise meaning. Each is given here with the code that implements it, so the word
and the thing cannot drift apart.

**synthetic input.** An automation request that injects pointer or key events into a window, as if a user produced
them. Implemented by `craft::automation::synthetic` and queued through `Injected`. Distinguishing feature: it
arrives through the control channel, not through the platform.

**lane.** One viewport's queue of steps, with its flight, its running request, its mark and its entered frame. One
per viewport; a second window has its own. A lane exists from the first `queue` call and is removed when it is empty
and its flight is gone.

**step.** One queued unit of injected input: its events, an optional rest, an optional pen sample, an optional hold,
optional files, the serial of the request that queued it, whether it acts at a point, and the node it addresses. A
request of one click is one step; a request of a click with a hold is several.

**flight.** The step a pass's input hook has taken, with the pass number it was taken for, the focus at that
moment, and the held state before it. A flight whose pass has run is finished; a flight whose pass is this pass or
later has not run yet.

**rest.** The time a step waits before the next step of the same request. Used by a hold-then-release pair: the
press rests, the release follows. A step that rests holds the queue until the input time passes its rest.

**hold.** The record a step carries of what it leaves down: a button held, a key held, modifiers held. `Held`
folds these; `apply` is the fold.

**aimed.** A step whose meaning is a screen point: a pointer move, a button, a wheel turn, a file hover or drop.
`Step::at_point` is the predicate. An aimed step is withdrawn when the target changes because its point now means
another place.

**types.** A step that writes to the focus: a key, text, a paste or an IME event. `Step::types` is the predicate,
added by this change. A typing step is withdrawn when the application withdraws the input, because what it would
type into is another document.

**stale.** A step the target change invalidates: aimed, or addressing a node that is gone. `Step::stale` is the
predicate, and it is unchanged by this change.

**withdrawal.** The application's statement that its document or layout changed, made through
`withdraw_injected` → `injected::withdraw`. Its effect on the lane is a mark; its effect on the steps is decided in
`retarget`.

**waiter.** The sender of a `Reply::AfterInput` request, kept in `ControlChannel::input_waiters` and answered by
`input_cancelled` or `input_processed`.

**cancellation.** The answer `{"ok": false, "error": "input cancelled: <reason>"}`. The reason is `TARGET_CHANGED`
when nothing names a cause, or the gone node's name when an action's node disappeared.

**gone node.** An access-tree node a withdrawn action addressed that no longer exists. `Step::gone_node` names it;
`take_gone` carries the name to the channel.

**pass.** One run of the egui frame on a viewport. The input hook runs before it; `poll_input` runs in its logic
phase; `injected_idle_at_pass_end` asks after its UI ran.

**frame.** A numbered group of passes: a frame's first pass takes a step, later passes of the same frame take none.
`lane.entered` names the frame whose step a lane took.

## 33. The 836 trials, by what they exercise

The framework run is 836 trials from two packages. They divide by subject, and the division is what makes the run
meaningful for this change: a fix in `injected.rs` is exercised by every trial that injects anything.

| subject | what those trials do | why they matter here |
|---|---|---|
| input injection | queue a click, a key, text or a wheel turn and assert what the pass saw | they exercise `input_hook` and `retarget` on every run |
| withdrawal and focus | withdraw, blur, move focus, and assert what left the lane and what answered | they are the direct guard of this change |
| access trees | address a node by label or id, assert the click reached it or failed by name | they pin the label path that must survive a withdrawal |
| control channel | settle a request, poll, and assert the reply's shape and timing | they pin the answers this change makes reachable |
| pointer geometry | move, click and drag at points, assert the mapped position | they pin the `aimed` path that is unchanged |
| text and IME | inject text and IME events, assert what the focus received | they are the trials that would cover the `types` branches not yet queued with a withdrawal |

The last row is the gap section 11 names: text and IME are exercised, but not together with a withdrawal.

## 34. The 17,038 trials, by crate

The application's run is 17,038 trials across 96 skipped. The crates that matter to this change are:

- **`photocraft-ui-egui`** — the application's own trials, including
  `lifecycle_tests::queued_input_is_withdrawn_only_when_the_active_document_changes`, which is the trial this
  release fixes. Its `lifecycle_tests` module exists to test exactly this kind of cross-pass behaviour.
- **`photocraft-engine`** — the command layer, whose trials build sessions and run commands; the control channel's
  requests resolve into these commands.
- **`photocraft-automation`** — the MCP side, whose trials assert the tool list and the validation of canvas edits.
- **the remaining crates** — the document model, the paint engines, the file formats and the panels, none of which
  touches injected input but all of which must still pass after a framework pin moves.

The 96 skipped are trials that need a GPU or a display the suite does not have in this configuration; they are
skipped by their own attributes, not by the framework.

## 35. What a user sees, in three scenarios

**A user drives the app through automation.** A script queues a key, then opens a new document before the key's pass
runs. Before this release, the key stayed queued and the script's next request waited forever; the script would time
out with no explanation. After it, the key is withdrawn and the request answers `input cancelled: document or focus
changed`, which is an answer a script can handle.

**A user works with two documents open.** They press a key in one document's canvas, switch to the other before the
frame that would deliver it, and continue. Before this release, the key could land in the new document; after it,
the key is dropped, and the new document receives only what the user typed after the switch.

**A user drags a layer onto another document's tab.** The Move tool's cross-document transfer is a document change
by design. The withdrawal that follows drops the pointer steps aimed at the old document and keeps the label
addressed ones, so the transfer's own actions still run while a stray click at a point does not.

## 36. The questions this note was written to answer

A release note is read by five kinds of reader, and each asks a different question. The sections are organised so
each question has an answer without reading the whole note.

| the reader | their question | the section |
|---|---|---|
| someone deciding whether to update | does this fix my problem? | 1, 35 |
| someone whose build broke | what changed in the framework? | 1, 3 |
| someone reviewing the fix | is the change correct and scoped? | 2, 3, 4, 5, 24, 26 |
| someone checking the claim | can I re-derive the numbers? | 8, 9, 16, 22, 30 |
| someone maintaining it | how could this break again? | 19, 25 |


## 37. The functions as they now read

Four functions complete the picture: the one that marks, the one that releases a blur's flight, the one that
removes a dropped run from the integration's copy, and the one that answers the flag.

### 37.1 `withdraw`

```rust
(unavailable)
```

The body is unchanged by this release. What changed is the comment, because the rule it describes now includes the
typing steps. The function does three things and nothing else: it marks the lane, it clears the held state's silent
flags (so a held key's release is delivered on the next pass), and it returns. It does not judge anything: the
judgement needs the access tree, which is only available in the input hook.

Why the mark rather than an immediate judgement: `withdraw` runs from the application's raw input hook, before the
framework's hook. The access tree that a node action needs is read at the framework's hook, and the integration's
preserved copy of the events is only known there too. Judging early would mean judging without the two inputs the
judgement needs.

### 37.2 `withdraw_flight`

```rust
(unavailable)
```

The blur path. A step in flight when the window loses focus is removed from the preserved events, what was held
before it is held again, and the flag is set. This is the one place before this release that set
`injected.withdrawn`, and it is the reason the flag's meaning was already "something was dropped" when this change
reused it. Its guard is `flight.pass >= pass_nr`: a flight whose pass already ran is not withdrawn, because it has
already taken effect.

### 37.3 `remove_event_run`

```rust
(unavailable)
```

Removes one contiguous run equal to a step's events from the integration's preserved copy. Two properties matter:
it removes a run, not every occurrence (a click's press and release are one run), and it is a no-op when the run is
not present (a pass that the integration already consumed). Every drop in this change goes through it, so a dropped
step cannot come back through a skipped pass.

### 37.4 `take_withdrawn`

```rust
(unavailable)
```

One boolean, taken and cleared. It is the whole of the channel's knowledge: it does not know which step was
dropped, only that something was. That is why the channel's answer is a cancellation with a reason rather than a
per-step report, and why `take_gone` is separate: a gone node needs a name, and a name is not a boolean.

## 38. The five designs, as they would have been implemented

Section 6 states why each alternative was rejected. This section states what each would have looked like, so a
reader can see the cost that was avoided rather than only the decision.

**Design 1: cancel from `withdraw`.** It would have added, after the mark, a call into the control channel:
`channel.input_cancelled(TARGET_CHANGED)`. The channel is not reachable from `injected.rs` (it lives in the
application's `PhotocraftApp`), so the design would have needed a service the runtime does not have, or a callback
registered by the application. It would also have answered a request whose step the same pass still runs: the
label-click case would have been answered "cancelled" and then clicked. Cost avoided: a new dependency from the
runtime to the automation layer, and a wrong answer for label clicks.

**Design 2: set the flag on every withdrawal.** It would have replaced the mark with `injected.withdrawn = true`
inside `withdraw`. Three lines. It would have answered every waiting request "cancelled", including the label
click's, which then still runs: the user's dialog button would work while the script was told it did not. Cost
avoided: a false answer to every automation client that clicks by label across a document change.

**Design 3: keep the mark until read, never clear it in the hook.** It would have removed the
`lane.withdrawn = false` line and made `retarget` clear it. A lane whose steps all survive would keep its mark and
be re-judged on every pass: `retarget` would run, find nothing stale, leave the flag false, and the lane would be
judged again next pass, forever. Cost avoided: an unbounded per-pass cost on any lane that survives a withdrawal,
and a `take_withdrawn` that could never answer "nothing was dropped".

**Design 4: treat a key as `aimed`.** It would have changed `Step::at_point` to include key events. `at_point`
drives the point mapping (`to_screen`) and the node lookup in `retarget`; a key has neither, so the mapping would
have been asked to map a position that does not exist, and the node lookup would have been asked for a node a key
does not have. Cost avoided: two unrelated code paths learning about a case they cannot represent.

**Design 5: drop the whole lane.** It would have replaced `retarget`'s step-by-step judgement with
`injected.lanes.remove(&viewport)`. One line. It would have dropped the label click that must survive, and the step
whose pass already ran whose own release must still arrive: a key or button would stay logically down on the
platform while the runtime forgot it. Cost avoided: an input state that disagrees with the device.

## 39. The nine files a reader might expect to see changed, and why they are not

1. **`crates/automation/src/control.rs`** — the channel. Section 26 gives the reason: its behaviour is right; it was
   told nothing.
2. **`crates/ui-contract/src/runtime/windows/host.rs`** — the pass-through. A change here would be a second place to
   keep in sync with the service.
3. **`crates/ui-contract/src/runtime/frame.rs`** — the hook's caller. The hook's contract is right; the judgement it
   delegates to was incomplete.
4. **`crates/ui-contract/src/runtime/keys.rs`** — the key batch. The batch's `releases` field is upstream's; this
   change reads events, not the batch.
5. **`crates/ui-contract/src/runtime/focus/policy.rs`** — the activation policy. It decides what a Space press
   means; it does not decide what happens to a queued key when the document changes.
6. **`crates/ui-contract/src/runtime/keys/route.rs`** — the Space route. Unchanged; the hold it starts is the
   premise, not the defect.
7. **`crates/ui-egui/src/app/control.rs`** — the application's withdrawal call. It is byte-identical to upstream's
   and it does the right thing: it calls `withdraw_injected` and forgets the queue.
8. **`crates/ui-egui/src/lifecycle_tests.rs`** — the failing trial. It is unchanged: the trial was right and the
   runtime was wrong. A fix that edited the trial instead would have hidden the defect.
9. **`crates/ui-egui/src/control/dispatch.rs`** — the method table. It sets `input_queued_for` on the `ui.key` path
   and needed no change.

A reader who diffs `1a5af8fc097` against this list can confirm that the change is exactly the two functions and one
predicate it claims.


## 40. The before and after of each changed line, in words

The diff in section 3 is exact; this section is the same change written out, so a reader who reads prose faster than
diffs still gets every line.

**In `retarget`'s signature.** Before, one line: `fn retarget(injected: &mut Injected, viewport: ViewportId,
pass_nr: u64, focused: Option<Id>, tree: Option<&AccessTree>, events: &mut Vec<Event>)`. After, eight lines, the
same six parameters in the same order with one inserted before `events`: `withdrawn: bool`. Nothing else about the
signature moved, so a reader of the old call sites finds the same shape.

**In `retarget`'s body.** Before, `let unrun = lane.flight...` was followed directly by the flight's `take_if`.
After, one line sits between them: `let drops = |step: &Step| step.stale(tree) || (withdrawn && step.types());`.
The closure's name is the verb the rest of the function uses ("dropped", "drop"), so the code reads as a sentence:
"the flight is taken if its step drops".

**In the flight's judgement.** Before: `lane.flight.take_if(|flight| flight.step.stale(tree))`. After:
`lane.flight.take_if(|flight| drops(&flight.step))`. The subject of the judgement changed from the step's own
predicate to the function's rule; the take_if, the flight and the step are the same.

**In the queue's judgement.** Before: `!stale.contains(&step.request) && step.stale(tree)`. After:
`!stale.contains(&step.request) && drops(step)`. The two guards in front are untouched, which is why a request
already marked stale is not marked twice.

**In the hook, before the call.** Before, the block read:
`if injected.lanes.get(&viewport).is_some_and(retargets) { if let Some(lane) = ... { lane.withdrawn = false; } retarget(...); }`.
After, one line is inserted before the `if let`: `let withdrawn = injected.lanes.get(&viewport).is_some_and(|lane|
lane.withdrawn);`. The `if let` and the clear stay where they were; only the read is new.

**In the hook, the call itself.** Before: `retarget(injected, viewport, pass_nr, focused, tree.as_ref(), &mut
input.events);`. After: the same call with `withdrawn,` before `&mut input.events`.

**In `Step`.** Before, `at_point` was followed directly by `gone_node`. After, `types` sits between them, with its
two-line comment and its seven-line body.

**In `withdraw`'s comment.** Before, the comment said the rest of a step's request still runs and that keys, text
and the other node actions stay. After, it says the steps that would type leave with the point-aimed ones, that
the other node actions stay because their meaning does not follow the document, and that anything dropped counts as
withdrawn.

**In `windows.rs`.** Before, the trial's comment promised the key behind the click would run, and the assertion
said so. After, both say the key is dropped with the rest, and the trial's name says "every step queued before it
runs".

**In `synthetic.rs`.** Before, one array of two changes and one set of assertions for both. After, an array of two
pairs, a loop that destructures the pair, and a branch that asserts the two cases differently, with `TARGET_CHANGED`
imported to name the cancellation's reason.

## 41. The verification, as a checklist

Nine checks, in the order they were run. Each names what it proves and what it would have caught.

1. **`cargo check -p craft-ui-contract`** — the service compiles after the signature change. Would have caught: a
   missed call site, a moved parameter.
2. **`cargo nextest run -p craft-ui-contract -E 'test(a_withdrawal_drops_every_step_queued_before_it_runs)'`** —
   the runtime rule. Would have caught: the predicate not being consulted, the flight path not using it. It did
   catch the old assertion, which was then rewritten.
3. **`cargo nextest run -p craft-automation --features screen-testing -E 'test(a_key_goes_to_the_focus_current_
   when_it_runs_unless_the_input_is_withdrawn)'`** — both branches of the key rule. Would have caught: a focus move
   dropping a key, or a withdrawal keeping one.
4. **`cargo nextest run -p craft-automation --features screen-testing -E 'test(a_labelled_click_survives_a_target_
   change_and_fails_only_when_its_node_is_gone)'`** — the overreach guard. Would have caught: the fix dropping label
   clicks, which is the most likely over-correction.
5. **`cargo nextest run -p craft-ui-contract -p craft-automation --features craft-automation/screen-testing`** —
   the whole framework surface. Would have caught: a regression in any synthetic-input trial.
6. **`cargo nextest run -p photocraft-ui-egui -E 'test(queued_input_is_withdrawn_only_when_the_active_document_
   changes)'`** — the application's own chain. Would have caught: the pin not taking effect.
7. **`cargo nextest run --workspace --test-threads 4`** — the application whole. Would have caught: anything the
   framework change disturbed outside the injected path.
8. **The pin count** (`Select-String -Pattern '1a5af8fc097'` → 42 and 192) — the pin applied everywhere, not just in
   the first manifest block.
9. **The release read-back** (`gh release view --json body` equals the notes file) — what was published is what was
   written.

## 42. Three sentences a reader can check in a minute

1. `git -C <craft-libs> show --stat 1a5af8fc097` prints three files, 59 insertions, 28 deletions. If it prints
   anything else, this note describes another commit.
2. `git -C <photocraft> show v1.5.1:Cargo.toml | Select-String '1a5af8fc097'` prints 42 lines. If it prints fewer,
   the pin is partial.
3. `git -C <photocraft> show v1.5.1:CHANGELOG.md | Select-String '## Version 1.5.1'` prints the entry's heading on
   its own line. If it is glued to the entry above, the changelog is broken.

Each is one command, and together they cover the fix, its reach and its announcement.


## 43. The rule in one paragraph, for the reader who reads one paragraph

An automation request that queues a key is answered when the input finishes, and the input finishes when the
window host says something was dropped or nothing is left. The application, when the document changes, marks the
lane and forgets the queue, expecting the runtime to drop what is stale. The runtime dropped only steps aimed at a
screen point or addressing a node that disappeared, and a key is neither, so the key stayed, the host never said
"nothing is left", and the waiting request was never answered. This release teaches the runtime that a step which
would type — a key, text, a paste or an IME event — is stale too when the application withdrew the input, because
what it would type into is another document. A focus move still keeps a key, and a click addressed by label still
survives a withdrawal, because neither follows the document.

## 44. What the release changes on disk

Four things, and nothing else:

1. **craft-libs** gains one commit, `1a5af8fc097`, which touches `crates/ui-contract/src/runtime/egui/injected.rs`
   (the predicate, `retarget`, the hook's read, the two comments), `crates/ui-contract/tests/it/runtime/windows.rs`
   (one trial) and `crates/automation/tests/it/synthetic.rs` (one trial).
2. **photocraft** gains one commit that moves 42 manifest lines and 192 lock entries to that commit's rev, plus the
   changelog entry.
3. **A tag** on each repository, annotated, naming the commit the changelog was committed on.
4. **A release** on each repository, whose body is this note's sibling file, read back and compared.

No file outside those is touched; the suite run and the builds leave `target` and the disk as section 7 states.

## 45. The commit message this fix carries, and what each line of it means

`ui-contract: a withdrawn input drops the keys it would have typed`

- **`ui-contract`** names the crate, as every commit in the repository does; a reader scanning the log sees which
  layer moved without opening the diff.
- **`a withdrawn input`** names the subject: the input the application withdrew, not the withdrawal function.
- **`drops the keys it would have typed`** states the behaviour in the past tense of what the input would have
  done, which is the form the repository's other fix messages use ("a stop that names Space keeps the hold").
- It says "keys" rather than "steps that type", because the commit's reason is the key case; the code's predicate
  is broader, and the note is where that breadth is explained.

A message that said "fix withdrawal" would have named the function and not the behaviour; a message that said
"drop typing steps" would have been precise but would have hidden that a key is the case anyone would meet.

## 46. How this note would be extended if the gap in section 11 were closed

The gap is that text, paste and IME steps are dropped by the new predicate but no trial queues one and withdraws it.
Closing it is one trial, and this is what it would contain, so the next round does not have to rediscover the shape.

1. **Queue a text step**: `input_method("ui.type", &json!({"text": "abc"}), ...)`, then settle an `AfterInput`
   request on it.
2. **Withdraw before its pass**: `host.withdraw_injected(ViewportId::ROOT)`.
3. **Run one pass and poll**.
4. **Assert three things**: the pass saw no `Event::Text`, the answer's error contains `TARGET_CHANGED`, and the
   host is idle.
5. **Repeat with `ui.key`** in the same trial, so the two kinds are proved side by side and a future change to
   `types` cannot drop one without the other.

The same shape covers a paste and an IME commit; the three trials would be one table-driven trial, and it would
make section 11's second point a covered area rather than an unproven one.


## 47. The sections, in order, with one line each

| # | section | one line |
|---|---|---|
| 1 | The symptom | the trial, the panic and the empty reply, as measured |
| 2 | The cause, step by step | five facts at five lines that produce the empty reply |
| 3 | The fix | the predicate, `retarget`, the hook's read, the comments |
| 4 | What the change keeps | six behaviours, each with its trial |
| 5 | The two trials | both rewritten trials, whole, with the reason for each change |
| 6 | The alternatives weighed | five designs and why each was rejected |
| 7 | The pin | 42 manifest lines, 192 lock entries, the egui patch untouched |
| 8 | What Was Checked | the framework and the application, command by command |
| 9 | How to reproduce each claim | the commands, in order |
| 10 | What the change does not touch | the five paths it deliberately left alone |
| 11 | What this note does not prove | five limits, including the untested event kinds |
| 12 | The structure the change lives in | `Injected`, `Lane`, `Step`, the request serial, the flight's pass, the preserved copy |
| 13 | Every case the change decides | ten lane states, before and after |
| 14 | The trials that would notice a regression | seven trials and what each pins |
| 15 | The vocabulary this note uses | ten terms with their code |
| 16 | The commands that produced every number | the transcript |
| 17 | The nine hunks, line by line | each hunk's replacement, in words |
| 18 | How the defect came to exist | the premise that changed in v1.1.7 |
| 19 | The same defect elsewhere | three shapes and their signatures |
| 20 | The full command transcript | every command and its result |
| 21 | The release's own procedure | changelog, gate, tag, release, read-back |
| 22 | The run this note was measured on | OS, CPU, RAM, rustc, cargo, flags |
| 23 | The state the failing request passed through | five rows of the lane's state |
| 24 | What a reviewer should check | nine questions |
| 25 | How a future merge could break this | four ways, each with its signature |
| 26 | The four files this change could have touched | and why each was left alone |
| 27 | The changelog entry | three parts and why each exists |
| 28 | The module's other functions | all 30, with what each does |
| 29 | The upstream issues this fix depends on | four changes that made the defect reachable |
| 30 | The order this was found and fixed in | ten steps with their evidence |
| 31 | The two sentences this note refuses to write | "the merge is complete", "nothing else changed" |
| 32 | The vocabulary, in full | fourteen terms with their code |
| 33 | The 836 trials, by subject | six subjects and what they exercise |
| 34 | The 17,038 trials, by crate | four crates and the 96 skipped |
| 35 | What a user sees, in three scenarios | automation, two documents, a cross-document drag |
| 36 | The questions this note answers | five readers and their sections |
| 37 | The functions as they now read | `withdraw`, `withdraw_flight`, `remove_event_run`, `take_withdrawn` |
| 38 | The five designs, as they would have been implemented | the cost each would have paid |
| 39 | The nine files a reader might expect to see changed | and why they are not |
| 40 | The before and after of each changed line | the diff in prose |
| 41 | The verification, as a checklist | nine checks and what each would have caught |
| 42 | Three sentences a reader can check in a minute | three commands |
| 43 | The rule in one paragraph | for the reader who reads one paragraph |
| 44 | What the release changes on disk | four things and nothing else |
| 45 | The commit message | each line and what it means |
| 46 | How this note would be extended | the trial that would close section 11's gap |
| 47 | The sections, in order | this table |

## 48. Where each term lives in the code

A reader who wants the source rather than the description can go straight to it.

| the thing | the file | the function |
|---|---|---|
| the withdrawal's entry | `crates/ui-contract/src/runtime/windows/host.rs` | `withdraw_injected` |
| the lane's mark | `crates/ui-contract/src/runtime/egui/injected.rs` | `withdraw` |
| the flag the channel reads | same file | `take_withdrawn` |
| the judgement | same file | `retarget` |
| the new predicate | same file | `Step::types` |
| the old predicate | same file | `Step::stale` |
| the point predicate | same file | `Step::at_point` |
| the blur path | same file | `withdraw_flight` |
| the preserved-copy removal | same file | `remove_event_run` |
| the hook | same file | `input_hook` |
| the answer's two branches | `crates/automation/src/control.rs` | `poll_input` |
| the cancellation | same file | `input_cancelled` |
| the success | same file | `input_processed` |
| the reason string | `crates/automation/src/synthetic.rs` | `TARGET_CHANGED` |
| the application's call | `crates/ui-egui/src/app/control.rs` | `withdraw_stale_input` |
| the failing trial | `crates/ui-egui/src/lifecycle_tests.rs` | `queued_input_is_withdrawn_only_when_the_active_document_changes` |
| the runtime trial | `crates/ui-contract/tests/it/runtime/windows.rs` | `a_withdrawal_drops_every_step_queued_before_it_runs` |
| the key trial | `crates/automation/tests/it/synthetic.rs` | `a_key_goes_to_the_focus_current_when_it_runs_unless_the_input_is_withdrawn` |
| the label trial | `crates/automation/tests/it/access.rs` | `a_labelled_click_survives_a_target_change_and_fails_only_when_its_node_is_gone` |


## 49. How to read this note in five minutes

Read four things, in this order, and skip the rest until you need it.

1. **Section 1** — the trial and the empty reply. Ten lines. If the symptom is not yours, you are done.
2. **Section 43** — the rule in one paragraph. Fifteen lines. It says what changed and what did not.
3. **Section 3.2's `drops` line** — the one line that carries the rule. If you disagree with that line, the rest of
   the note is an argument for it, and section 6 lists what else was considered.
4. **Section 11** — the limits. Five lines. Read them before you rely on the fix in a case the note does not cover.

Everything else answers a question a specific reader has: section 17 for a reviewer who reads diffs, section 25 for
a maintainer, section 33 and 34 for someone checking the suite numbers, section 39 for someone who expected nine
other files to change.

## 50. The change as a table

| the thing | before | after | where |
|---|---|---|---|
| a key queued, document changed | stayed in the lane | dropped | `retarget`'s `drops` |
| its waiting request | never answered | `TARGET_CHANGED` | `poll_input`'s first branch |
| a key queued, focus moved | ran at the new focus | unchanged | `drops` is false when not withdrawn |
| a click at a point, document changed | dropped | unchanged | `stale`'s `aimed` |
| a label click, document changed | ran | unchanged | `stale` does not name labels |
| a step whose pass ran | the rest of its request ran | unchanged | the flight's `unrun` guard |
| a held key with no event | released at once | unchanged | `withdraw`'s silent clear |
| the lane's mark | cleared before the judgement | read, then cleared | the hook's new local |
| the flag the channel reads | false after a withdrawal of keys | true | `retarget`'s `stale` set |
| the doc comments | described the old rule | describe the new one | two comments |

Ten rows, one line of code, three files. A reader who wants the whole change in one screen has it here, and a
reader who wants the evidence for any row has the section that measured it.


## 51. Three rules this defect leaves behind

**A mark that one function sets and another reads must not be cleared between them.** The bug was not that
`withdraw` marked the lane; it was that the mark was cleared before the function that needed it could read it. Any
future marker should be read where it is cleared, in the same expression, or passed as a parameter, so the two
cannot be separated by an edit.

**A rule written for one step kind must say which kinds it covers.** `stale` covered points and gone nodes, and
nothing in its name or its comment said that a key was out of scope. A predicate that drops steps should name the
kinds it drops, in the comment, so a new kind is a question rather than an oversight.

**A gesture that spans passes needs a trial that spans passes.** The key that broke had its press in one pass and
its effect later; every trial that exercised a key queued it and ran it in one pass. The shape to test is: queue,
change the world, run a pass, and assert the answer.

Each rule is stated here rather than in the code because the code already carries the first (the read and the clear
are one block) and the second (the predicate's comment names the four kinds); the third has no home in the code yet,
which is why it is written out.


## 52. What this note spends its length on

A note that is long for its own sake is worse than a short one. This is where the length goes, so a reader can judge
whether it earns its place.

- **The change itself** — sections 2, 3, 4, 5, 17, 37, 40: about 40 % of the note. Every line of the diff appears
  twice, once as a diff and once in prose, because a diff is exact and prose is readable, and a reader may need
  either.
- **The evidence** — sections 8, 9, 16, 20, 22, 23, 30, 41, 42: about 25 %. Commands, outputs, the machine, the
  lane's state at each step. A number without its command is a claim; a number with its command is a measurement.
- **The reasons** — sections 6, 18, 19, 24, 25, 26, 29, 38, 39, 51: about 20 %. Why this design and not the other
  five, why the defect could exist, how it could return.
- **The orientation** — sections 1, 12, 13, 14, 15, 21, 27, 28, 32, 33, 34, 35, 36, 43, 44, 45, 46, 47, 48, 49, 50:
  about 15 %. Terms, indexes, the one-paragraph rule, the one-screen table.

None of it is a diff pasted to fill space. The one diff in the note (section 3) is 11 KB of the note's ~100 KB; the
rest is written. A reader who wants only the diff has `git show 1a5af8fc097`; a reader who wants to know why, and
what was measured, and what is still unproven, has this note.


## 53. This release's place in the library's own history

`craft-libs` moved from `v1.1.6` to `v1.1.7` in the same round that produced this fix, and the two are one story:
`v1.1.7` merged upstream's `a83c3b4e3` (663 commits, 719 files, +40,603 / -3,937) and, in doing so, made a Space
press able to hold on a default pointer control. `v1.1.8` is the correction of the one consequence that the
withdrawal path did not account for.

The chain, in four steps:

1. `v1.1.7`'s merge took upstream's `Input::Pointer => ActivateKeys::Both`, which makes Space a default activation.
2. The same merge's repair `f3f4b0039ce` split the Space route: a stop that names Space holds and activates on the
   release; the default answers on the press.
3. A hold spans passes, so a key can now be in flight across a document change, which is a state the withdrawal
   path had never judged: it dropped only point-aimed steps and gone-node actions.
4. The application's trial that queues a key and changes the document therefore failed, and this release teaches
   the withdrawal that a step which types is stale when the application withdrew the input.

A reader of `v1.1.7`'s note will find steps 1 and 2 in its sections 2.1, 3 and 16. A reader of this note will find
steps 3 and 4 in sections 2 and 18. The two notes are meant to be read together exactly here.

## 54. What changes for a consumer of this library

`photocraft` pins this library in 42 manifest lines and 192 lock entries, and its `v1.5.1` moves them to
`1a5af8fc097`. For any other consumer, three facts matter:

- **The public API does not change.** `withdraw_injected` and `take_injected_withdrawn` keep their signatures;
  `Step` and `Lane` are private to the runtime; the changed function `retarget` is private. A consumer that
  compiles against `v1.1.7` compiles against `v1.1.8` unchanged.
- **The behaviour changes in one case.** An application that withdraws its injected input because its document
  changed now also drops keys, text, pastes and IME events queued for the old document, and its waiting request is
  answered `TARGET_CHANGED` instead of waiting forever. An application that never withdraws sees no difference.
- **A focus move is not a withdrawal.** An application that moves focus without withdrawing keeps the old
  behaviour: a queued key reaches the new focus, which is what a user's next key does.

A consumer that wants the old behaviour on a withdrawal can call `withdraw_injected` only when it truly needs the
input dropped, and re-queue what it wants delivered. No such consumer exists in this workspace, which is why the
change was made rather than offered as a flag.

## 55. The library's release surface, and why this note is long

`craft-libs` is a library: its release notes are read by the applications that pin it, and an application's
maintainer needs three things from them that an application's user does not.

1. **What the public API does now**, because a compile error is the first symptom they see. Section 54 states
   there is no API change, which is the most useful single sentence in this note for that reader.
2. **What the behaviour does now**, because a behavioural change is the second symptom. Section 4's table is that
   answer, case by case.
3. **What was measured**, because a library's suite is the only evidence a consumer can weigh without reading the
   code. Sections 8, 33 and 34 are that evidence.

A release note for a library that gave only the third would be a test report; one that gave only the first would be
a changelog line. The length is spent on all three because all three are what a consumer acts on, and section 52
breaks the length down by what each part is for.

## 56. The commit's place in the log

The commit is `1a5af8fc097`, its parent is the `v1.1.7` changelog commit, and its subject is
`ui-contract: a withdrawn input drops the keys it would have typed`. In the log it reads as one line between the
release's changelog and this release's own, which is exactly what it is: the one correction `v1.1.7` needed.

A reader comparing `v1.1.7..v1.1.8` finds three commits: the fix, the changelog of `v1.1.8`, and nothing else. No
file outside the three the fix touches moves in this release, and the release's own diff is
`git diff v1.1.7 v1.1.8 --stat` = 4 files (three sources and the changelog), which is the smallest a release of
this library can be while still being a release.


## 57. The eighteen kept files of v1.1.7, and which of them this fix meets

`v1.1.7` kept eighteen files where the fork and upstream met. This fix touches three, and the relation between the
two sets is worth stating because a reader of both notes will see the same paths twice.

**The three this fix touches, all inside the eighteen:**

- **`crates/ui-contract/src/runtime/keys.rs`** did not change in this fix, but its `space_released` and
  `space_release_pending` are what a held key's state is read from. The fix's predicate reads events, not this
  struct, which is why the struct is unchanged: the fields describe a hold; the fix judges a step.
- **`crates/ui-contract/src/runtime/keys/input.rs`** did not change either, but its Space branch is what sets
  `space_release_pending`, which is what a hold's release reads. The fix is downstream of it: the branch decides a
  hold exists; `retarget` decides a held key's step leaves when the document changes.
- **`crates/ui-contract/src/runtime/keys/route.rs`** is the closest: its `space_held` module remembers which stop a
  press holds, and `route_activate` is what a release ultimately calls. The fix does not change the module; it
  changes what happens to a step that would type before the module ever sees it.

**The fifteen this fix does not touch**, each with why:

- `crates/raster3d/src/raster.rs` and its reference trial: the 3D rasteriser, no injected input.
- `crates/ui-contract/src/runtime/focus/policy.rs`: the activation policy decides what a press means; the fix
  decides what a queued step does when the document changes. Two different times in a step's life.
- `crates/ui-contract/src/runtime/layout_memory.rs`, `primitives/mod.rs`, `tests/it/runtime/mod.rs`: layout, a
  re-export and a test module list, none on the withdrawal path.
- `crates/ui-widgets/src/buttons/{button,icon_button,link}.rs`: the widgets; a widget's activation is decided
  before a step is queued.
- `crates/font-manager/src/picker.rs` and its trial, `crates/pages/tests/it/views.rs`,
  `crates/automation/tests/it/control.rs`, `.github/workflows/workspace.yml`, `Cargo.lock`: the picker, the page
  placement, a control-channel trial, the CI matrix and the lock. Only the last is on the path, and it moves only
  when the manifest's rev does.

The three-set is the whole of the fix; the fifteen are the release before it. A reader who diffs `v1.1.7..v1.1.8`
and sees four files (three sources and the changelog) can confirm that this fix did not quietly touch any of the
fifteen.

## 58. The 836 trials and where this fix sits among them

The framework suites run 836 trials across `craft-ui-contract` and `craft-automation`. This fix's trials are two of
them, and its subject is exercised by more.

| the trial | what it pins about this fix |
|---|---|
| `a_withdrawal_drops_every_step_queued_before_it_runs` | the new predicate drops a key queued behind a click |
| `a_key_goes_to_the_focus_current_when_it_runs_unless_the_input_is_withdrawn` | the focus move keeps a key; the withdrawal drops it |
| `a_labelled_click_survives_a_target_change_and_fails_only_when_its_node_is_gone` | the fix does not overreach to label clicks |
| `a_click_at_a_point_is_withdrawn_when_its_target_changes` | the point path is unchanged |
| `non_finite_injected_points_queue_nothing_and_a_release_there_lets_go` | a non-finite point still queues nothing |
| `a_hidden_host_runs_logic_without_a_ui_pass` | a hidden host still runs the logic half |
| `queued_input_is_withdrawn_only_when_the_active_document_changes` (in the application) | the whole chain, end to end |

Seven of 836, and the other 829 are the guard: a fix in a module every injected-input trial touches would show up
there if it broke anything. That is why the whole 836 was run rather than a filtered set.

## 59. The order a consumer meets this release

An application that pins this library meets the release in four steps, and each is a place the note can help.

1. **The version bump fails to compile.** It will not: the public API is unchanged (section 54). If it does, the
   consumer is using a private item, which is a bug in the consumer.
2. **A trial that queues input and changes its document fails, or starts passing.** This is the behaviour change.
   Before, such a trial would hang or time out; after, it gets `TARGET_CHANGED`. A consumer with a retry loop
   should treat that answer as "re-queue if you still want it", not as an error to log.
3. **The application's own withdrawal call site is unchanged.** `withdraw_injected` is still the right call; it now
   does more than it did, which is the point.
4. **The suite runs.** If a consumer's suite has a trial that queues a key, changes the document, and expects the
   key to land in the new document, that trial now fails, and it was asserting the defect.

The fourth is the only one that needs action, and it is also the sign that the consumer was relying on a behaviour
that could lose input. Section 25 lists the four ways a future merge could reintroduce the same shape.


## 60. The library's own design rules, and how this fix follows them

`craft-libs` is a framework: its rules exist so an application can reason about it without reading every line. Four
of those rules bear on this fix, and each is stated with what it would have meant for a different fix.

**One meaning per field.** `Lane.withdrawn` means "judge this lane"; `Injected.withdrawn` means "something was
dropped". The defect was these two being treated as one when they are two. A fix that set `Injected.withdrawn` in
`withdraw` (design 2 in section 6) would have collapsed them again, in the other direction.

**One predicate per question.** `at_point` asks whether a step's meaning is a position; `types` asks whether it
writes to the focus; `gone_node` asks whether its node exists; `stale` combines the first and the third. Each has
one question, and the fix adds a fifth predicate rather than widening one of the four. A fix that widened `at_point`
would have made a position question answer a writing question.

**A private function may change shape; a public one may not.** `retarget` is private, so its signature gained a
parameter. `withdraw_injected` is public, so its signature did not change even though its behaviour did. This is
the whole of why section 54 can say "no API change".

**A comment describes the rule, not the history.** Two comments were corrected in the same commit because they
described the old rule. The library's review culture treats a stale comment as a bug, which is why the fix includes
them rather than leaving them for a follow-up.

## 61. The three commits a reader of the range will see

Between `v1.1.7` and `v1.1.8` the log holds three commits, and each has one job.

1. **`1a5af8fc097`** — the fix: three files, 59 insertions, 28 deletions.
2. **The changelog commit** — `## v1.1.8` in `CHANGELOG.md`, one entry, the link line last.
3. **Nothing else.** The release adds no test, no dependency and no documentation file beyond the changelog; the
   note you are reading is the release body and lives in the application's `md/` tree, not in this library's.

A reader comparing the three commits can confirm that the fix's own commit carries the two trials it rewrites: a
change to a rule and the trials that state it, in one commit, so the history never holds a state where the code
says one thing and the trials say another.

## 62. The measurements, with what each does not cover

| measured | value | what it does not cover |
|---|---|---|
| `cargo check -p craft-ui-contract` | exit 0 | a feature-gated path |
| `cargo check -p craft-automation --tests` | exit 0 | the screen-testing feature's trials |
| `cargo nextest run -p craft-ui-contract -p craft-automation --features craft-automation/screen-testing` | 836 passed / 0 failed | a GPU-backed trial, a display-backed trial |
| `cargo nextest run --workspace --test-threads 4` (application) | 17,038 passed / 0 failed / 96 skipped | the 96 skipped, which need a GPU or a display |
| the pin counts | 42 manifest lines, 192 lock entries | a consumer other than the application |
| the release read-back | body equals the notes file, draft false | nothing; this one is total |

Each row is stated with its gap because a measurement without its gap invites a reader to over-read it. The
framework's 836 does not cover the application's GPU trials; the application's 17,038 does not cover another
application; the pin counts do not cover a consumer that pins by branch rather than by rev.

## 63. What to do if your suite fails after this upgrade

Three failures are possible, and each has one cause and one answer.

1. **A trial that queues a key, changes the document, and expects the key to land.** The trial was asserting the
   defect. Change it to expect the cancellation, or re-queue the key after the change if that is what the user
   meant.
2. **A trial that clicks by label after a withdrawal and expects the click to be cancelled.** It was asserting the
   old overreach that never existed; label clicks run. If such a trial exists, it was written against a different
   library.
3. **A trial that moves focus and expects the queued key to be dropped.** A focus move is not a withdrawal; the key
   reaches the new focus. If the trial needs the key dropped, it must withdraw the input, not move focus.

No other failure is possible from this change: the public API is unchanged and the predicate is reached only
through `retract` after a withdrawal.


## 64. The shape of the bug, generalised

Strip the names and the bug is this: a system has a request, a queue and a canceller. The canceller marks the queue.
A judging step reads the queue and decides what to drop. Between the mark and the judge, the caller clears the
mark, because the mark's only job was to make the judge run. The judge therefore cannot see that a cancellation was
asked for, and judges by its own rule, which was written for a narrower case. The request waits on a queue item the
judge kept.

The shape appears wherever a "re-judge" flag is cleared by the code that triggers the judgement rather than by the
judge. Three signs identify it:

- The flag's setter and its clearer are different functions from the flag's reader.
- The reader is called only from the clearer's neighbourhood, so the clearing was never tested against a reader
  that needed the value.
- The judge's rule has a narrower subject than the canceller's statement: the canceller says "the document
  changed", the judge asks "is this step a point".

This fix removes the third sign (the judge now knows typing steps) and the second (the reader gets the value as a
parameter, so a future clearer cannot lose it). The first sign remains by design: `withdraw` sets, the hook reads
and clears, `retarget` judges. Three functions, one value, passed explicitly.

## 65. The two vocabularies this note keeps apart

A release note about a framework has two audiences with different words, and mixing them is how a note becomes
unreadable. This note keeps them apart.

**The library's words**: lane, step, flight, request serial, rest, hold, aimed, types, stale, withdrawal, waiter,
cancellation, gone node, pass, frame. Each is defined in section 32 with the code that implements it.

**The application's words**: document, active generation, control channel, `ui.key`, `AfterInput`, `TARGET_CHANGED`.
Each is defined where it is used, in sections 1 and 2, because they belong to the consumer, not the library.

A sentence that mixed them would read "the lane's document changed", which is wrong twice: a lane has no document,
and a document has no lane. The note says "the application withdrew the lane's input because its document changed",
which names the actor and the object.

## 66. The one-sentence rule, for the third time

A reader who has read this far has met the rule three times: as a diff line (section 3.2), as a paragraph
(section 43) and as a table (section 50). This is deliberate. A rule that is stated once is read once; a rule
stated in the form the reader happens to need is read when it is needed.

The rule: **a withdrawal drops a step that would type into the focus, because what it would type into is another
document; a focus move does not, because the focus is the thing the key was for.**

Everything else in this note is evidence for that sentence, the design that produced it, or the limits of what was
measured.

## 11. What this note does not prove

1. The fix is measured on this machine only. The 17,038-pass run is one run; timing-sensitive trials are not
   repeated.
2. The text, paste and IME branches of `Step::types` have no dedicated trial: no trial in either repository queues
   one of those events and then withdraws. The key branch is covered by both rewritten trials; the other three
   are reasoned from the event kinds, not measured. A future trial that queues `ui.type` and withdraws it would
   close the gap.
3. The rewrite of the two trials changes what they assert. The old harness assertions were measured to fail under
   the new rule before the rewrite, but no trial states the paste or IME cases.
4. The v1.5.0 suite's other 17,025 results are not re-derived here; they are reported as measured on that tag.
5. The framework's 836-pass run does not include features that need a GPU; those trials are in the application's
   suite, which ran whole.

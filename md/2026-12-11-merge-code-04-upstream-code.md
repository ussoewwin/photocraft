# 04 — the upstream code that forced each answer

## `crates/color-transform/src/space.rs:196-198` — the only conflict

Upstream `8d5b409655` kept the helper's shape and renamed its binding. The merged tree reads:

```rust
fn close(a: &Mat3, b: &[[f64; 3]; 3], tol: f64) {
    for (i, row) in a.0.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
```

The fork's side of the conflict was the same loop with `cell` — an earlier uptake of the same upstream change through `upstream/next`. Because the binding is local to the helper and no assertion differs, the answer is upstream's text. Anything else would leave the fork carrying a two-word difference against a file it otherwise shares whole.

## `crates/craft/src/egui_fork.rs:6` — the rev every app patches to

```rust
pub const REV: &str = "c81dc5608eb54a4c3ab3894ac1bc4401a1c1befe";
```

The crates facade names the egui fork revision once; `[patch.crates-io]` in a host app must name the same revision or the app compiles two egui trees. `fd9dda9600` ("Update egui pin for immediate viewport repaint fixes") and `cc975aa3af` ("Update winit for menu key release events") are why photocraft's pins moved in this round rather than staying at `c4550042e0` / `3fd7ae6476`.

## `Cargo.toml:352` — the winit the egui fork is built with

```toml
winit ={ git = "https://github.com/storytold/winit.git", rev = "e5ef8d206d4534296b198ea1299011910e785874" }
```

`crates/craft/src/egui_fork.rs` also records the commit of `WINIT_GIT` that includes `with_tool_window` for egui-winit at `REV`; an app that picks another winit rev links two windowing stacks.

## `crates/print/src/windows.rs` — the GDI route the print tests now cover

`c9f6310994` chooses the GDI raster route for a Windows job before the job is sent, and `be2e7e1eb0` moves `winprint` to `ec999443` with the GDI PDF printer. Upstream updates its own print tests in the same range (`c9f6310994`, `8741bdac41`); the fork makes no edit of its own and the suites pass over the new route — the workspace suite above is the evidence.

## Why these citations matter to a release reader

The three rev lines are what makes a build reproducible: a reader who checks out `0b16064e66`, reads `egui_fork::REV` and the winit pin, and copies both into a host app's `[patch.crates-io]` gets the tree the suites ran on. The conflict resolution in `space.rs` is the only place this round where a fork line had to be given up, and it is a local binding name, not behaviour.

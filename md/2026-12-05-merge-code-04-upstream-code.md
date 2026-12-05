# 2026-12-05 v1.5.6 Code-Level Resolution Notes

## `Cargo.toml` and `Cargo.lock`

**Upstream trigger.** `Cargo.toml:15` upstream names
`craft = { git = "https://github.com/storytold/craft-libs", rev = "69c746e9a8e2865d1664fe498b141790cf0da77b", default-features = false }`.

**Why upstream's value cannot be kept.** The fork's `photocraft` carries behaviour that only exists
in the fork's `craft-libs` (`bd781e62f8`): the Space-key Hand tool, the AccessKit pruning, the
remembered printer, and the CJK font naming. Building against upstream's `craft-libs` would compile,
but the fork's own code would call APIs that upstream does not have.

**Resolution.** All 44 references are repointed to `ussoewwin/craft-libs` at `bd781e62f8` and the
lock is regenerated. `egui` stays at `399fc6e0ea65059e37de680f11ebbd177bf7d4ff`, which is exactly
`craft::egui_fork::REV`:

```rust
// craft-libs/crates/craft/src/egui_fork.rs:6
pub const REV: &str = "399fc6e0ea65059e37de680f11ebbd177bf7d4ff";
```

**What a revert would break.** The earlier state of this tree mixed revisions - 5 references at
`a27c5c7d8e` and 39 at `49164d2a34` - and cargo built two copies of the same crates, producing 62
type errors (`unresolved import craft::ui`, `mismatched types`) before a single test could run.

## `crates/ui-egui/src/dialogs/image_processor_ui/settings.rs`

**Upstream trigger.** `settings.rs:161`:

> A strict read rejects bare ampersands only with a generic syntax error, so a lenient pass names

and `settings.rs:165`:

```rust
let lenient = Options { strict: false, ..*options };
```

**Why the fork's earlier code no longer works.** The newer `craft_xml` refuses a bare `&` before it
yields an event span, so the fork's `Err(craft_xml::Error::Syntax { at, .. })` arm is never reached
and the form would report `Could not read Image Processor settings: ...` instead of naming the
ampersand. Upstream had already solved this by reading leniently first.

**Resolution.** Upstream's file is taken verbatim. The upstream trial
`malformed_and_cancelled_picks_leave_the_form_unchanged`
(`crates/io/tests/../dialogs/image_processor_settings_tests.rs:254`) asserts
`ui.status.contains("unescaped ampersand")` and passes.

## `docs/parity-checklist.md` and `docs/scorecard.md`

**Upstream trigger.** `docs/parity-checklist.md:5` and `docs/scorecard.md:14`:

> **671 of 671 menu items live (100.0%).**

**Resolution.** Both tables are upstream's regenerated output. The fork's own numbers (670 of 670)
are one item behind, and `cargo xtask ci lint` compares the committed scorecard against a freshly
generated one, so a stale table fails the gate with
`docs/scorecard.md is stale: run 'cargo xtask scorecard' and commit the result`.

## `crates/io/tests/it/psd_import_file.rs`

**Upstream trigger.** `psd_import_file.rs:296`:

```rust
let started = started_rx.recv_timeout(Duration::from_secs(10));
```

**What the fork tried and why it was wrong.** The fork added a module-level mutex so the three
`*_with_engine_held` cases would not hold the process-wide text engine lock at the same time. The
real cause was parallelism: `cargo test` defaults to one thread per CPU, and with the whole binary
running at once the ten-second bound expired, so the trial failed with
`no-type native PSD waited for the held text engine` (`psd_import_file.rs:322`). The serialisation
did not address it.

**Resolution.** The upstream file is restored byte for byte (`5a9eb99bb5`), and the pipeline pins
`RUST_TEST_THREADS=4` for every stage - the same parallelism the workspace suites already use.
`cargo test --release -p photocraft-io --features corpus,heif --test it -- --test-threads=4` reports
`700 passed / 0 failed`, and the corpus stage is green without any change to the upstream trial.

## Fork code kept untouched

The 14 files listed in the inventory differ from both parents on purpose: they carry the fork's own
behaviour (canvas policy, move tool, options bar, menus, install command ids and the retouch bar)
and the mechanical two-sided audit reports `lost_fork=0` for both repositories.

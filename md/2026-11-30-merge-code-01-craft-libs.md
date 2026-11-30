# craft-libs, the fork's code in the 2026-11-30 merge

## Scope

This document records every place where the merge of `upstream/main` into the fork's `main` produced a
file that matches **neither** parent, and every file the fork changed **after** the merge as a repair.
Everything else in the merge is upstream's own text, carried unchanged.

| item | value |
|---|---|
| merge commit | `a50d1e53d` (`Merge remote-tracking branch 'upstream/main'`) |
| first parent (the fork before the merge) | `a50d1e53d^1` |
| second parent (upstream) | `a50d1e53d` |
| upstream range merged | `582a88f06..f6aeb6b15`, 61 commits, of which 45 are change commits (the rest are merges) |
| files the merge touched | 81 |
| files that differ from both parents | 3 (`Cargo.lock`, `crates/nightly/src/validate.rs`, `crates/ui-contract/src/runtime/layout_memory.rs`) |
| repair commit after the merge | `36ec57161` (2 files, 27 deletions) |

The isolation test that produced the "3": for each path the merge touched, compare the merge's copy with
`a50d1e53d^1:<path>` and with `a50d1e53d:<path>`; a path equal to neither is the fork's own answer.

```powershell
git -C D:\USERFILES\GitHub\craft-libs show a50d1e53d^1:<path>
git -C D:\USERFILES\GitHub\craft-libs show a50d1e53d^2:<path>
git -C D:\USERFILES\GitHub\craft-libs show a50d1e53d:<path>
```

## The three files

### `crates/nightly/src/validate.rs`

**Role.** The nightly profile-root validator: it refuses a data directory that overlaps an installed
application's directories, and it resolves the platform's storage roots from the environment.

**The diff, verbatim** (`a50d1e53d^1` -> `a50d1e53d`):

```diff
diff --git a/crates/nightly/src/validate.rs b/crates/nightly/src/validate.rs
index e732bb5ab..5d4c13fdf 100644
--- a/crates/nightly/src/validate.rs
+++ b/crates/nightly/src/validate.rs
@@ -6,7 +6,6 @@ use std::time::{SystemTime, UNIX_EPOCH};
 
 use crate::env::{Env, SystemEnv};
 use crate::error::ProfileError;
-use crate::protocol::non_empty_abs_env;
 
 #[cfg(not(target_os = "windows"))]
 use crate::protocol::nightly_flatpak_id;
@@ -59,7 +58,7 @@ pub(crate) fn validate_and_prepare_root_with(
     check_portable_markers(spec, exe_path)?;
     check_no_symlink_components(root)?;
 
-    let forbidden_roots = collect_forbidden_roots(spec, env, exe_path);
+    let forbidden_roots = collect_forbidden_roots(spec, env, exe_path)?;
     check_forbidden_overlaps(root, &forbidden_roots)?;
 
     let canonical = create_and_harden_root(root)?;
@@ -152,9 +151,9 @@ fn check_no_symlink_components(root: &Path) -> Result<(), ProfileError> {
     Ok(())
 }
 
-fn collect_forbidden_roots(spec: &AppProfileSpec, env: &dyn Env, exe_path: Option<&Path>) -> Vec<PathBuf> {
+fn collect_forbidden_roots(spec: &AppProfileSpec, env: &dyn Env, exe_path: Option<&Path>) -> Result<Vec<PathBuf>, ProfileError> {
     let mut forbidden = Vec::new();
-    let bases = stable_os_base_dirs(env);
+    let bases = stable_os_base_dirs(env)?;
     for base in &bases {
         for &name in spec.stable_dir_names {
             if !name.is_empty() {
@@ -178,30 +177,46 @@ fn collect_forbidden_roots(spec: &AppProfileSpec, env: &dyn Env, exe_path: Optio
     }
 
     forbidden.extend(spec.extra_forbidden_roots.iter().cloned());
-    forbidden
+    Ok(forbidden)
 }
 
-fn stable_os_base_dirs(env: &dyn Env) -> Vec<PathBuf> {
+/// Missing optional settings use the platform defaults, but an explicit nonempty setting
+/// must resolve to an absolute directory boundary rather than being silently dropped.
+#[cfg(any(unix, windows))]
+fn configured_boundary(env: &dyn Env, key: &'static str) -> Result<Option<PathBuf>, ProfileError> {
+    let Some(value) = env.var_os(key).filter(|v| !v.is_empty()) else { return Ok(None) };
+    let path = PathBuf::from(value);
+    if !path.is_absolute() || path.components().any(|part| matches!(part, Component::ParentDir)) {
+        return Err(ProfileError::InvalidStableBoundary(key));
+    }
+    Ok(Some(path))
+}
+
+#[cfg(any(unix, windows))]
+fn required_boundary(env: &dyn Env, key: &'static str) -> Result<PathBuf, ProfileError> {
+    configured_boundary(env, key)?.ok_or(ProfileError::MissingStableBoundary(key))
+}
+
+fn stable_os_base_dirs(env: &dyn Env) -> Result<Vec<PathBuf>, ProfileError> {
     let mut bases = Vec::new();
 
     #[cfg(all(unix, not(target_os = "macos")))]
     {
         for key in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_STATE_HOME"] {
-            if let Some(dir) = non_empty_abs_env(env, key) {
+            if let Some(dir) = configured_boundary(env, key)? {
                 bases.push(dir);
             }
         }
-        if let Some(home) = non_empty_abs_env(env, "HOME") {
-            bases.push(home.join(".config"));
-            bases.push(home.join(".local").join("share"));
-            bases.push(home.join(".cache"));
-            bases.push(home.join(".local").join("state"));
-        }
+        let home = required_boundary(env, "HOME")?;
+        bases.push(home.join(".config"));
+        bases.push(home.join(".local").join("share"));
+        bases.push(home.join(".cache"));
+        bases.push(home.join(".local").join("state"));
     }
 
     #[cfg(target_os = "macos")]
-    if let Some(home) = non_empty_abs_env(env, "HOME") {
-        let library = home.join("Library");
+    {
+        let library = required_boundary(env, "HOME")?.join("Library");
         bases.push(library.join("Application Support"));
         bases.push(library.join("Caches"));
         bases.push(library.join("Preferences"));
@@ -210,11 +225,13 @@ fn stable_os_base_dirs(env: &dyn Env) -> Vec<PathBuf> {
     #[cfg(target_os = "windows")]
     {
         for key in ["APPDATA", "LOCALAPPDATA"] {
-            if let Some(dir) = non_empty_abs_env(env, key) {
-                bases.push(dir);
-            }
+            bases.push(required_boundary(env, key)?);
         }
-        if let Some(profile) = non_empty_abs_env(env, "USERPROFILE") {
+        // App specifications also use these configured roots for installed applications.
+        for key in ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"] {
+            let _ = configured_boundary(env, key)?;
+        }
+        if let Some(profile) = configured_boundary(env, "USERPROFILE")? {
             let app_data = profile.join("AppData");
             bases.push(app_data.join("Roaming"));
             bases.push(app_data.join("Local"));
@@ -224,7 +241,7 @@ fn stable_os_base_dirs(env: &dyn Env) -> Vec<PathBuf> {
     #[cfg(not(any(unix, target_os = "windows")))]
     let _ = env;
 
-    bases
+    Ok(bases)
 }
 
 fn check_forbidden_overlaps(candidate: &Path, forbidden_roots: &[PathBuf]) -> Result<(), ProfileError> {
@@ -556,6 +573,8 @@ mod tests {
     use crate::env::TestEnv;
     use crate::error::ProfileError;
     use crate::validate::{AppProfileSpec, validate_and_prepare_root_with};
+    #[cfg(any(unix, windows))]
+    use crate::validate::{configured_boundary, required_boundary, stable_os_base_dirs};
 
     static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);
 
@@ -636,6 +655,32 @@ mod tests {
         }
     }
 
+    #[cfg(any(unix, windows))]
+    #[test]
+    fn stable_boundary_environment_lookup_distinguishes_required_and_optional() {
+        let tmp = TempDir::new("stable-boundaries");
+        let configured = tmp.path().join("base");
+        let env = TestEnv::new().with_var("BASE", &configured);
+        assert_eq!(required_boundary(&env, "BASE").expect("configured base"), configured);
+        assert_eq!(configured_boundary(&env, "OPTIONAL").expect("unset optional base"), None);
+        assert!(matches!(required_boundary(&env, "REQUIRED"), Err(ProfileError::MissingStableBoundary("REQUIRED"))));
+    }
+
+    #[cfg(any(unix, windows))]
+    #[test]
+    fn platform_storage_boundary_defaults_are_available() {
+        let tmp = TempDir::new("platform-defaults");
+        let home = tmp.path().join("home");
+        let env = test_env_with_home(&home);
+        let dirs = stable_os_base_dirs(&env).expect("platform bases");
+        #[cfg(all(unix, not(target_os = "macos")))]
+        assert!(dirs.contains(&home.join(".local/share")));
+        #[cfg(target_os = "macos")]
+        assert!(dirs.contains(&home.join("Library/Application Support")));
+        #[cfg(windows)]
+        assert!(dirs.contains(&home.join("AppData/Local")));
+    }
+
     #[test]
     fn valid_profile_root_is_created_and_hardened() {
         let tmp = TempDir::new("valid");
@@ -667,8 +712,13 @@ mod tests {
             validate_and_prepare_root_with(Path::new("relative/profile"), &spec, &env, None),
             Err(ProfileError::RelativeProfileRoot(_))
         ));
+        // On Windows `tmp.path()` is a verbatim `\\?\` path, and `PathBuf::push` of `..` onto one pops
+        // the last component, so the traversal is appended to the path text instead.
+        let sep = std::path::MAIN_SEPARATOR_STR;
+        let mut traversal = tmp.path().as_os_str().to_owned();
+        traversal.push(format!("{sep}a{sep}..{sep}b"));
         assert!(matches!(
-            validate_and_prepare_root_with(&tmp.path().join("a").join("..").join("b"), &spec, &env, None),
+            validate_and_prepare_root_with(Path::new(&traversal), &spec, &env, None),
             Err(ProfileError::ParentTraversalInProfileRoot(_))
         ));
         #[cfg(unix)]
```

**What each hunk does.**

1. `collect_forbidden_roots` returns `Result<Vec<PathBuf>, ProfileError>` instead of `Vec<PathBuf>`, and
   its caller in `validate_and_prepare_root_with` propagates with `?`. A boundary that cannot be
   resolved now stops the validation instead of being dropped from the forbidden list.
2. `use crate::protocol::non_empty_abs_env;` goes: the helper it named is replaced by
   `configured_boundary` / `required_boundary` in this file.
3. `stable_os_base_dirs` returns `Result<Vec<PathBuf>, ProfileError>` and calls the new helpers:
   `configured_boundary` returns `Ok(None)` for an unset or empty variable and
   `Err(ProfileError::InvalidStableBoundary(key))` for a relative path or one containing `..`;
   `required_boundary` turns the `None` into `Err(ProfileError::MissingStableBoundary(key))`.
   On unix `HOME` is required, on macOS `HOME` is required, on Windows `APPDATA` and `LOCALAPPDATA` are
   required and `ProgramW6432` / `ProgramFiles` / `ProgramFiles(x86)` are validated when set.
4. Two tests are added: the required/optional distinction, and the platform defaults per target.
5. The traversal test builds its `..` path as text rather than with `PathBuf::push`, because on Windows
   `tmp.path()` is a verbatim `\\?\` path and `push("..")` pops the last component instead of adding
   one. **This is the fork's hunk** and the reason the file differs from both parents: upstream rewrote
   the resolver, the fork had already fixed the test for verbatim paths, and the merge kept both.

**If this were reverted / How it is checked.** Reverting the `Result` change restores a silently dropped
boundary: `validate_and_prepare_root_with` would accept a profile root inside `%APPDATA%` when
`APPDATA` is malformed. Reverting the test hunk makes `parent_traversal_in_profile_root_is_refused`
fail on Windows only, because the constructed path no longer contains `..` as a component.

```powershell
cargo test -p craft-nightly --lib validate
cargo clippy -p craft-nightly --all-targets -- -D warnings
```

### `crates/ui-contract/src/runtime/layout_memory.rs`

**Role.** The UI runtime's per-pass layout memory: it stores what a block measured last pass (its size,
its control's baseline) so the next pass can place labels before the control is measured.

**The diff, verbatim** (`a50d1e53d^1` -> `a50d1e53d`):

```diff
diff --git a/crates/ui-contract/src/runtime/layout_memory.rs b/crates/ui-contract/src/runtime/layout_memory.rs
index 3982c2645..bceeb5c74 100644
--- a/crates/ui-contract/src/runtime/layout_memory.rs
+++ b/crates/ui-contract/src/runtime/layout_memory.rs
@@ -545,6 +545,21 @@ pub(crate) fn note_typical(ctx: &Context, kind: Id, size: Vec2) {
     });
 }
 
+/// Stores `baseline`, the distance from the top of the control of the labeled row `row` to its first baseline, for the
+/// next pass's label placement. With the control's `size`, it also notes the baseline for the first appearance of
+/// later rows with a control of that size ([`control_baseline_kind`]).
+pub(crate) fn record_control_baseline(ctx: &Context, row: Id, size: Option<craft_theme::ControlSize>, baseline: f32) {
+    record(ctx, crate::runtime::memory::sub(row, "baseline"), Vec2::new(0.0, baseline));
+    if let Some(size) = size {
+        note_typical(ctx, control_baseline_kind(size), Vec2::new(0.0, baseline));
+    }
+}
+
+/// The key the baselines of the controls of `size` are noted under ([`typical`]).
+pub(crate) fn control_baseline_kind(size: craft_theme::ControlSize) -> Id {
+    crate::runtime::memory::unique(("label control baseline", size))
+}
+
 /// This pass placed the block `id` by `size`, which it took from elsewhere (a block of the same kind, [`typical`]),
 /// where the entry under `id` holds no size yet: [`record`] compares the real size with `size`, as it compares a size
 /// from the last pass, so a first appearance that measures what the placement assumed asks no discard pass. It
```

**What each hunk does.**

1. The merge added `record_control_baseline` and `control_baseline_kind` — upstream's names for the pair
   the fork's file still called `record_baseline` and `baseline_kind`. The merge kept both pairs, because
   the fork's copy and upstream's rename sit at different offsets and git treated them as separate
   additions.

**The repair, verbatim** (`a50d1e53d` -> `36ec57161`):

```diff
diff --git a/crates/ui-contract/src/runtime/layout_memory.rs b/crates/ui-contract/src/runtime/layout_memory.rs
index bceeb5c74..02f6ca0ef 100644
--- a/crates/ui-contract/src/runtime/layout_memory.rs
+++ b/crates/ui-contract/src/runtime/layout_memory.rs
@@ -513,25 +513,6 @@ pub(crate) fn typical(ctx: &Context, kind: Id) -> Option<Vec2> {
     with(ctx, &moment, |memory| memory.typical.get(&kind).and_then(|typical| typical.now))
 }
 
-/// Notes `size` as what a block of `kind` recorded, for the passes after this one ([`typical`]). A measuring run notes
-/// nothing. A replay of the run keeps the note ([`keep`]).
-/// Stores the distance from the top of the control of `size` of the row `id` to its first baseline, for the
-/// next pass's label placement, and for the first appearance of later rows with a control of `size`.
-///
-/// It sits here rather than beside the label placement because the access scope records a row's baseline at
-/// the container's report step, which is the runtime's own layer.
-pub(crate) fn record_baseline(ctx: &Context, id: Id, size: Option<craft_theme::ControlSize>, baseline: f32) {
-    record(ctx, crate::runtime::memory::sub(id, "baseline"), Vec2::new(0.0, baseline));
-    if let Some(size) = size {
-        note_typical(ctx, baseline_kind(size), Vec2::new(0.0, baseline));
-    }
-}
-
-/// The memory key of a control size's typical baseline.
-pub(crate) fn baseline_kind(size: craft_theme::ControlSize) -> Id {
-    crate::runtime::memory::unique(("label control baseline", size))
-}
-
 pub(crate) fn note_typical(ctx: &Context, kind: Id, size: Vec2) {
     if !real(ctx) {
         return;
```

**What each hunk does.**

1. The fork's `record_baseline` and `baseline_kind` are removed: after the merge nothing called them
   (`rg -n "record_baseline|baseline_kind" crates/ui-contract/src` finds only the new names), and
   `cargo clippy -- -D warnings` failed with `function 'record_baseline' is never used` and
   `function 'baseline_kind' is never used`.
2. The removal also drops the doc block the merge had concatenated onto `record_baseline`: the merge had
   put upstream's `note_typical` paragraph directly above the fork's `record_baseline` paragraph, so the
   surviving function carried a first paragraph that described something else.

**If this were reverted / How it is checked.** Restoring the pair restores two dead functions and the
warning above; the clippy step of `cargo xtask ci lint` fails on the first warning, which is the count
`2 errors` in the run before the repair.

```powershell
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run -p craft-ui-contract
```

### `Cargo.lock`

Not code: the lock takes the merge's dependency set and is regenerated by cargo. It differs from both
parents because the fork pins its own `craft-libs` revision in some workspace members while upstream
pins `f0f9bb38`. Measured after the merge: `cargo fetch` rewrote it with no manual edit, and
`cargo check --workspace --all-targets` exits 0 with `--locked` accepted by `cargo xtask ci lint`.

```powershell
cargo fetch
git -C D:\USERFILES\GitHub\craft-libs diff --stat a50d1e53d^1 a50d1e53d -- Cargo.lock
```

## The repair commit

`36ec57161` is `merge repairs: the baseline helpers upstream now owns, and the exception its derive retired`:
2 files, 27 deletions, no insertions.

### `design/exceptions/craft-ui-patterns/presets.toml`

**Role.** The design-lint exception table: each entry allows one marker in one file, with a count the
linter verifies.

**The diff, verbatim** (`a50d1e53d` -> `36ec57161`):

```diff
diff --git a/design/exceptions/craft-ui-patterns/presets.toml b/design/exceptions/craft-ui-patterns/presets.toml
index 13cb81940..88f56e78b 100644
--- a/design/exceptions/craft-ui-patterns/presets.toml
+++ b/design/exceptions/craft-ui-patterns/presets.toml
@@ -1,9 +1 @@
 config_version = 1
-
-[[exception]]
-name = "preset-browser-host-version"
-kind = "marker"
-rule = "props/hand-setter"
-path = "crates/ui-patterns/src/patterns/presets/browser.rs"
-reason = "The host version keys the closures the host hands in for replay (tip, row items, drop rules, payloads); it is not a prop a derive could own."
-count = 1
```

**What each hunk does.**

1. The `preset-browser-host-version` entry is removed. The entry existed because the fork wrote
   `PresetBrowser::host_version` by hand, marked with `// design: allow[props/hand-setter]`. Upstream's
   `#[prop] host_version: Option<u64>` now generates that setter from the derive, so the hand-written
   method is gone and the exception has no site left. The linter said so in the merge run:
   `design/exceptions/craft-ui-patterns/presets.toml:1:1: error[exception/stale]: 'preset-browser-host-version' lists 1 site(s) of 'props/hand-setter' but 0 exist`.

**If this were reverted / How it is checked.** A stale entry fails `craft-design-lint`'s
`mapped_crates_have_no_findings`, which is one of the 28 tests in that crate:

```powershell
cargo nextest run -p craft-design-lint
```

Measured after the repair: **28 tests run, 28 passed**.

## What is not proven here

- The documents quote the merge and the repair only. Upstream's own commits are listed in
  `2026-11-30-merge-code-03-upstream-inventory.md`, not reproduced.
- Line counts and byte sizes below are measured at generation time; re-run the commands to reproduce
  them.

## Provenance

```powershell
git -C D:\USERFILES\GitHub\craft-libs log -1 --format=%H a50d1e53d
git -C D:\USERFILES\GitHub\craft-libs rev-list --count 582a88f06..f6aeb6b15      # 61
git -C D:\USERFILES\GitHub\craft-libs rev-list --count --no-merges 582a88f06..f6aeb6b15  # 45
git -C D:\USERFILES\GitHub\craft-libs diff --name-only a50d1e53d^1 a50d1e53d | wc -l  # 81
git -C D:\USERFILES\GitHub\craft-libs diff --shortstat a50d1e53d^1 a50d1e53d          # 81 files, 3903 insertions, 372 deletions
git -C D:\USERFILES\GitHub\craft-libs diff --shortstat a50d1e53d..36ec57161          # 2 files, 27 deletions
```

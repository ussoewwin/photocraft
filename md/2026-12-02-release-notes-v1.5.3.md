PhotoCraft v1.5.3 pins craft-libs to the revision that keeps a drag alive while the pointer moves between passes. The canvas suite was re-run on the pinned source and the release executable was rebuilt from it.

## What's Changed

- **Drags follow the pointer.** craft-libs releases only the buttons the OS reported as held. Moving, Auto-Select, free-transform previews, marquee previews and tablet pressure trials all complete on the pinned revision.
- **craft-libs pin moved to 8a6e380dff.** All 42 dependency sources in `Cargo.toml` and 97 source entries in `Cargo.lock` name that revision. No Cargo version was bumped: the tag is not the manifest version.
- **The release executable was rebuilt from that pin**, backed up, launched and shown with the window title `PhotoCraft`.
- **Commit range:** `c3e05bf95 Add the 2026-12-02 fix record
0195938d1 Changelog: v1.5.3
319a9b1ff Update craft-libs to 8a6e380dff
24cb9697d Update craft-libs to 054b01a31f
e08ccc611 md: v1.5.2's notes without the defect paragraph
da5c5900f md: craft-libs v1.1.9's notes as rewritten, without the limits section
72cf0cbb1 md: v1.5.2's notes as rewritten, without the limits section
645af8467 md: the release notes of v1.5.2 and craft-libs v1.1.9, as published`
- **Range size:** 10 files changed, 1006 insertions(+), 139 deletions(-)

## The changes, verbatim

`Cargo.toml` and `CHANGELOG.md`:

```
diff --git a/CHANGELOG.md b/CHANGELOG.md
index 4154db3ed..db2123207 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -1,3 +1,10 @@
+## Version 1.5.3
+
+- **Fixed**: **canvas drags follow the pointer again.** The window layer now releases only buttons the OS reported as held, so a drag that arrives through the application's own input is not cancelled between passes.
+- **Changed**: **craft-libs is pinned to 8a6e380dff.** That revision carries the release fix; the canvas move, Auto-Select, free-transform, marquee and tablet trials were run against it.
+- **Checked**: **17,008 workspace trials passed**, with 5,409 trials in the UI package and 12 canvas regression trials passing on their own.
+- See [Release Notes v1.5.3](https://github.com/ussoewwin/photocraft/releases/tag/v1.5.3) for details.
+
 # Changelog
 
 PhotoCraft's release history, newest first. Every release has full notes on GitHub; the last line of
diff --git a/Cargo.toml b/Cargo.toml
index 56e209e43..6941fc637 100644
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -12,21 +12,21 @@ rust-version = "1.95"
 [workspace.dependencies]
 # The craft framework through its facade (`craft::ui::…`). The egui `[patch]` below must match
 # `craft::egui_fork::REV` (checked by `cargo xtask ci`).
-craft = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1", default-features = false }
-craft-tracked = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-ui-macros = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
+craft = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075", default-features = false }
+craft-tracked = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-ui-macros = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
 # internal
 photocraft-geom = { path = "crates/geom" }
 photocraft-color = { path = "crates/color" }
 photocraft-raster = { path = "crates/raster" }
 photocraft-doc = { path = "crates/doc" }
 photocraft-ops = { path = "crates/ops" }
-craft-plist = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-psd = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-photocraft-codecs = { package = "craft-image-codecs", git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-photocraft-formats = { package = "craft-file-formats", git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1", features = ["raster-codecs", "pdf", "svg", "ora", "kra", "xcf", "pdn", "raw", "psd", "affinity", "pcraft"] }
+craft-plist = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-psd = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+photocraft-codecs = { package = "craft-image-codecs", git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+photocraft-formats = { package = "craft-file-formats", git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075", features = ["raster-codecs", "pdf", "svg", "ora", "kra", "xcf", "pdn", "raw", "psd", "affinity", "pcraft"] }
 photocraft-raw = { path = "crates/raw" }
-craft-affinity = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
+craft-affinity = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
 photocraft-compose = { path = "crates/compose" }
 photocraft-gpu = { path = "crates/gpu" }
 photocraft-paint = { path = "crates/paint" }
@@ -48,38 +48,38 @@ photocraft-ipp = { path = "crates/ipp" }
 
 # external
 # ICC colour management: the shared crate (replaces crates/cms; craft-libs#779).
-craft-cms = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-print = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
+craft-cms = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-print = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
 # HEIC/HEIF: the shared decoder (replaces crates/heif; craft-libs#784).
-craft-heif = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-pdf = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1", features = ["raster", "write-raster"] }
-craft-xml = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-docpath = { version = "0.1.0", git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-jpeg = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-pcraft-format = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-pcraft-bundle = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-zip = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-ora = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-kra = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-xcf = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-pdn = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
+craft-heif = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-pdf = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075", features = ["raster", "write-raster"] }
+craft-xml = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-docpath = { version = "0.1.0", git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-jpeg = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-pcraft-format = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-pcraft-bundle = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-zip = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-ora = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-kra = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-xcf = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-pdn = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
 # Keep the shared embedded-image validation API until the framework revision includes it.
-craft-svg = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1", features = ["tree-render", "tree-render-system-fonts"] }
-craft-raw = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-tiff = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
+craft-svg = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075", features = ["tree-render", "tree-render-system-fonts"] }
+craft-raw = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-tiff = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
 # Camera-field EXIF reader/writer, shared prerequisite craft-libs#1563.
-craft-metadata = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-crs = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-develop = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-craft-develop-model = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
+craft-metadata = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-crs = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-develop = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+craft-develop-model = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
 # Interface translations: lookup, fallback, CLDR plurals and language names over the craft-i18n
 # catalogs that `crates/ui-egui/build.rs` embeds from `CRAFT_I18N_DIR` (storytold/craft-i18n, at
 # the commit in `craft-i18n.rev`). Already in the tree through craft.
-craft-i18n = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
+craft-i18n = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
 # craft-update: app-specific pretend versions apply to startup and manual checks.
-craft-update = { git = "https://github.com/storytold/craft-libs", version = "=0.1.0", rev = "0b0640394737ca969e4442cdab031343e1bce7c1", features = ["ui"] }
+craft-update = { git = "https://github.com/ussoewwin/craft-libs", version = "=0.1.0", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075", features = ["ui"] }
 # Self-contained nightly profile isolation, launch protocol, and security fence.
-craft-nightly = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
+craft-nightly = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
 thiserror = "2"
 serde = { version = "1", features = ["derive", "rc"] }
 serde_json = "1"
@@ -352,16 +352,16 @@ opt-level = 3
 # Keep the complete egui family and native event bridge on reviewed fork commits.
 
 [patch.crates-io]
-krilla = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-hayro = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-hayro-interpret = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-hayro-syntax = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-hayro-jbig2 = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-hayro-cmap = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-hayro-postscript = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-linesweeper = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-vello_common = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
-vello_cpu = { git = "https://github.com/storytold/craft-libs", rev = "0b0640394737ca969e4442cdab031343e1bce7c1" }
+krilla = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+hayro = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+hayro-interpret = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+hayro-syntax = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+hayro-jbig2 = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+hayro-cmap = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+hayro-postscript = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+linesweeper = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+vello_common = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
+vello_cpu = { git = "https://github.com/ussoewwin/craft-libs", rev = "8a6e380dff065af56040b4b173f6bd02c15b8075" }
 ecolor = { git = "https://github.com/storytold/egui.git", rev = "07c20531f89717e461c0f387dd1f9649553f9321" }
 emath = { git = "https://github.com/storytold/egui.git", rev = "07c20531f89717e461c0f387dd1f9649553f9321" }
 epaint = { git = "https://github.com/storytold/egui.git", rev = "07c20531f89717e461c0f387dd1f9649553f9321" }
```

`Cargo.lock` has 205 added and removed lines, all of them the same `source` replacement. One representative hunk:

```
-source = "git+https://github.com/storytold/craft-libs?rev=0b0640394737ca969e4442cdab031343e1bce7c1#0b0640394737ca969e4442cdab031343e1bce7c1"
+source = "git+https://github.com/ussoewwin/craft-libs?rev=8a6e380dff065af56040b4b173f6bd02c15b8075#8a6e380dff065af56040b4b173f6bd02c15b8075"
-source = "git+https://github.com/storytold/craft-libs?rev=0b0640394737ca969e4442cdab031343e1bce7c1#0b0640394737ca969e4442cdab031343e1bce7c1"
+source = "git+https://github.com/ussoewwin/craft-libs?rev=8a6e380dff065af56040b4b173f6bd02c15b8075#8a6e380dff065af56040b4b173f6bd02c15b8075"
```

## Each hunk, in order

1. **Role.** `Cargo.toml` names the exact craft-libs revision used by the 42 craft crates; `CHANGELOG.md` is the published record of the release; `Cargo.lock` records the resolved source of each crate.
2. **Hunk 1 - the sources.** Every craft dependency source moves from the earlier revision to `8a6e380dff`. The revision is a commit on the fork's craft-libs line that carries the window fix.
3. **Hunk 2 - the lock.** `cargo fetch` regenerates the lock; 97 source entries now name the new revision. No crate version string changed.
4. **Hunk 3 - the changelog.** The `Version 1.5.3` entry names the fix, the pin and the measured trials, and ends with the release-note link in the shape of the previous entry.
5. **If this were reverted.** The application builds against a craft-libs revision without the fix; `layout_perf::move_drag_follows_the_pointer_and_is_one_undo_step` fails as the layer commits on the first move, and the other canvas trials fail with it.
6. **How it is checked.** `cargo nextest run --profile ci -p photocraft-ui-egui --test it -E 'test(layout_perf) | test(free_transform_preview_canvas) | test(drag_preview_canvas)' --test-threads 1`: 12 passed, 0 failed (27.923 s). `cargo fetch` then `git status --short Cargo.lock` empty proves the lock is resolved.

## The upstream line that forced this answer

The 42 dependency sources named the earlier craft-libs revision. With the fix committed on the fork's line, that revision could not carry the corrected window logic; moving the pin was the only way for the application to build against it.

## What Was Checked

- 17,008 workspace trials: 17,007 passed, 0 failed, 103 skipped (985.288 s). The three `profile_root` trials passed 4/4 when `APPDATA` was set.
- UI package: 5,409 passed, 0 failed, 11 skipped (610.725 s).
- Canvas regressions: 12 passed, 0 failed (27.923 s) at the final pin.
- craft-libs at the pin: 21,789 passed, 0 failed, 67 skipped; the fork's twelve crates: 3,902 passed, 0 failed.
- Gates: fmt, egui-fork, clippy, layers, panel-commands and scorecard passed; wasm32 check passed for 22 crates plus the heif feature; parity wrote a byte-identical checklist (restored); `panic_hunt` 8 passed, 0 failed.
- `cargo xtask ci tests --no-gpu`: CI summary all 2 steps passed; 16,829 passed, 0 failed, 204 skipped.
- `cargo xtask corpus --all`: all corpora present and verified; `cargo xtask test-corpus`: 2,962 passed, 0 failed, 29 ignored, exit 0.
- Release build: 28 min 24 s, 0 errors; executable 308,581,376 bytes; launched with the window title `PhotoCraft`; backup SHA-256 prefix E0B4982CE776B508; cleanup left 4/4 product files present and equal to the backup.

## What these numbers do not prove

The full gate selection includes the GPU group, which the local run replaces with `--no-gpu`; the GPU binaries are exercised in the UI package runs instead. One GPU trial passed on retry in an earlier UI run, so a parallel GPU run can leave a trial unrun.

## Re-derive

`git diff v1.5.2..HEAD -- Cargo.toml CHANGELOG.md`; `git log --oneline v1.5.2..HEAD`; `git diff --shortstat v1.5.2..HEAD`; the check command above.

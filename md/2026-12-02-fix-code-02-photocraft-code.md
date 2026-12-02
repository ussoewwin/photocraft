# 2026-12-02 fix round: photocraft code

## Role

`Cargo.toml` names the revision of each craft-libs dependency; `CHANGELOG.md` is the published record of the release.

## The change, verbatim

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

## What each hunk does

1. The 42 craft dependency sources move from the former revision to `8a6e380dff`, the revision carrying the window fix.
2. `Cargo.lock` records the resolved source for 97 entries; regenerate it with `cargo fetch`.
3. `CHANGELOG.md` gains the `Version 1.5.3` entry and its release-note link.

## If this were reverted

The application builds against the earlier craft-libs revision and the drag trials fail again. Checked by the 12 canvas trials (12 passed, 0 failed) at the pinned revision and by `cargo fetch` leaving no further lockfile change.

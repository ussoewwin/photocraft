# Building PhotoCraft: the absolute rules

> **Current status (`2026-12-30`, `photocraft v1.7.8` / `craft-libs v1.4.2`; `5e8f481591` / `9f2e2143db`, verified code `506ed515e5` / `d07d6f8530`):** Release builds compile against the pinned `ussoewwin/craft-libs` revision (`d07d6f853077f233f19be800e19da01a7d4374ac`, `48+1` manifest refs after upstream `5e796c3510` removed `crates/ipp`, `125` `Cargo.lock` entries, `zbus = 5.19.1`) synchronized by `photocraft_sync_pins` rather than local `.cargo/config.toml` patches, and `product_guard.ps1` (pure-.NET `Get-FileSha256` with `$ErrorActionPreference = 'Stop'`, `photocraft_cleanup`, `photocraft_sync` MCP `v2.27.1`, plus `C:\Program Files\PhotoCraft` overwrite deploy in `photocraft_sync_mcp` / `photocraft_release_publish`) preserves all 4 release artifacts (`photocraft.exe`, `photocraft.pdb`, `photocraft-cli.exe`, `photocraft_cli.pdb`), repairing (`REPAIRED`) only when a file is missing or truncated below 50% of the backup size so a valid freshly built smaller binary is never overwritten by an older backup. The patch-based gate below is preserved as legacy reference for local co-development.

Read this file before every build. The gate below is not advisory: a build that skips it produces a
binary that silently lacks the fixes it is supposed to contain, and reporting it as done is a lie.

## Why this file exists

The same mistake was made multiple times. A release build was started with the local `craft-libs` patch
removed from `.cargo/config.toml`, so cargo built the **pinned** revision instead of the checkout the
fixes live in. The binary came out looking fine — right size, right time — and the bug that was reported
already reported came back with it (Space opening the File menu again, the menu bar click aborting the
process). Nothing in the build output said so.

Furthermore, automated MCP sync pipelines previously wiped fork customizations by including `crates/zip/`
under upstream-only checkout lists (`--theirs`), dropping the ZIP EOCD64 security fix, and lacked explicit
conflict resolution rules for `with_space_activation`, `space_activates`, `Layr`, and `Mt16`.

The patch disappears whenever `cargo xtask craftlibs off` runs (it ends with
`git checkout -- Cargo.lock .cargo/config.toml`), and that command is easy to run while checking
something else and then forget. Automated build scripts must NEVER execute `ensure_craftlibs_off` before
building release binaries.

## Never

1. **Never start a build before the gate passes.** All five checks, in order, every time.
2. **Never commit `.cargo/config.toml` or `Cargo.lock`.** With the patch in, the lock records local
   paths; committing it breaks every other checkout and CI.
3. **Never build after `cargo xtask craftlibs off`.** `off` exists for the moment of committing.
   Run `cargo xtask craftlibs on` immediately afterwards and re-run the gate.
4. **Never let an MCP or automation script wipe fork modules.** Modules containing active fork pillars
   (`crates/zip`, `crates/ui-contract`, `crates/ui-panels`, `crates/ui-patterns`, `crates/font-manager`,
   `crates/print`, `crates/psd`) must NEVER be treated as upstream-only or overwritten via `--theirs`.
5. **Never delete `target\release\photocraft.exe` or `target\release\photocraft.pdb`.** They are the
   deliverable. Deleting the exe costs a full rebuild and cannot be undone.
6. **Never report a build as finished without measuring it**: the exe's timestamp and size, and the
   `Finished` line from the log.
7. **Never start another build or a test run right after one finished.** The machine's user may not have used
   the result yet.
8. **Never run the app or the tests the user said they would run.** Hand over the exe and the paths.

## The gate

Run these in the repository root. Every expected value is measured, not remembered.

```powershell
# 1. the patch is present: 211 crates from the checkout
(Select-String -Path .cargo\config.toml -Pattern 'path = "\.\./craft-libs' | Measure-Object).Count   # 211

# 2. the lock is on those local paths: 8 lines, down from 77 on the pin
(Select-String -Path Cargo.lock -Pattern 'craft-libs\?rev=' | Measure-Object).Count                  # 8

# 3. the checkout is there and carries the fixes being built
git -C ..\craft-libs log -1 --format='%h %s'

# 4. the same three commits are the ones in the branch this build is meant to carry
git -C ..\craft-libs status --short        # empty, or only files being edited on purpose
```

Anything other than `211` and `8` stops here. Restore the patch, do not build:

```powershell
# regenerate the [patch] section from the checkout (211 crates)
# see md/craft-libs-parallel-management.md §9 for the tooling
cargo xtask craftlibs on
(Select-String -Path .cargo\config.toml -Pattern 'path = "\.\./craft-libs' | Measure-Object).Count   # 211
```

`Cargo.lock` reaches `8` after the next cargo command runs (`cargo tree` is enough); `on` itself only
writes the `[patch]` section.

## The build

```powershell
$env:CRAFT_I18N_REQUIRED='1'
$env:CRAFT_I18N_DIR='<local drive>\GitHub\craft-i18n'
$env:CRAFT_FONTS_DIR='<repository>\craft-fonts'
cargo build --release -p photocraft
```

## The check that catches the mistake anyway

The compiler names where every craft crate comes from. Read the log, do not assume:

| Line in the log | Meaning |
|---|---|
| `Compiling craft-ui-contract v0.1.0 (<craft-libs>\crates\ui-contract)` | **The patch is in use.** This is the build you wanted |
| `Compiling craft v0.1.0 (https://github.com/storytold/craft-libs?rev=…)` | **The pin is being built.** Stop: the patch is missing, the binary will not carry the fixes |

Do not wait for the build to finish when the second line appears: cancel it, run the gate, start over.

## After the build

```powershell
Get-Item target\release\photocraft.exe | Select-Object LastWriteTime, Length
Get-Content <log> | Select-String 'Finished'
```

Then clean only what the build does not need — `target\debug`, `target\release\deps`,
`target\release\build`, `target\release\.fingerprint`, `target\release\incremental`, and the logs.
Keep the exe and the pdb (see `md/craft-libs-parallel-management.md` §10).

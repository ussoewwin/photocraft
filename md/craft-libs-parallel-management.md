# Managing craft-libs in parallel

PhotoCraft's UI framework (key delivery, focus, AccessKit) lives in the shared library `storytold/craft-libs`. Unlike a fix that can be finished inside PhotoCraft, **the code to fix is in another repository**, so these three always have to stay in sync.

| Target | Role | Commit |
|---|---|---|
| the `rev` in `photocraft/Cargo.toml` | The source of truth for which craft-libs is used (it applies to everyone) | **yes** |
| the `[patch]` in `photocraft/.cargo/config.toml` | A development device pointing at the local craft-libs | **no** |
| `photocraft/Cargo.lock` | The record of where the dependencies come from (a local path while patched) | **no** |

Get the relationship between these three wrong and you end up in a state where "it works on my machine but CI and every other developer die instantly".

---

## 1. Premise: both repositories track `main` (historical note: formerly `next`)

> **Current status (`2026-12-30`, `photocraft v1.7.8` / `craft-libs v1.4.2`; `5e8f481591` / `9f2e2143db`, verified code `506ed515e5` / `d07d6f8530`):** Upstream retired `craft-libs`'s `next` branch on `2026-11-27`, so both `storytold/craft-libs` (`upstream/main`) and `ussoewwin/craft-libs` (`fork/main`) track `main` (`d07d6f853077f233f19be800e19da01a7d4374ac` / `v1.4.2` `9f2e2143db`), and `photocraft` pins `48` root (including `craft-haptics`) + `1` subcrate (`crates/engine-core/Cargo.toml`; `crates/ipp` removed upstream in `5e796c3510`) manifest entries plus `125` `Cargo.lock` entries to it (`egui = 3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit = b760984a9ed185e0ad3458b5f958f03a05a4cc61`, `zbus = 5.19.1`, `craft-i18n = 3cce58e1cf`). Automated pin syncing (direct manifest/lockfile rewrite, never `cargo xtask craftlibs off` before release builds), ledgered verification, cleanup, `C:\Program Files\PhotoCraft` overwrite deploy, and release finalization are driven by `photocraft_sync` MCP `v2.27.1` (16 tools: `photocraft_sync_pins`, `photocraft_job_start` + `wait_job.py`, `photocraft_cleanup`, `photocraft_release_finalize`, fork-only `v[1-9].Y.Z` max-semver `ussoewwin` tag selection + `--no-tags` on all upstream fetches, fail-closed deletion-safe `commit_fix` + `auto_fmt` rollback & index reset, `[toolchain]` check + failed-stage-aware clippy diagnosis, `_diagnose_dirty_parity_checklist`, `_sync_remote_main_trusted`, `upstream_skew` newer-`craft-libs` baseline, 50ms loopback check, `state/active-round.json` `NO-STOP` enforcement, automatic `manager` push fallback). The original `2026-11-22` walkthrough sections below are preserved as command-mechanics reference for the retired `next`-branch era.

`docs/craft-framework.md` (on the craft-libs side) set the original `next` policy:

> The framework lands on one storytold branch, `next`, and reaches `main` in one pull request at the end.
> An app keeps its `craft-libs` pin on `main` until its port is done. **It then moves its pin to a `next` commit**, and to `main` after `next` merges.

PhotoCraft was ported to the new framework in PR #15449, so it tracks commits on `next`.

Measured (as of 2026-11-22):

| Item | Value |
|---|---|
| The tip of upstream `next` | `d7fe2623` |
| Upstream `main` | A different line from `next`. It has no `crates/ui-contract` |
| The pin in PhotoCraft's `Cargo.toml` | `683fe06031224725b913c8ad3697d8e8bfec6c90` |
| The local fork `craft-libs` HEAD | `2504e8ec5` (tag `v1.0.3`, PR #2239) |

**You cannot open a PR based on `main`.** Because the code to fix does not exist on `main`.

---

## 2. Repository layout

```
<local drive>\GitHub\
├── photocraft\      fork ussoewwin/photocraft, only the main branch
└── craft-libs\      fork ussoewwin/craft-libs, only the next branch
```

The craft-libs fork holds **only `next`**. It does not hold `main` (the default branch is `next` as well). The reason is as in §1: PhotoCraft uses `next`, and keeping a `main` would only duplicate the same content.

`origin` is `storytold/craft-libs`, `fork` is `ussoewwin/craft-libs`. Pushes go to **`next` on `fork`**.

---

## 3. Day to day: running a local fix in PhotoCraft

Put the craft-libs checkout on `next` and apply the patch.

```powershell
cd <craft-libs>
git switch next && git pull fork next

cd <repository>
cargo xtask craftlibs on
```

`on` scans the checkout's `crates/*/Cargo.toml` and **generates** the `[patch]`. Nothing is missed when upstream adds crates (measured 2026-11-19: 211 crates).

```powershell
cargo xtask craftlibs status
```

```
workspace:   <repository>
checkout:    <craft-libs> (present)
.cargo/config.toml: PATCHED (local craft-libs)
Cargo.lock:  70 craft-libs crate(s) from local paths (NOT safe to commit)
pinned rev:  a6b9d9c986f7c4c399632d72d9a4a8c8ea0b86e9
checkout at: 8fbb0720
```

**Checking that it is in effect** takes more than a successful `cargo check`. Look at whether the local copy was actually used.

```powershell
cargo tree -p photocraft-ui-egui -e normal --depth 0
```

- Success means `craft` / `craft-ui-contract` / `craft-ui-canvas` resolve locally
- `warning: patch 'craft-xxx ...' was not used in the crate graph` only means **that crate is not in the dependency graph**, and is harmless (measured 2026-11-19: 147 of the 211 crates)

### Running PhotoCraft's tests

Naming a single package fails because feature resolution is not sufficient (`egui::Id: serde::Serialize` in 13–36 places). Run **six packages at once**.

```powershell
$env:CRAFT_I18N_REQUIRED='1'
$env:CRAFT_I18N_DIR='<local drive>\GitHub\craft-i18n'
$env:CRAFT_FONTS_DIR='<repository>\craft-fonts'
cargo test --lib -p photocraft-ui-egui -p photocraft-engine -p photocraft `
  -p photocraft-cli -p photocraft-text -p photocraft-automation
```

---

## 4. Sending a fix to `next` in craft-libs

The local craft-libs tracks `next`, so commit and push it as it is. `next` is a branch you **stack with fast-forwards**, and you never force-push it (`docs/craft-framework.md`).

```powershell
cd <craft-libs>
git fetch origin next
git rebase origin/next            # replay onto it if upstream has moved
git add <the files you changed>   # do not use git add -A
```

### Always verify the signature before committing

This execution environment overrides `GIT_AUTHOR_*` / `GIT_COMMITTER_*` with `zwork <zwork@local>`, and **the environment variables take precedence over `git -c user.name=...`**. This accident has actually happened twice (repaired with amend + force-with-lease).

Right before committing, set the environment variables too, inside the same command.

```powershell
$env:GIT_AUTHOR_NAME='ussoewwin'
$env:GIT_AUTHOR_EMAIL='136552381+ussoewwin@users.noreply.github.com'
$env:GIT_COMMITTER_NAME=$env:GIT_AUTHOR_NAME
$env:GIT_COMMITTER_EMAIL=$env:GIT_AUTHOR_EMAIL
git commit -m "<what you fixed>"
git log -1 --format='%an <%ae> | %cn <%ce>'   # check it by measurement. zwork means it is still not enough
```

### Pushing and verifying

```powershell
git push fork next
git ls-remote fork refs/heads/next   # is it the same SHA as the local HEAD
```

### If you pushed with the wrong signature

```powershell
# for the last single commit only
git commit --amend --reset-author --no-edit

# fix the committer of several commits at once
git rebase origin/next --exec 'git commit --amend --no-edit --reset-author'

git push --force-with-lease fork next
```

Always confirm the expected remote SHA before using `--force-with-lease`. If it rejects you as stale, `git fetch fork` and run it again.

---

## 5. When committing (removing the patch)

**Do not commit the patch, nor the lock that it rewrote.** If you do, anyone who clones has no `craft-libs` next to it, and `cargo build` dies instantly.

```powershell
cd <repository>
cargo xtask craftlibs check      # do not commit unless this is 0
cargo xtask craftlibs off        # remove the patch and return the lock to the pin
git status --short               # .cargo/config.toml and Cargo.lock should be gone
```

`off` runs `git checkout -- Cargo.lock .cargo/config.toml`. Your work (the commit on the craft-libs side) is not lost.

`on` only writes the `[patch]` section. **The lock is rewritten by the next cargo run**, not by `on` itself: right after `on`, `cargo xtask craftlibs status` still says `Cargo.lock: still on the pin, but the next cargo run rewrites it (NOT safe to commit)`. Run one cargo command (`cargo tree` is enough) before you count the lock lines.

`check` looks at the following and, if it is dangerous, exits non-zero listing the crates concerned.

- A `[patch."https://github.com/storytold/craft-libs"]` is left in `.cargo/config.toml`
- `Cargo.lock` has a craft-libs crate with no `source`

**Verifying right after reverting**: the `craft-libs?rev=` lines in the lock are back to 77 lines (8 lines while patched).

```powershell
(Select-String -Path Cargo.lock -Pattern 'craft-libs\?rev=' | Measure-Object).Count
```

Once the commit is done, turn the patch back on with `cargo xtask craftlibs on` to keep working.

---

## 6. Raising the rev once it is merged upstream

A commit on the fork's `next` **cannot be written into `Cargo.toml`** until it is merged into `next` on upstream `storytold/craft-libs` (the SHA does not exist upstream, and `cargo` fails to fetch it).

So raise the rev only after it has landed upstream:

1. Confirm that your commit is in upstream `next`
2. Replace the `rev` of the craft-libs dependencies in `Cargo.toml` with that SHA (**all 35 places**. 39 lines mention craft-libs, but only 35 carry a `rev`)
3. `cargo update -p craft --precise <SHA>`
4. Confirm that `cargo xtask craftlibs check` returns 0 and that `Cargo.lock` points at the new rev
5. commit & push

Checking for missed replacements:

```powershell
(Select-String -Path Cargo.toml -Pattern 'craft-libs' | Measure-Object).Count   # 35
(Select-String -Path Cargo.toml -Pattern '<old SHA>' | Measure-Object).Count    # 0
```

Leave even one line on the old rev and that one crate comes from a different commit, breaking consistency.

---

## 7. Accidents and how to handle them

| Symptom | Cause | Action |
|---|---|---|
| `cargo check` says "path not found" | The patch is there but the checkout is not | Check that `<craft-libs>` exists. If it is elsewhere, fix the relative path in `[patch]` |
| It says the same crate exists twice | The patch is missing a crate | Run `cargo xtask craftlibs on` again (it is generated, so nothing is missed) |
| `egui::Id: serde::Serialize` appears in bulk | A single package was named | Run the six packages together as in §3 |
| One craft-libs test fails | An existing failure that also fails on the unmodified tree | Measure the control case with `git stash push -- <file>` before deciding |
| The commit is attributed to `zwork` | The environment variables override it | amend / rebase as in §4, then force-with-lease |
| Behaviour does not change after a pin bump | `cargo update` ran while the patch was still in place | Check for `PATCHED` with `cargo xtask craftlibs status`, run `off`, then do it again |

---

## 8. Current state (2026-11-19)

| Item | Value |
|---|---|
| The craft-libs checkout | `<craft-libs>`, branch `next`, tip `8fbb0720` |
| The fork | `ussoewwin/craft-libs`, **`next` only**, default branch `next`, `main` deleted |
| Sent (the fork's `next`) | `8fbb0720` ← `e875a7c9` ← `f7fc484a` (already rebased directly on top of upstream `next` `7a7f5302`) |
| PhotoCraft's pin | `a6b9d9c9` (the upstream source of truth. Not raised until the conditions of §6 are met) |
| PhotoCraft's patch | **Applied** (211 crates). Run `cargo xtask craftlibs off` when committing |
| PhotoCraft's branch | `main` of `ussoewwin/photocraft` (tip as of 2026-11-19: `bedb718659`) |

The three commits already sent:

1. `f7fc484a` — the canvas gets Space back (`activate_on_space: false`)
2. `e875a7c9` — do not put IDs into AccessKit's `controls` that have no node in the same update
3. `8fbb0720` — **Space never becomes an activation** (the default of `KeyUse::of(Pointer)` being `ActivateKeys::Both` was the real cause of the menu opening)

Open: waiting on upstream review. Once it is merged, raise the rev as in §6.

---

## 9. Tooling (`cargo xtask craftlibs`)

| Command | What it does |
|---|---|
| `status` | Shows on one screen whether the patch is present, where the checkout is and its HEAD, the pinned rev, and whether the lock uses local paths |
| `on` | Scans `../craft-libs/crates/*/Cargo.toml` and generates the `[patch]` |
| `off` | Removes `[patch]`, then `git checkout -- Cargo.lock .cargo/config.toml` |
| `check` | The pre-commit check. If it is dangerous it exits non-zero and lists the crates concerned |

Going through `cargo xtask` makes cargo itself emit a flood of patch warnings. To avoid them, call the exe directly.

```powershell
target\debug\xtask.exe craftlibs check
```

That path only exists after `cargo build -p xtask --bin xtask` (or after any test run). **After a clean-up (§10) it is gone** — then use `cargo xtask craftlibs check`, which rebuilds xtask first and prints a flood of patch warnings.

**Limit**: `check` only stops your own commit; it does not protect anyone else's environment.
---

## 10. Clean-up (temporary files only. Do not delete build artefacts)

**Do not delete build artefacts.** `target\release\photocraft.exe` is the artefact, and deleting it makes the rebuild take 20–30 minutes. `target\` stays.

Delete scratch files and every build cache — the test binaries are not artefacts and neither is anything under `craft-libs\target\`. What stays is the exe and anything you did not create.

| To delete | Examples |
|---|---|
| Investigation logs and diagnostic output | `target\diag\*`, `*-log.txt`, `space-log.txt` |
| Investigation scripts | throwaway `*.cmd` |
| Backups of settings and the lock | `*.bak-*`, `Cargo.lock.before-*` |
| PR description drafts | `md/pr-*.md` (after submitting) |
| `target\debug` (PhotoCraft) | Caches and test binaries. 103 GB when left alone. It comes back on every test run and every `cargo build -p xtask` — delete it again afterwards |
| `craft-libs\target\*` | A library has no artefact — the whole directory is disposable (see below) |

| Never delete | Reason |
|---|---|
| `target\release\photocraft.exe` | The artefact itself. Deleting it means a 20–30 minute rebuild |
| `target\release\photocraft.pdb` | The exe's debug information, built with it |
| `target\wt-*` | Another session's worktree |
| someone else's `md/`, `plugins/` | You did not create them |

### When disk is tight

First delete the "to delete" items above — including `target\debug` on both sides. That is where the tens of gigabytes are. If that is still not enough, **ask whether `target\release` may be deleted**. The exe is the artefact, so never delete it on your own judgement.

```powershell
# measure what takes how much
Get-ChildItem target -Directory | ForEach-Object {
  $s = (Get-ChildItem $_.FullName -Recurse -File -Force -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
  [pscustomobject]@{ Name = $_.Name; GB = [math]::Round($s/1GB, 2) }
} | Sort-Object GB -Descending
```

### The craft-libs side grows even faster

PhotoCraft's `target\` is not the only one. **`<craft-libs>\target\debug` reached 40.76 GB** (measured 2026-11-19): `deps` 18.65 GB, `incremental` 21.81 GB, `build` 0.29 GB. It is the same kind of output as PhotoCraft's `target\debug` — caches and test binaries, not artefacts.

**craft-libs builds a library, so it has no deliverable at all.** Everything under `craft-libs\target\` is disposable. Delete all of it; the source and the history are what matter.

| Path | Measured 2026-11-19 | Delete? |
|---|---|---|
| `craft-libs\target\debug\incremental` | 21.81 GB | Yes — incremental cache |
| `craft-libs\target\debug\deps` | 18.65 GB | Yes — compiled deps and test binaries |
| `craft-libs\target\debug\build` | 0.29 GB | Yes — build-script output |
| `craft-libs\target\debug` (whole) | 40.76 GB | Yes |
| `craft-libs\crates`, `.git`, `Cargo.toml`, `Cargo.lock`, `vendor` | 76.4 MB / 0.04 GB / — | **Never** |

```powershell
# craft-libs has no artefact: the whole target directory is disposable
Set-Location '<craft-libs>'

# measure first, so the numbers go in the report
Get-ChildItem target -Directory -Force | ForEach-Object {
  $s = (Get-ChildItem $_.FullName -Recurse -File -Force -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
  [pscustomobject]@{ Name = $_.Name; GB = [math]::Round($s/1GB, 2) }
} | Sort-Object GB -Descending

$free0 = (Get-PSDrive D).Free
Remove-Item 'target\debug' -Recurse -Force -ErrorAction SilentlyContinue
'{0} GB freed' -f [math]::Round(((Get-PSDrive D).Free - $free0)/1GB, 2)

# the source and the branch must be untouched afterwards
(git status --short | Measure-Object).Count   # expect 0
git log -1 --format='%h %s'                    # expect the Space fix commit
```

Measured result on 2026-11-19: 40.76 GB deleted in 13 seconds, 35.51 GB freed (the shells were still holding some), `crates` 76.4 MB and `.git` 0.04 GB intact, working tree clean at `8fbb0720`.

**After deleting it, the next `cargo test` in craft-libs rebuilds from scratch.** That is the price, and it is the right trade: the cache costs 40 GB and buys a few minutes once.

PhotoCraft's build does not use `craft-libs\target\`: with `cargo xtask craftlibs on`, the patch builds craft-libs into PhotoCraft's own `target\`. Deleting `craft-libs\target\debug` therefore does not touch the PhotoCraft exe.
### Right after a build

**Do not start another build or test right after a build has finished.** The machine's user may not have used that build's result yet. If a test is needed, ask whether you may run it.

---

## 11. Keep the fork's Actions disabled (a fork feature)

**Do not run GitHub Actions in this repository's fork.** A fork has no secrets, cannot reach stepsecurity's monitor, and `Workspace / lint` always fails. It only adds red marks and protects nothing.

Treat the disabling as **part of this fork's features**. It is not over once it is set: **check it and put it back every time you take in upstream**.

### Current state (measured 2026-11-19)

| Repository | Actions permission | Workflows |
|---|---|---|
| `ussoewwin/craft-libs` | `enabled: false` | all 30 `disabled_manually` |
| `ussoewwin/photocraft` | `enabled: false` | all 10 `disabled_manually` |

### Why they come back

When a merge / rebase of upstream brings in new `.github/workflows/*.yml` files, GitHub registers those workflows as `active` again. The repository's Actions permission (`enabled`) stays, but **the new files come back enabled**.

### Always run this right after taking in upstream

```powershell
$env:GH_TOKEN = ((('protocol=https`nhost=github.com`n') | git credential fill) 2>$null |
  Select-String '^password=(.*)$').Matches[0].Groups[1].Value

foreach ($r in @('ussoewwin/craft-libs','ussoewwin/photocraft')) {
  # 1. disable the permission
  gh api -X PUT "repos/$r/actions/permissions" -F enabled=false | Out-Null
  # 2. disable every workflow
  gh api "repos/$r/actions/workflows?per_page=100" --jq '.workflows[] | .id' | ForEach-Object {
    gh api -X PUT "repos/$r/actions/workflows/$_/disable" | Out-Null
  }
  # 3. stop anything running
  gh api "repos/$r/actions/runs?per_page=20" --jq '.workflow_runs[] | select(.status=="in_progress" or .status=="queued") | .id' | ForEach-Object {
    gh api -X POST "repos/$r/actions/runs/$_/cancel" | Out-Null
  }
  # 4. verify
  gh api "repos/$r/actions/permissions" --jq '.enabled'
  gh api "repos/$r/actions/workflows?per_page=100" --jq '[.workflows[] | .state] | group_by(.) | map({(.[0]): length}) | add'
}
```

Expected output: `false` and `{"disabled_manually": N}` (N is the total number of workflows, with `active` at 0).

### Forbidden

- Do not run workflows in the fork. Do not use `gh workflow run` either
- Do not assume "it is fine because it was disabled once". Always run the four steps above after taking in upstream
- Do not undo the disabling. If undoing it is needed, confirm the reason before continuing

---

## 12. Automated MCP Synchronization & Fork Pillar Preservation Protocols

Automated tools (such as `photocraft_sync_mcp_server.py`) performing upstream synchronization and build workflows must adhere to strict non-negotiable rules:

1. **`crates/zip/` is a Protected Fork Module**:
   - `crates/zip/` must NEVER be listed under `upstream_only_prefixes` or resolved via `git checkout --theirs`. It carries the 64KiB chunked scanning and overlap carry security implementation in `crates/zip/src/guard.rs`.
2. **Conflict Auto-Resolution Rules**:
   - During upstream merges, any conflict hunk containing fork markers (`with_space_activation`, `space_activates`, `ActivateKeys::Enter`, `activate_on_space`, `PressRoute::Space`, `PressRoute::Free`, `Layr`, `Mt16`, `Mt32`, `Mtrn`, `MTrn`, `scan_offsets`, `EOCD64`, `carry`, `is_cjk_song`, `KANA_SAMPLE`, `shown_name`, `localized_families`, `!self.printers.is_empty()`, `drop_dangling_relations`, `prune_controls`) MUST be resolved to keep the fork version (`ours`).
3. **Keyboard Associated Constants Preservation**:
   - In `crates/ui-panels/src/rails/flyout.rs` and `crates/ui-patterns/src/action/button.rs`, associated constants declaring keyboard behavior (`const KEYS: KeyUse = KeyUse::of(Input::Pointer).with_space_activation();`) must NEVER be stripped when refactoring or retiring hooks.
4. **Release Binary Build Integrity**:
   - Automated scripts must never run `cargo xtask craftlibs off` before compiling release binaries (`photocraft.exe`). Doing so produces an unpatched binary compiled from the upstream pin that silently loses Space key Hand tool isolation and CJK typography.
5. **Pre-Push Quality Gates**:
   - Automated sync must verify all 6 pillars via the MSVC x64 test suite (`craft-ui-contract`, `craft-ui-canvas`, `craft-ui-widgets`, `craft-ui-panels`, `craft-font-manager`, `craft-print`, `craft-psd`, `craft-zip`) before pushing to `fork:next`.

> Paths updated `2026-12-30`, against `photocraft v1.7.8` / `craft-libs v1.4.2` (`5e8f481591` / `9f2e2143db`, verified code `506ed515e5` / `d07d6f8530`). Note the sections above reflect the `2026-11-22` `next`-branch layout (`main` is now the sole branch in both repositories; `push` targets `fork/main` for `craft-libs` and `origin/main` for `photocraft`):
> - `crates/ui-patterns/src/action/button.rs` -> `crates/ui-widgets/src/buttons/button.rs` (`craft-libs`)


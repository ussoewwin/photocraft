# Missing Recent-File Auto-Pruning (`prune_missing_recent`): Technical Specification

This document describes the fork enhancement that automatically removes non-existent files from PhotoCraft's recent-file list when opening them fails with `NotFound`, matching Photoshop's Home screen and **File › Open Recent** behaviour.

- **Key commit:** `8eff91c6b9` (`fix(ui-egui): prune missing files from recent list on NotFound open failure`)
- **Cross-repo boundary:** Implemented entirely in PhotoCraft (`crates/ui-egui`); `craft-libs` (`craft-ui-shell` `StartAction::OpenRecent` / `RecentFile`) remains `0` diff against `upstream/main`.
- **Key files (`v1.7.6` verified line positions at `f66bbdc85a`):**
  - `crates/ui-egui/src/app/files.rs:68-75` (`PhotocraftApp::prune_missing_recent`)
  - `crates/ui-egui/src/file_open.rs:369,398` (`PhotocraftApp::open_path_placed`)
  - `crates/ui-egui/src/jobs_ui.rs:1113` (`JobOutcome::Failed` handler)
  - `crates/ui-egui/src/menus.rs:368` (`opening_a_missing_recent_file_removes_it_from_recent_list`)
  - `crates/ui-egui/src/file_open/unreadable_alert_tests.rs:314-334` (`recent_grid_and_list_read_failures_keep_the_reason_without_repeating_the_path`)

---

## 1. Overview & Motivation

In upstream PhotoCraft, clicking a deleted or moved file from the Home screen (`StartAction::OpenRecent`) or **File › Open Recent** (`file.openRecent.<i>`) displayed `"Couldn't open <name>: ... (os error 2)"` while leaving the broken entry in both `ui.recent_files` and `prefs.file_handling.recent_files`.

Photoshop removes missing entries from the recent list once an open attempt confirms the file no longer exists on disk, while keeping existing unreadable or permission-denied files in the list.

## 2. Implementation & Call Paths

```text
Home screen Grid/List click (home_recent_ui::act -> open_recent_gate -> app.open_path)
  or File > Open Recent menu (menus::invoke "file.openRecent.<i>" -> open_path)
    └─ PhotocraftApp::open_path_placed (crates/ui-egui/src/file_open.rs:365)
         ├─ [background_jobs == false] photocraft_format::read_file(path) fails
         │    └─ self.prune_missing_recent(path)                  (file_open.rs:393)
         │         └─ open_failed(...) shows error dialog
         └─ [background_jobs == true]  jobs_ui::start_open -> JobOutcome::Failed
              └─ if let Some(path) = tab.path.as_deref() {
                     app.prune_missing_recent(path);              (jobs_ui.rs:973)
                 }
                 └─ app.open_failed(source, reason) shows error dialog
```

### `PhotocraftApp::prune_missing_recent` (`crates/ui-egui/src/app/files.rs:68-75`)

1. Checks `self.ui.recent_files.iter().any(|p| p == path)` first so non-recent opens never perform extra filesystem calls or touch preferences.
2. Checks `std::fs::metadata(path).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)` (gated with `#[cfg(not(target_arch = "wasm32"))]`).
3. Only when `NotFound` is confirmed, calls `self.remove_recent(path)` (`crates/ui-egui/src/app/files.rs:55-62`), which:
   - removes `path` from `self.ui.recent_files` (immediately updating the Home screen Grid/List and **File › Open Recent** menu),
   - removes `path` from `self.session.prefs` (`file_handling.recent_files`, persisting across restarts), and
   - invalidates `path` in `self.thumbnail_cache`.

### Behaviour Matrix

| Failure condition | `std::fs::metadata(path)` result | Alert shown | Entry kept in `recent_files` & prefs |
|---|---|---|---|
| File deleted / moved (`os error 2` / `ENOENT`) | `Err(ErrorKind::NotFound)` | Yes (`Couldn't open ...`) | **No (pruned)** |
| File exists, corrupt / unsupported format | `Ok(_)` | Yes | **Yes (kept)** |
| File exists, permission denied / locked | `Err(PermissionDenied / Other)` | Yes | **Yes (kept)** |
| Open cancelled by user (`JobOutcome::Cancelled`) | — | No | **Yes (kept)** |
| File path is not in `ui.recent_files` | Not checked | Yes | Unchanged |

## 3. Guarding Tests

1. `menus::open_recent_tests::opening_a_missing_recent_file_removes_it_from_recent_list` (`crates/ui-egui/src/menus.rs:355-382`):
   - Pushes a real corrupt file and a non-existent file into `recent_files`.
   - Invokes `file.openRecent.0` on the missing file: asserts error return, verifies both `ui.recent_files` and `session.prefs().file_handling.recent_files` drop the missing entry.
   - Invokes `file.openRecent.0` on the remaining existing corrupt file: asserts error return and verifies the existing unreadable file stays listed.
2. `file_open::unreadable_alert_tests::recent_grid_and_list_read_failures_keep_the_reason_without_repeating_the_path` (`crates/ui-egui/src/file_open/unreadable_alert_tests.rs:314-334`):
   - Clicks a missing recent entry in both `RecentView::List` and `RecentView::Grid` on the Home screen and completes `finish_read_failure`.
   - Asserts `h.state().ui.recent_files.is_empty()`.

## 4. Merge Policy

- During `upstream/main` merges, keep `prune_missing_recent` in `crates/ui-egui/src/app/files.rs` and its call sites in `crates/ui-egui/src/file_open.rs` (`open_path_placed`) and `crates/ui-egui/src/jobs_ui.rs` (`JobOutcome::Failed`).
- If upstream refactors open-failure handling, port `prune_missing_recent` onto the new synchronous and background failure paths and verify both guarding tests pass.

## 5. Verification (`8eff91c6b9`)

| Check | Result |
|---|---|
| Targeted (`test(open_recent) or test(home_recent) or test(unreadable_alert)`) | **33 passed / 0 failed** (`12.977s`) |
| `photocraft_gates` | exit 0 (`4,063.9s`) |
| `photocraft_targeted_tests` | **4,785 + 275 passed / 0 failed** (`1,816.35s`) |
| `photocraft_workspace_tests` | **22,824 passed (6 slow, 1 flaky) / 102 skipped / 0 failed** (`6,975.43s`) |
| `photocraft_panic_hunt` | **8 passed / 0 failed** (`118.53s`) |
| `photocraft_test_corpus` | **3,208 passed / 0 failed** (`2,410.72s`) |
| `photocraft_build_release` | exit 0 (`3,473.60s`), `photocraft-cli 0.24.6 (dev build, 8eff91c6b)`, smoke `WINDOW: PhotoCraft` |

Product files (`8eff91c6b9`):
- `photocraft.exe` `344,673,792 B` (`D4ACBF9D78DD6291`)
- `photocraft.pdb` `24,301,568 B` (`535D84783C3275EB`)
- `photocraft-cli.exe` `146,512,384 B` (`59FD511ECB903390`)
- `photocraft_cli.pdb` `11,694,080 B` (`E21C58B0486A22ED`)

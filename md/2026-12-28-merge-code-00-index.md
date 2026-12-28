# 2026-12-28 Merge Round Index (`craft-libs v1.4.1` / `photocraft v1.7.7`)

- `01-craft-libs`: upstream `b4436502e0..3355070129` (`2281` commits, `1262` non-merge) merged at `d0684ff8ab`, HEAD `12413c88fc`.
- `02-photocraft`: upstream `3f0f2be1e4..a1423ee5cd` (`4731` commits, `3020` non-merge) merged at `4794b5d6ad`, HEAD `0fd398f87f`.
- `03-upstream-inventory`: dual-modified kept files (`32` in `craft-libs`, `77` in `photocraft`) and fork markers (`27/27`).
- `04-upstream-code`: cross-repo `craft-libs` pins and upstream alignment.

## Verified suites

| Repository | Stage | Commit | Result |
|---|---|---|---|
| `craft-libs` | `craftlibs_clippy` | `12413c88fc` | exit 0 (617.34s) |
| `craft-libs` | `craftlibs_design_lint` | `12413c88fc` | exit 0 (61.89s) |
| `craft-libs` | `craftlibs_fork_tests` | `12413c88fc` | exit 0 (1498.01s) |
| `craft-libs` | `craftlibs_workspace_tests` | `12413c88fc` | exit 0 (6384.4s) |
| `photocraft` | `photocraft_build_release` | `0fd398f87f` | exit 0 (2425.69s) |
| `photocraft` | `photocraft_gates` | `0fd398f87f` | exit 0 (1198.12s) |
| `photocraft` | `photocraft_panic_hunt` | `0fd398f87f` | exit 0 (166.7s) |
| `photocraft` | `photocraft_targeted_tests` | `0fd398f87f` | exit 0 (1062.44s) |
| `photocraft` | `photocraft_test_corpus` | `0fd398f87f` | exit 0 (2054.83s) |
| `photocraft` | `photocraft_workspace_tests` | `0fd398f87f` | exit 0 (3574.85s) |

## Release products

- `photocraft.exe`: `397,663,744` B, SHA-256 `4E4DD0AAAB88501E87F2DD82A6C52B95483C8AC6CA2369D2D82C95E3F127AA07`
- `photocraft.pdb`: `44,183,552` B, SHA-256 `4ED53334B741FD6DCFB042C10BB2C1D25481D1A9F65359DE9FB74CC951961D5F`
- `photocraft-cli.exe`: `178,107,392` B, SHA-256 `51FCB567F06F165E672E7492F247574CD2F57A6239738D3D593130A9D5297BDA`
- `photocraft_cli.pdb`: `13,783,040` B, SHA-256 `DECB3F1D9D646F3B8DBFCEF25345C49822549B25ADB6C4B69E55E415EA521A45`

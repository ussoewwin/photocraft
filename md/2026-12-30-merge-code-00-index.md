# 2026-12-30 Merge Round Index (`craft-libs v1.4.2` / `photocraft v1.7.8`)

- `01-craft-libs`: upstream `3355070129..baecf376e7` (`1750` commits, `934` non-merge) merged at `6c2f8be28e`, HEAD `d07d6f8530`.
- `02-photocraft`: upstream `a1423ee5cd..e3a4bb5436` (`2047` commits, `1317` non-merge) merged at `c48fd70863`, HEAD `506ed515e5`.
- `03-upstream-inventory`: dual-modified kept files (`33` in `craft-libs`, `61` in `photocraft`) and fork markers (`26/26`).
- `04-upstream-code`: cross-repo `craft-libs` pins and upstream alignment.

## Verified suites

| Repository | Stage | Commit | Result |
|---|---|---|---|
| `craft-libs` | `craftlibs_clippy` | `d07d6f8530` | exit 0 (679.32s) |
| `craft-libs` | `craftlibs_design_lint` | `d07d6f8530` | exit 0 (133.67s) |
| `craft-libs` | `craftlibs_fork_tests` | `d07d6f8530` | exit 0 (1099.31s) |
| `craft-libs` | `craftlibs_workspace_tests` | `d07d6f8530` | exit 0 (5978.01s) |
| `photocraft` | `photocraft_build_release` | `506ed515e5` | exit 0 (2529.65s) |
| `photocraft` | `photocraft_gates` | `506ed515e5` | exit 0 (818.21s) |
| `photocraft` | `photocraft_panic_hunt` | `506ed515e5` | exit 0 (169.63s) |
| `photocraft` | `photocraft_targeted_tests` | `506ed515e5` | exit 0 (670.7s) |
| `photocraft` | `photocraft_test_corpus` | `506ed515e5` | exit 0 (2190.27s) |
| `photocraft` | `photocraft_workspace_tests` | `506ed515e5` | exit 0 (3527.05s) |

## Release products

- `photocraft.exe`: `405,473,280` B, SHA-256 `742381B05A5B14BCFF9D82A83C74EC793EED0635495B1EB576F5B32BC6AA0AF3`
- `photocraft.pdb`: `45,551,616` B, SHA-256 `BEDFA13A0EA44782F776C2C6A9C07708E075E4249694E4102E18DD2A5BF55661`
- `photocraft-cli.exe`: `180,545,024` B, SHA-256 `25A457BDD4D77E63E4AC0990C139CAEFF1F8B66A73A3B628670F7D1BAA16FCEB`
- `photocraft_cli.pdb`: `13,955,072` B, SHA-256 `49EA76C0DA2E4304967653652AAAA8D4CBCD0A70F49FE32ACDBCD10790D22F54`

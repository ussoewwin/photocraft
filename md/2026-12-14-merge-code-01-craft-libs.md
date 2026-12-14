# 01 — craft-libs Sync & Pin Alignment (`v1.3.1` / `7f0b3306fb`)

- **craft-libs merge:** `b69e9ab275` (`048ccbe35b..afab6167eb`, `288 files changed, 19663 insertions(+), 1467 deletions(-)`, `2` conflicts, `10` kept dual-modified files; post-merge clippy repair `7f0b3306fb` in `crates/aaf/src/aaf/turnover.rs`).
- **Release tag:** `v1.3.1` (`b7deaf126f` -> `d31ec1c2b6`, docs/changelog on top of `7f0b3306fb`).
- **Workspace pins updated:**
  - `Cargo.toml`: `47` `ussoewwin/craft-libs` entries -> `7f0b3306fb3cc14b74819aeee89247a341d8b837` (including newly added `craft-ps`); `14` `egui` patches -> `dab3e05b3ee4636814834c5d846e12ebcf133dc6`; `winit` -> `60d49bec0ab21a0f085dd0f89587771d42fdeda4`.
  - `crates/engine-core/Cargo.toml` (`craft-pcraft-tip`) and `crates/ipp/Cargo.toml` (`craft-ipp`) -> `ussoewwin/craft-libs` `7f0b3306fb3cc14b74819aeee89247a341d8b837`.
  - `Cargo.lock`: refreshed via `cargo metadata` (`109` `ussoewwin/craft-libs` package entries at `7f0b3306fb`).
- **craft-libs verification (`7f0b3306fb`):** `craftlibs_design_lint` `103` passed (1 slow, 0 skipped) (`90.47s`), `craftlibs_fork_tests` `6,634` (3 skipped) + `162` passed (`678.37s`), `craftlibs_clippy` exit 0 (`10.6s`), `craftlibs_workspace_tests` `29,833` passed (10 slow, 80 skipped) (`2982.99s`).

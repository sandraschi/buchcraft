# BuchCraft Build Log

## 2026-12-22 -- v0.3.0 (full release)

- **Gates** (`scripts/release.ps1`, clean clone, separate `CARGO_TARGET_DIR`): fmt, clippy `-D warnings`, 36 tests passed, 0 failed.
- **Checks on the shipped files**: checksums, MCP `initialize` and `tools/list`, window started and looked at. Silent install, start and uninstall; nothing left behind.
- **Result**: GitHub release v0.3.0; asset digests on GitHub match the local files.

# BuchCraft v0.4.0

## New in 0.4.0

- New: seven languages (English, German, French, Spanish, Japanese, Korean, Chinese), chosen in the top bar or under LLM & Settings. All except English and German are machine translated and not yet reviewed; the menu bar is English or German only.
- New: tax keys for reverse charge on services from abroad (`RC20`), goods to EU businesses (`IGL`), export (`EXP`), exempt small businesses (`KU`) and services taxed abroad (`NSTB`). An older ledger gets the tax accounts they need when it is next opened.
- Changed: an AI assistant connected over MCP can no longer approve a draft or lift a deletion ban. A person does that in the window or on the command line.
- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app.

## New in 0.3.0

- Retention lock: every entry carries a retention date (Germany, Austria, UK, US rules) and an optional legal hold; purging a locked entry is refused.
- Retention tools for the CLI and MCP, and a hold / release dialog in the journal.
- The chat dock and the LLM settings follow the language switch; they were German only.
- Menu bar: File, Edit, View, Window, Help.
- The database is upgraded when first opened (schema v2, additive).
- Shared window library updated to craft-biz v0.3.7.
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `buchcraft-0.4.0-setup.exe`: installer for your user account, no admin rights needed.
- `buchcraft-app.exe`: the desktop window.
- `buchcraft.exe`: command line and MCP server.
- `buchcraft-v0.4.0.mcpb`: extension for Claude Desktop.
- `buchcraft-0.4.0-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.

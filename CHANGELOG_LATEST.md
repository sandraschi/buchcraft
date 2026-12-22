# BuchCraft v0.3.0

Changes since v0.2.1.

## What is new

- Retention lock: every entry carries a retention date (Germany, Austria, UK, US rules) and an optional legal hold; purging a locked entry is refused.
- Retention tools for the CLI and MCP, and a hold / release dialog in the journal.
- The chat dock and the LLM settings follow the language switch; they were German only.
- Menu bar: File, Edit, View, Window, Help.
- The database is upgraded when first opened (schema v2, additive).
- Shared window library updated to craft-biz v0.3.7.
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `buchcraft-0.3.0-setup.exe`: installer for your user account, no admin rights needed.
- `buchcraft-app.exe`: the desktop window.
- `buchcraft.exe`: command line and MCP server.
- `buchcraft-v0.3.0.mcpb`: extension for Claude Desktop.
- `buchcraft-0.3.0-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.

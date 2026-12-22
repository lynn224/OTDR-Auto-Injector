# Security

- PAT is entered via hidden terminal prompt and exported only for the installer process.
- Never store PAT/API keys in repository, logs, JSON profile, workbook, or remote URL.
- Only the fixture file in this archive is uploaded. Do not upload unrelated files from Downloads.
- Codespace is stopped by EXIT trap. Stopped Codespaces may still consume storage quota until deleted.
- The token permissions required for automated creation are broad; prefer a short-lived token and revoke it after use.

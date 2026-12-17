# TidyFlow Desktop

Native Mac/Windows wrapper for [app.tidyflowapp.com](https://app.tidyflowapp.com).

The installed app loads the **live** site — not localhost.

## Build Windows EXE

### GitHub Actions
1. Actions → **Desktop Windows Installer** → Run workflow
2. Download artifact `TidyFlow-windows-setup`

### Local (on Windows)
```bash
npm ci
npm run desktop:build:win
```
Output: `src-tauri/target/release/bundle/nsis/*.exe`

### Mac DMG (on macOS)
```bash
npm ci
npm run desktop:build:mac
```

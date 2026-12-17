# TidyFlow Desktop

Native Mac/Windows wrapper for [app.tidyflowapp.com](https://app.tidyflowapp.com) by **Hindara Labs**.

Bundle ID: `com.hindaralabs.tidyflow`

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

## Build macOS DMG

### GitHub Actions
1. Actions → **Desktop macOS Installer** → Run workflow
2. Download artifact `TidyFlow-macos-dmg`

### Local (on macOS)
```bash
npm ci
npm run desktop:build:mac:universal
```

## Code signing

See [SIGNING.md](./SIGNING.md). Self-signed Windows signing does **not** remove SmartScreen warnings. macOS Gatekeeper trust requires a paid Apple Developer ID + notarization.

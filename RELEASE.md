# TidyFlow Desktop — ship DMG + EXE for your website

## Do you need to push web + restart PM2?

**Yes — for the desktop experience inside the app** (hide web sidebar, desktop top nav, native notification bridge).  
Those are small gated changes in `web/`. Deploy them like any other web release:

1. Push / pull on the server (`/var/www/tidyflow` or your path)
2. `npm run build` (or your usual build)
3. `npx prisma migrate deploy` (if pending) + `npx prisma generate` if needed
4. `pm2 restart mayaops-web` (PORT 3060)

**No — PM2 does not build the DMG/EXE.**  
Installers are built on a Mac (DMG) and a Windows PC (EXE), then you upload the files to your website (CDN / `public/downloads`).

| Piece | Where it lives | Action |
|-------|----------------|--------|
| Live TidyFlow product | Your server (PM2) | Deploy `web/` so desktop chrome works |
| `.dmg` / `.exe` installers | Built on Mac/Windows | Upload to website download links |
| Mobile app | Expo / stores | Unchanged |

---

## Build installers

### macOS DMG (on this Mac)

```bash
cd desktop
npm install
npm run desktop:build:mac
# Apple Silicon + Intel in one DMG:
npm run desktop:build:mac:universal
```

Output (typical):

`desktop/src-tauri/target/release/bundle/dmg/TidyFlow_0.1.0_*.dmg`  
(or under `target/universal-apple-darwin/release/bundle/dmg/` for universal builds)

**GitHub Actions:** Actions → **Desktop macOS Installer** → download `TidyFlow-macos-dmg`.

### Windows EXE (Windows PC or GitHub Actions)

**Option A — Windows PC**

```bash
cd desktop
npm install
npm run desktop:build:win
```

Output (typical):

`desktop/src-tauri/target/release/bundle/nsis/TidyFlow_0.1.0_x64-setup.exe`

**Option B — GitHub Actions (no Windows machine needed)**

1. Push the repo (including `desktop/`) to GitHub
2. Actions → **Desktop Windows Installer** → Run workflow
3. Download the `TidyFlow-windows-setup` artifact (`.exe`)
4. Upload that file to your website downloads folder

> Building Windows installers from macOS locally is not supported. Use a Windows PC or the workflow above.

---

## Put files on your website

Example:

```
https://tidyflowapp.com/downloads/TidyFlow-mac.dmg
https://tidyflowapp.com/downloads/TidyFlow-windows-setup.exe
```

Copy into your site’s public downloads folder (or S3/CDN), then link “Download for Mac” / “Download for Windows”.

Optional local folder for built artifacts:

```bash
mkdir -p desktop/dist-installers
cp src-tauri/target/release/bundle/dmg/*.dmg desktop/dist-installers/
```

---

## Branding included

- App icon from your TidyFlow mark (`tauri icon`)
- Premium splash loader before opening the live site
- NSIS header/sidebar artwork (Windows installer wizard)
- DMG layout sized for a clean drag-to-Applications install

---

## Signing (Hindara Labs)

Publisher identity and signing are documented in **[SIGNING.md](./SIGNING.md)**.

Summary:

- **Windows:** free self-signed Authenticode (`CN=Hindara Labs`) via GitHub Secrets — signs the app/NSIS installer and verifies with SignTool. **Does not remove SmartScreen warnings.**
- **macOS:** bundle ID `com.hindaralabs.tidyflow` + Hindara Labs metadata always. Developer ID signing + notarization only when Apple secrets are set (paid Apple Developer Program). **Free/ad-hoc builds do not get Gatekeeper trust.**

Unsigned or self-signed builds still work; users may need right-click → Open (Mac) or More info → Run anyway (Windows).

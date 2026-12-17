# TidyFlow Desktop — Code Signing (Hindara Labs)

Publisher: **Hindara Labs**  
Website: https://tidyflowapp.com  
Bundle ID: `com.hindaralabs.tidyflow`

This document covers free self-signed Windows signing and optional Apple Developer ID signing/notarization.  
**Self-signed ≠ commercially trusted.** Free signing does not remove SmartScreen or Gatekeeper warnings for public downloads.

---

## What free signing can and cannot do

| Approach | What you get | What you do **not** get |
|----------|--------------|-------------------------|
| Windows self-signed (`CN=Hindara Labs`) | Authenticode signature; Properties can show Hindara Labs; SignTool can verify the signature structure | No SmartScreen reputation; users still see Unknown publisher / More info → Run anyway |
| macOS without Apple Developer Program | Bundle ID + Hindara Labs metadata; local testing builds | No Gatekeeper trust; cannot notarize; public DMG downloads stay blocked/warned |
| macOS Developer ID + notarization (paid Apple Developer) | Gatekeeper-friendly distribution when notarized | Requires Apple Developer Program (~$99/year) |
| Windows OV/EV Authenticode (paid CA) | Trusted publisher identity + path to SmartScreen reputation | Not free; not configured here |

We never disable SmartScreen, Gatekeeper, or invent fake Apple certificates.

---

## GitHub Secrets

### Windows (self-signed or commercial PFX)

| Secret | Required | Description |
|--------|----------|-------------|
| `WINDOWS_CERTIFICATE` | For signing | Base64-encoded `.pfx` (no newlines preferred) |
| `WINDOWS_CERTIFICATE_PASSWORD` | For signing | Password used when exporting the `.pfx` |

If these are unset, Actions still builds an **unsigned** NSIS installer.

### macOS (Apple Developer Program only)

| Secret | Required | Description |
|--------|----------|-------------|
| `APPLE_CERTIFICATE` | For signing | Base64-encoded `.p12` (Developer ID Application) |
| `APPLE_CERTIFICATE_PASSWORD` | For signing | Password for the `.p12` |
| `KEYCHAIN_PASSWORD` | For signing | Any strong password for the temporary CI keychain |
| `APPLE_API_ISSUER` | Notarization (preferred) | App Store Connect API Issuer ID |
| `APPLE_API_KEY` | Notarization (preferred) | App Store Connect API Key ID |
| `APPLE_API_KEY_PATH_B64` | Notarization (preferred) | Base64 of the `.p8` private key file |
| `APPLE_ID` | Notarization (alt) | Apple ID email |
| `APPLE_PASSWORD` | Notarization (alt) | App-specific password |
| `APPLE_TEAM_ID` | Notarization (alt) | 10-character Team ID |

Signing needs the three certificate/keychain secrets. Notarization needs either the API key trio **or** Apple ID trio. Without them, Actions builds an unsigned DMG with Hindara Labs metadata only.

**Do not put a Windows `.pfx` into `APPLE_CERTIFICATE`.** That secret must be a base64 **Apple Developer ID** `.p12` from a paid Apple Developer account. Invalid Apple secrets are ignored and the macOS job builds **unsigned** (it should not fail the workflow).

If macOS Actions previously failed with `SecKeychainItemImport: Unable to decode`, delete these repo secrets (or replace with a real Apple `.p12`): `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `KEYCHAIN_PASSWORD`.

**Never commit** `.pfx`, `.p12`, `.p8`, `.cer`, private keys, or passwords. Local material belongs under `desktop/signing-local/` (gitignored).

---

## 1. Generate a Windows self-signed certificate (free)

On a **Windows** machine (PowerShell):

```powershell
cd desktop
.\scripts\generate-windows-selfsigned.ps1
```

The script:

- Creates a Code Signing certificate with subject `CN=Hindara Labs`
- Uses SHA-256
- Exports a `.pfx` and a `.pfx.b64` under `desktop/signing-local/`

Then in GitHub → Settings → Secrets and variables → Actions:

1. `WINDOWS_CERTIFICATE` = paste the entire `.b64` file contents  
2. `APPLE_*` secrets are unrelated — leave them empty for Windows-only  
3. `WINDOWS_CERTIFICATE_PASSWORD` = the password you typed

Re-run **Desktop Windows Installer**. The workflow imports the PFX, injects `certificateThumbprint` into `tauri.conf.json` at build time, signs with SHA-256 + DigiCert timestamp, and runs `signtool verify`.

### Manual OpenSSL alternative (advanced)

```bash
openssl req -x509 -newkey rsa:2048 -sha256 -days 1095 \
  -subj "/CN=Hindara Labs" \
  -keyout hindara-labs.key -out hindara-labs.crt -nodes
openssl pkcs12 -export -out hindara-labs.pfx \
  -inkey hindara-labs.key -in hindara-labs.crt \
  -name "Hindara Labs"
base64 -i hindara-labs.pfx | pbcopy   # macOS; on Windows use the .ps1 script
```

Still self-signed — SmartScreen will not trust it.

---

## 2. macOS Apple Developer signing (paid membership)

Only if you have an active **Apple Developer Program** membership and a **Developer ID Application** certificate:

1. In Keychain Access → My Certificates → export the private key as `.p12`
2. Base64 it:

```bash
base64 -i DeveloperID.p12 | pbcopy
```

3. Set `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `KEYCHAIN_PASSWORD`
4. For notarization (recommended for public downloads), create an App Store Connect API key and set `APPLE_API_ISSUER`, `APPLE_API_KEY`, `APPLE_API_KEY_PATH_B64`

Without membership: use the macOS Actions workflow for **unsigned** DMGs suitable for your own testing (right-click → Open). Do not expect Gatekeeper to accept them for website distribution.

---

## 3. Build installers

### GitHub Actions (recommended)

| Workflow | Artifact | Runner |
|----------|----------|--------|
| **Desktop Windows Installer** | `TidyFlow-windows-setup` | `windows-latest` |
| **Desktop macOS Installer** | `TidyFlow-macos-dmg` | `macos-latest` (universal) |

Trigger via push to `desktop/**` or **Actions → Run workflow**.

### Local Windows

```powershell
cd desktop
npm ci
npm run desktop:build:win
```

Output: `src-tauri/target/release/bundle/nsis/*-setup.exe`

To sign locally: import your PFX into `Cert:\CurrentUser\My`, set `bundle.windows.certificateThumbprint` temporarily (do not commit), then rebuild.

### Local macOS

```bash
cd desktop
npm ci
npm run desktop:build:mac
# or universal:
npm run desktop:build:mac:universal
```

With Apple credentials exported in the environment (`APPLE_SIGNING_IDENTITY`, optional notarization vars), Tauri signs/notarizes during build. See https://v2.tauri.app/distribute/sign/macos/

---

## 4. Signature verification

### Windows (SignTool)

```powershell
# Locate signtool from Windows SDK, then:
signtool verify /pa /v path\to\TidyFlow.exe
signtool verify /pa /v path\to\TidyFlow_*_x64-setup.exe
```

CI runs the same checks when `WINDOWS_CERTIFICATE` is present.

**Note:** `/pa` verifies Authenticode structure. A self-signed cert can “verify” while remaining untrusted by SmartScreen.

### macOS

```bash
codesign --verify --deep --strict --verbose=2 /path/to/TidyFlow.app
codesign -dv --verbose=4 /path/to/TidyFlow.app
spctl -a -vv -t install /path/to/TidyFlow.app
xcrun stapler validate /path/to/TidyFlow.app   # after notarization
```

Expected without Developer ID + notarization: `spctl` / `stapler` fail. That is normal for free builds.

---

## 5. Tauri identity (already configured)

| Field | Value |
|-------|-------|
| `identifier` | `com.hindaralabs.tidyflow` |
| `copyright` | `Copyright © Hindara Labs. All rights reserved.` |
| Windows digest | `sha256` |
| Windows timestamp | `http://timestamp.digicert.com` |
| macOS hardened runtime | `true` |
| Entitlements | `src-tauri/Entitlements.plist` |

`certificateThumbprint` and `signingIdentity` are **not** hard-coded in the repo. CI injects them from secrets.

---

## 6. Security checklist

- [ ] Secrets only in GitHub Actions Secrets (or local env), never in git  
- [ ] No `.pfx` / `.p12` / `.p8` in artifacts or commits  
- [ ] Do not log certificate passwords or private key material  
- [ ] Do not disable SmartScreen / Gatekeeper  
- [ ] Prefer a paid OV Windows cert + Apple Developer ID when you need public trust  

Web (`ci-cd.yml`) and mobile pipelines are unchanged by this signing setup.

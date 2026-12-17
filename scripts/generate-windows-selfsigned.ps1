# Generate a free self-signed Authenticode certificate for TidyFlow Desktop.
# Publisher: CN=Hindara Labs
#
# IMPORTANT:
# - Self-signed certificates do NOT establish Windows SmartScreen trust.
# - Users will still see "Unknown publisher" / SmartScreen warnings.
# - Never commit the .pfx, password, or private key.
#
# Run on Windows (PowerShell as a normal user):
#   cd desktop
#   .\scripts\generate-windows-selfsigned.ps1
#
# Then add GitHub Actions secrets:
#   WINDOWS_CERTIFICATE          = contents of the printed base64 (or .b64 file)
#   WINDOWS_CERTIFICATE_PASSWORD = the password you entered

param(
  [string]$OutDir = (Join-Path $PSScriptRoot "..\signing-local"),
  [string]$Subject = "CN=Hindara Labs",
  [int]$ValidYears = 3
)

$ErrorActionPreference = "Stop"

Write-Host ""
Write-Host "TidyFlow / Hindara Labs — self-signed Windows code-signing certificate"
Write-Host "This does NOT remove SmartScreen warnings for end users."
Write-Host ""

$securePassword = Read-Host -AsSecureString -Prompt "Enter a strong password for the .pfx export"
$plainPassword = [Runtime.InteropServices.Marshal]::PtrToStringAuto(
  [Runtime.InteropServices.Marshal]::SecureStringToBSTR($securePassword)
)
if ([string]::IsNullOrWhiteSpace($plainPassword)) {
  throw "Password cannot be empty."
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$pfxPath = Join-Path $OutDir "hindara-labs-tidyflow-codesign.pfx"
$b64Path = Join-Path $OutDir "hindara-labs-tidyflow-codesign.pfx.b64"

# Code Signing EKU: 1.3.6.1.5.5.7.3.3
$cert = New-SelfSignedCertificate `
  -Type CodeSigningCert `
  -Subject $Subject `
  -HashAlgorithm SHA256 `
  -KeyAlgorithm RSA `
  -KeyLength 2048 `
  -CertStoreLocation "Cert:\CurrentUser\My" `
  -NotAfter (Get-Date).AddYears($ValidYears) `
  -KeyExportPolicy Exportable `
  -KeySpec Signature

Export-PfxCertificate `
  -Cert $cert `
  -FilePath $pfxPath `
  -Password $securePassword | Out-Null

$bytes = [IO.File]::ReadAllBytes($pfxPath)
$b64 = [Convert]::ToBase64String($bytes)
[IO.File]::WriteAllText($b64Path, $b64)

Write-Host ""
Write-Host "Created:"
Write-Host "  PFX:      $pfxPath"
Write-Host "  Base64:  $b64Path"
Write-Host "  Subject: $($cert.Subject)"
Write-Host "  Thumbprint: $($cert.Thumbprint)"
Write-Host ""
Write-Host "GitHub Secrets to set (repo Settings → Secrets and variables → Actions):"
Write-Host "  WINDOWS_CERTIFICATE          = paste entire contents of the .b64 file"
Write-Host "  WINDOWS_CERTIFICATE_PASSWORD = the password you just entered"
Write-Host ""
Write-Host "Keep the .pfx / .b64 / password offline. Do not commit them."
Write-Host "Add signing-local/ to .gitignore if you keep files under desktop/."
Write-Host ""

# xfetch prebuilt installer for Windows
#
# Downloads the precompiled Windows binary from GitHub Releases, verifies its
# SHA256 checksum (and the cosign signature bundle when available), and
# installs it next to a user directory.
#
# Usage:
#   irm https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install-prebuilt.ps1 | iex
#   .\install-prebuilt.ps1 -Version 1.0.7 -BinDir C:\tools\bin
#   .\install-prebuilt.ps1 -RequireSignature
#   .\install-prebuilt.ps1 -AllowUnsigned
#   .\install-prebuilt.ps1 -NoChecksum -NoPath
#
# Verification:
#   SHA256SUMS is mandatory unless -NoChecksum is given. From v1.0.1 onward,
#   SHA256SUMS.bundle is expected and a missing bundle aborts unless
#   -AllowUnsigned is passed; older releases warn and use SHA-256 only. When
#   the bundle exists, cosign verifies it (keyless OIDC); if cosign is not
#   installed the installer warns and continues after the SHA-256 check unless
#   -RequireSignature is passed. -NoChecksum disables BOTH the SHA-256 and the
#   signature checks and is dangerous. -NoChecksum and -RequireSignature are
#   mutually exclusive.

[CmdletBinding()]
param(
    [Parameter()]
    [string]$Version = "",

    [Parameter()]
    [string]$BinDir = "",

    [Parameter()]
    [switch]$NoChecksum,

    [Parameter()]
    [switch]$NoPath,

    [Parameter()]
    [switch]$RequireSignature,

    [Parameter()]
    [switch]$AllowUnsigned
)

$ErrorActionPreference = "Stop"
$Repo = "xfetch-cli/xfetch"
$Project = "xfetch"
$Target = "x86_64-pc-windows-msvc"
$UserAgent = "xfetch-installer"

# Keyless (OIDC) signing identity used for release artifacts. Releases from
# $SignedMinVersion onward are expected to publish a SHA256SUMS.bundle; older
# releases are unsigned and only SHA-256 verified.
$SignedMinVersion = "1.0.1"
$SigningWorkflow = "https://github.com/xfetch-cli/xfetch/.github/workflows/release.yml"
$SigningOidcIssuer = "https://token.actions.githubusercontent.com"

function Write-Step($Message) { Write-Host "[xfetch] $Message" -ForegroundColor Cyan }
function Write-Ok($Message)   { Write-Host "[xfetch] $Message" -ForegroundColor Green }
function Write-Warn($Message) { Write-Host "[xfetch] $Message" -ForegroundColor Yellow }
function Fail($Message) {
    Write-Host "[xfetch] $Message" -ForegroundColor Red
    exit 1
}

# Fail before downloading anything: -NoChecksum disables signature
# verification, so asking for a required signature at the same time is a
# contradiction.
if ($NoChecksum -and $RequireSignature) {
    Fail "-NoChecksum and -RequireSignature are mutually exclusive: -NoChecksum disables signature verification."
}

# True when dotted numeric $Version is greater than or equal to $Minimum.
# Versions that [version] cannot parse are never treated as signed releases.
function Test-VersionAtLeast {
    param(
        [Parameter(Mandatory)]
        [string]$Version,
        [Parameter(Mandatory)]
        [string]$Minimum
    )

    $parsedVersion = $null
    $parsedMinimum = $null
    if (-not ([version]::TryParse($Version, [ref]$parsedVersion))) { return $false }
    if (-not ([version]::TryParse($Minimum, [ref]$parsedMinimum))) { return $false }
    return $parsedVersion -ge $parsedMinimum
}

# Records how this copy was installed. The updater reads it before falling
# back to path heuristics, so a prebuilt install and a manually copied build
# in the same directory are not confused.
function Write-InstallReceipt($Method, $Path, $Version, $Source, $SourcePath, $Repo, $Commit) {
    if (-not $env:LOCALAPPDATA) { return }
    try {
        $receiptDir = Join-Path $env:LOCALAPPDATA "xfetch"
        New-Item -ItemType Directory -Path $receiptDir -Force | Out-Null
        $receipt = [ordered]@{
            schema_version = 1
            method         = $Method
            path           = $Path
            installed_at   = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
        }
        if ($Version)    { $receipt.version = $Version }
        if ($Source)     { $receipt.source = $Source }
        if ($SourcePath) { $receipt.source_path = $SourcePath }
        if ($Repo)       { $receipt.repo = $Repo }
        if ($Commit)     { $receipt.commit = $Commit }
        $json = $receipt | ConvertTo-Json -Compress
        $utf8 = New-Object System.Text.UTF8Encoding -ArgumentList $false
        [System.IO.File]::WriteAllText((Join-Path $receiptDir "install.json"), $json, $utf8)
    } catch {
        Write-Warn "Could not write install receipt: $($_.Exception.Message)"
    }
}

# Windows PowerShell 5.1 defaults to older TLS versions; GitHub needs 1.2.
if ($PSVersionTable.PSVersion.Major -lt 6) {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
}

# Accept -Version v1.0.7 as well as 1.0.7.
if ($Version) {
    $Version = $Version -replace '^v', ''
}

# Resolve the release version (latest when not pinned).
if (-not $Version) {
    Write-Step "Resolving the latest release..."
    try {
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = $UserAgent } -TimeoutSec 30
        $Version = $release.tag_name -replace '^v', ''
    } catch {
        Fail "Cannot reach GitHub: $($_.Exception.Message)"
    }
}
if (-not $Version) {
    Fail "Could not determine the release version."
}

$Asset = "$Project-$Version-$Target.zip"
$BaseUrl = "https://github.com/$Repo/releases/download/v$Version"
$AssetUrl = "$BaseUrl/$Asset"
$SumsUrl = "$BaseUrl/SHA256SUMS"

# Default install directory: a per-user location, never Program Files.
if (-not $BinDir) {
    if ($env:LOCALAPPDATA) {
        $BinDir = Join-Path $env:LOCALAPPDATA "Programs\xfetch\bin"
    } elseif ($env:USERPROFILE) {
        $BinDir = Join-Path $env:USERPROFILE ".local\bin"
    } else {
        Fail "Cannot determine an install directory; pass -BinDir."
    }
}

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("xfetch-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TempDir | Out-Null

try {
    $archivePath = Join-Path $TempDir $Asset

    Write-Step "Downloading $Asset..."
    try {
        Invoke-WebRequest -Uri $AssetUrl -OutFile $archivePath -Headers @{ "User-Agent" = $UserAgent } -UseBasicParsing -TimeoutSec 300
    } catch {
        Fail "Download failed: $($_.Exception.Message)"
    }

    if (-not $NoChecksum) {
        Write-Step "Verifying SHA256..."
        $sumsPath = Join-Path $TempDir "SHA256SUMS"
        try {
            Invoke-WebRequest -Uri $SumsUrl -OutFile $sumsPath -Headers @{ "User-Agent" = $UserAgent } -UseBasicParsing -TimeoutSec 30
        } catch {
            Fail "Cannot download SHA256SUMS: $($_.Exception.Message)"
        }

        # Signature verification. The bundle is optional only for releases
        # before $SignedMinVersion or when -AllowUnsigned is explicit; a bundle
        # that is present but does not verify is always fatal.
        $bundleUrl = "$BaseUrl/SHA256SUMS.bundle"
        $bundlePath = Join-Path $TempDir "SHA256SUMS.bundle"
        $bundlePresent = $false
        try {
            Invoke-WebRequest -Uri $bundleUrl -OutFile $bundlePath -Headers @{ "User-Agent" = $UserAgent } -UseBasicParsing -TimeoutSec 30
            if ((Test-Path $bundlePath) -and ((Get-Item -Path $bundlePath).Length -gt 0)) {
                $bundlePresent = $true
            }
        } catch {
            # A 404 or any other download failure means the bundle is missing.
            if (Test-Path $bundlePath) {
                Remove-Item -Path $bundlePath -Force -ErrorAction SilentlyContinue
            }
        }

        $expectsSignature = Test-VersionAtLeast -Version $Version -Minimum $SignedMinVersion
        if (-not $bundlePresent) {
            if ($RequireSignature) {
                Fail "-RequireSignature was given but no signature bundle was found for v$Version ($bundleUrl). Refusing to install."
            }
            if ($expectsSignature) {
                if ($AllowUnsigned) {
                    Write-Warn "SHA256SUMS.bundle is missing for v$Version; continuing with SHA-256 only because -AllowUnsigned was given."
                } else {
                    Fail "SHA256SUMS.bundle is missing for v$Version, which is expected to be signed. Refusing to install. Re-run with -AllowUnsigned to accept SHA-256-only verification (not recommended)."
                }
            } else {
                Write-Warn "No signature bundle for v$Version (releases before v$SignedMinVersion were unsigned); SHA-256 only."
            }
        } elseif (-not (Get-Command cosign -ErrorAction SilentlyContinue)) {
            if ($RequireSignature) {
                Fail "-RequireSignature was given but cosign is not installed. Install cosign from https://docs.sigstore.dev/cosign/system_config/installation/ and retry."
            }
            Write-Warn "cosign is not installed - the signature for v$Version will NOT be verified."
            Write-Warn "Install cosign, or re-run with -RequireSignature to make this fatal."
        } else {
            $identity = "${SigningWorkflow}@refs/tags/v$Version"
            Write-Step "Verifying SHA256SUMS signature with cosign (keyless OIDC)..."
            & cosign verify-blob --bundle $bundlePath --certificate-identity $identity --certificate-oidc-issuer $SigningOidcIssuer $sumsPath
            if ($LASTEXITCODE -ne 0) {
                Fail "Signature verification failed for SHA256SUMS. Refusing to install. (cosign >= 2.2 with --bundle support is required; upgrade cosign and retry.)"
            }
            Write-Ok "Signature verified (keyless OIDC: $SigningWorkflow)."
        }

        $expected = $null
        foreach ($line in Get-Content $sumsPath) {
            if ($line -match [regex]::Escape($Asset)) {
                $expected = ($line -split '\s+')[0]
                break
            }
        }
        if (-not $expected) {
            Fail "SHA256SUMS does not list $Asset; refusing to install an unverified binary."
        }

        $actual = (Get-FileHash -Algorithm SHA256 -Path $archivePath).Hash.ToLower()
        if ($actual -ne $expected.ToLower()) {
            Fail "Checksum mismatch for $Asset (expected $expected, got $actual)."
        }
        Write-Ok "Checksum verified."
    } else {
        Write-Warn "-NoChecksum: skipping BOTH SHA-256 and signature verification. This is dangerous."
        Write-Warn "Only continue if you obtained this build from a trusted, authenticated source."
    }

    Write-Step "Extracting..."
    $stageDir = Join-Path $TempDir "stage"
    Expand-Archive -Path $archivePath -DestinationPath $stageDir -Force

    $binary = Get-ChildItem -Path $stageDir -Recurse -Filter "$Project.exe" | Select-Object -First 1
    if (-not $binary) {
        Fail "The archive does not contain $Project.exe."
    }

    New-Item -ItemType Directory -Path $BinDir -Force | Out-Null
    $installPath = Join-Path $BinDir "$Project.exe"
    # Stage next to the destination and move: a failed copy must never
    # truncate an existing installation.
    $tempPath = Join-Path $BinDir (".$Project.xfetch-tmp-" + [guid]::NewGuid().ToString("N"))
    try {
        Copy-Item -Path $binary.FullName -Destination $tempPath -Force
        Move-Item -Path $tempPath -Destination $installPath -Force
    } catch {
        Remove-Item -Path $tempPath -Force -ErrorAction SilentlyContinue
        Fail "Could not install the binary: $($_.Exception.Message)"
    }
    Write-Ok "Installed binary: $installPath"
    Write-InstallReceipt -Method "prebuilt" -Path $installPath -Version $Version -Source "install-prebuilt.ps1"

    if (-not $NoPath -and $env:OS -eq "Windows_NT") {
        $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
        if ($userPath -notlike "*$BinDir*") {
            [Environment]::SetEnvironmentVariable("Path", "$userPath;$BinDir", "User")
            Write-Ok "Added $BinDir to the user PATH (restart your terminal)."
        }
    }
} finally {
    Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Ok "Installation complete. Run '$Project' to start."

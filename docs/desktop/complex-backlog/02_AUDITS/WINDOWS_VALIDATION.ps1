param([string]$RepoRoot = (Get-Location).Path)
$ErrorActionPreference = 'Stop'
$RepoRoot = (Resolve-Path -LiteralPath $RepoRoot).Path
if ([Environment]::OSVersion.Platform -ne [System.PlatformID]::Win32NT) { throw 'This validation script must run on Windows.' }
# Keep all Cargo artifacts outside the repository so the source manifest never
# attempts to hash the large, frequently changing `target` tree. On CI, put them
# under RUNNER_TEMP so the exact build outputs can be uploaded as one artifact.
$buildRoot = if (-not [string]::IsNullOrWhiteSpace($env:RUNNER_TEMP)) {
    Join-Path $env:RUNNER_TEMP 'FileForge\Build'
} else {
    Join-Path $env:LOCALAPPDATA 'FileForge\Build'
}
$env:CARGO_TARGET_DIR = Join-Path $buildRoot 'target'
New-Item -ItemType Directory -Path $env:CARGO_TARGET_DIR -Force | Out-Null

function Invoke-ExternalChecked {
    param(
        [Parameter(Mandatory = $true)][string]$Executable,
        [Parameter(Mandatory = $false)][string[]]$CommandArgs = @()
    )
    if (-not (Get-Command -Name $Executable -ErrorAction SilentlyContinue)) {
        throw "Required executable not found in PATH: $Executable"
    }
    $output = & $Executable @CommandArgs
    $exitCode = $LASTEXITCODE
    if ($null -eq $exitCode -or $exitCode -ne 0) {
        throw "External command failed ($exitCode): $Executable $($CommandArgs -join ' ')"
    }
    return $output
}

function Assert-PrivateDirectoryAcl {
    param([Parameter(Mandatory = $true)][string]$Path)
    if (-not (Test-Path -LiteralPath $Path -PathType Container)) {
        throw "Expected secure cache directory was not created: $Path"
    }

    $acl = Get-Acl -LiteralPath $Path
    $broadPrincipals = @('S-1-1-0', 'S-1-5-32-545', 'S-1-5-11') # Everyone, BUILTIN\Users, Authenticated Users
    $writeMask = [int64](
        [Security.AccessControl.FileSystemRights]::Write -bor
        [Security.AccessControl.FileSystemRights]::Modify -bor
        [Security.AccessControl.FileSystemRights]::FullControl -bor
        [Security.AccessControl.FileSystemRights]::CreateFiles -bor
        [Security.AccessControl.FileSystemRights]::CreateDirectories -bor
        [Security.AccessControl.FileSystemRights]::Delete -bor
        [Security.AccessControl.FileSystemRights]::DeleteSubdirectoriesAndFiles -bor
        [Security.AccessControl.FileSystemRights]::ChangePermissions -bor
        [Security.AccessControl.FileSystemRights]::TakeOwnership
    )

    try {
        $ownerAccount = [Security.Principal.NTAccount]::new($acl.Owner)
        $ownerSid = $ownerAccount.Translate([Security.Principal.SecurityIdentifier]).Value
    } catch {
        throw "Could not resolve the cache directory owner identity; refusing ACL acceptance: $Path"
    }
    if ($broadPrincipals -contains $ownerSid) {
        throw "Cache directory owner is a broad principal ($ownerSid); refusing ACL acceptance: $Path"
    }

    foreach ($rule in $acl.Access) {
        if ($rule.AccessControlType -ne [Security.AccessControl.AccessControlType]::Allow) { continue }
        try {
            $sid = $rule.IdentityReference.Translate([Security.Principal.SecurityIdentifier]).Value
        } catch {
            # Unresolvable historical/domain SIDs cannot match the well-known
            # broad principals audited below; do not turn an unrelated SID
            # translation failure into a false security PASS/FAIL.
            continue
        }
        $rights = [int64]$rule.FileSystemRights
        if ($broadPrincipals -contains $sid -and (($rights -band $writeMask) -ne 0)) {
            throw "Cache directory grants write-capable ACL rights to broad principal $sid ($($rule.FileSystemRights)): $Path"
        }
    }
    Write-Host "PASS: owner is not a broad principal and no broad-principal write/delete/ownership ACE exists on $Path (owner: $($acl.Owner))" -ForegroundColor Green
}

Push-Location $RepoRoot
try {
    foreach ($item in @('package.json','src-tauri/Cargo.toml','src-tauri/rust-toolchain.toml','src-tauri/tauri.conf.json')) {
        if (-not (Test-Path -LiteralPath (Join-Path $RepoRoot $item))) { throw "Required file missing: $item" }
    }

    $node = (Invoke-ExternalChecked -Executable node -CommandArgs @('--version') | Out-String).Trim()
    $npm = (Invoke-ExternalChecked -Executable npm -CommandArgs @('--version') | Out-String).Trim()
    if ($node -ne 'v24.22.3' -or $npm -ne '11.19.1') {
        throw "Unsupported JS toolchain. Required Node v24.22.3 and npm 11.19.1. Found: $node / npm $npm"
    }
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = [Security.Principal.WindowsPrincipal]::new($identity)
    if ($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        Write-Warning 'This process is elevated/administrator. Cache ACL inspection below does not prove standard-user cache creation; a separate non-administrator Windows run remains required.'
    }

    foreach ($nativeTool in @('cl.exe', 'link.exe', 'rc.exe', 'cargo-audit.exe', 'cargo-deny.exe')) {
        if (-not (Get-Command -Name $nativeTool -ErrorAction SilentlyContinue)) {
            throw "Required Windows build/security tool missing: $nativeTool. Install the pinned RustSec tools and run from a Visual Studio Developer PowerShell with C++ build tools installed."
        }
    }

    Write-Host '1/16 Prepare only the npm lockfile when it is absent (do not run lifecycle scripts yet)' -ForegroundColor Cyan
    if (-not (Test-Path -LiteralPath 'package-lock.json')) {
        Invoke-ExternalChecked -Executable npm -CommandArgs @('install', '--package-lock-only', '--ignore-scripts', '--no-audit', '--no-fund')
    }
    Write-Host '2/16 Verify reproducible installation from the committed/generated lockfile' -ForegroundColor Cyan
    Invoke-ExternalChecked -Executable npm -CommandArgs @('ci', '--no-audit', '--no-fund')
    Write-Host '3/16 Install the Playwright browser engines required by the existing E2E suite' -ForegroundColor Cyan
    Invoke-ExternalChecked -Executable npx -CommandArgs @('playwright', 'install')
    Write-Host '4/16 Build the desktop Vite bundle before Cargo context generation' -ForegroundColor Cyan
    Invoke-ExternalChecked -Executable npm -CommandArgs @('run', 'desktop:vite-build')

    Push-Location (Join-Path $RepoRoot 'src-tauri')
    try {
        # rust-toolchain.toml is scoped to src-tauri; check versions only after
        # entering that directory so rustup selects the pinned 1.92.0 toolchain.
        $rust = (Invoke-ExternalChecked -Executable rustc -CommandArgs @('--version') | Out-String).Trim()
        if ($rust -notmatch '^rustc 1\.92\.0 ') {
            throw "Unsupported Rust toolchain. Required rustc 1.92.0. Found: $rust"
        }
        $installedTargets = (Invoke-ExternalChecked -Executable rustup -CommandArgs @('target', 'list', '--installed') | Out-String)
        if ($installedTargets -notmatch '(?m)^x86_64-pc-windows-msvc$') {
            throw 'Rust target x86_64-pc-windows-msvc is not installed; run rustup target add x86_64-pc-windows-msvc.'
        }
        Write-Host '5/16 Generate Cargo.lock on the actual Windows toolchain' -ForegroundColor Cyan
        if (-not (Test-Path 'Cargo.lock')) { Invoke-ExternalChecked -Executable cargo -CommandArgs @('generate-lockfile') }
        Write-Host '6/16 Validate the complete locked Cargo dependency graph' -ForegroundColor Cyan
        Invoke-ExternalChecked -Executable cargo -CommandArgs @('metadata', '--locked', '--format-version', '1') | Out-Null
        Write-Host '7/16 Check Rust formatting without modifying the working tree' -ForegroundColor Cyan
        Invoke-ExternalChecked -Executable cargo -CommandArgs @('fmt', '--all', '--', '--check')
        Write-Host '8/16 Compile all Rust targets with the locked dependency graph' -ForegroundColor Cyan
        Invoke-ExternalChecked -Executable cargo -CommandArgs @('check', '--locked', '--all-targets')
        Write-Host '9/16 Run the complete Rust test suite on NTFS (C:) and ReFS (D:), including cache ACL checks' -ForegroundColor Cyan
        $originalTemp = [Environment]::GetEnvironmentVariable('TEMP', 'Process')
        $originalTmp = [Environment]::GetEnvironmentVariable('TMP', 'Process')
        $originalAclRoot = [Environment]::GetEnvironmentVariable('FILEFORGE_ACL_TEST_ROOT', 'Process')
        $fileSystemCases = @(
            [pscustomobject]@{ Drive = 'C'; Expected = 'NTFS'; BasePath = $env:LOCALAPPDATA },
            [pscustomobject]@{ Drive = 'D'; Expected = 'ReFS'; BasePath = $env:RUNNER_TEMP }
        )
        try {
            foreach ($case in $fileSystemCases) {
                $volume = Get-Volume -DriveLetter $case.Drive -ErrorAction Stop
                if ($volume.FileSystem -ne $case.Expected) {
                    throw "Filesystem acceptance mismatch on $($case.Drive):. Expected $($case.Expected), found $($volume.FileSystem)."
                }
                if ([string]::IsNullOrWhiteSpace($case.BasePath)) {
                    throw "No writable base path configured for $($case.Drive): ($($case.Expected))."
                }
                $basePath = [System.IO.Path]::GetFullPath($case.BasePath)
                $baseDriveRoot = [System.IO.Path]::GetPathRoot($basePath)
                if (-not $baseDriveRoot.Equals("$($case.Drive):\", [StringComparison]::OrdinalIgnoreCase)) {
                    throw "The configured test base path $basePath is not on $($case.Drive):."
                }

                $testRoot = Join-Path $basePath ("FileForge-SecurityTests-" + [Guid]::NewGuid().ToString('N'))
                $aclRoot = Join-Path $testRoot 'acl-root'
                New-Item -ItemType Directory -Path $testRoot -Force | Out-Null
                try {
                    $env:TEMP = $testRoot
                    $env:TMP = $testRoot
                    if ($case.Drive -eq 'C') {
                        $env:FILEFORGE_ACL_TEST_ROOT = $aclRoot
                    } else {
                        [Environment]::SetEnvironmentVariable('FILEFORGE_ACL_TEST_ROOT', $null, 'Process')
                    }
                    Write-Host "Running Cargo tests with TEMP/TMP on $($case.Drive): ($($case.Expected)) at $testRoot" -ForegroundColor Yellow
                    Invoke-ExternalChecked -Executable cargo -CommandArgs @('test', '--locked', '--all-targets') | Out-Null
                    if ($case.Drive -eq 'C') {
                        Assert-PrivateDirectoryAcl -Path (Join-Path $aclRoot 'nested')
                    }
                } finally {
                    [Environment]::SetEnvironmentVariable('TEMP', $originalTemp, 'Process')
                    [Environment]::SetEnvironmentVariable('TMP', $originalTmp, 'Process')
                    [Environment]::SetEnvironmentVariable('FILEFORGE_ACL_TEST_ROOT', $originalAclRoot, 'Process')
                    if (Test-Path -LiteralPath $testRoot) {
                        Remove-Item -LiteralPath $testRoot -Recurse -Force -ErrorAction Stop
                    }
                }
            }
        } finally {
            [Environment]::SetEnvironmentVariable('TEMP', $originalTemp, 'Process')
            [Environment]::SetEnvironmentVariable('TMP', $originalTmp, 'Process')
            [Environment]::SetEnvironmentVariable('FILEFORGE_ACL_TEST_ROOT', $originalAclRoot, 'Process')
        }
        Write-Host '10/16 Run Clippy with warnings denied' -ForegroundColor Cyan
        Invoke-ExternalChecked -Executable cargo -CommandArgs @('clippy', '--locked', '--all-targets', '--', '-D', 'warnings')
        Write-Host '11/16 Audit the exact Cargo.lock against the RustSec advisory database' -ForegroundColor Cyan
        Invoke-ExternalChecked -Executable cargo -CommandArgs @('audit', '--file', 'Cargo.lock')
        Write-Host '12/16 Enforce Cargo advisory, duplicate-version and source policies' -ForegroundColor Cyan
        Invoke-ExternalChecked -Executable cargo -CommandArgs @('deny', '--locked', 'check', 'advisories', 'bans', 'sources')
    } finally { Pop-Location }

    Write-Host '13/16 Generate the software bill of materials outside the repository' -ForegroundColor Cyan
    $artifactRoot = if (-not [string]::IsNullOrWhiteSpace($env:RUNNER_TEMP)) {
        $env:RUNNER_TEMP
    } else {
        Join-Path $env:LOCALAPPDATA 'FileForge\Build\artifacts'
    }
    New-Item -ItemType Directory -Path $artifactRoot -Force | Out-Null
    $sbomPath = Join-Path $artifactRoot 'fileforge-sbom.cdx.json'
    if (Test-Path -LiteralPath $sbomPath) { Remove-Item -LiteralPath $sbomPath -Force }
    Invoke-ExternalChecked -Executable npm -CommandArgs @('run', 'sbom', '--', $sbomPath)
    Write-Host '14/16 Refresh repository integrity manifest after lockfile generation' -ForegroundColor Cyan
    Invoke-ExternalChecked -Executable npm -CommandArgs @('run', 'manifest:write')
    Write-Host '15/16 Run the existing web release gates' -ForegroundColor Cyan
    Invoke-ExternalChecked -Executable npm -CommandArgs @('run', 'verify')
    Write-Host '16/16 Build the Tauri desktop bundle' -ForegroundColor Cyan
    Invoke-ExternalChecked -Executable npm -CommandArgs @('run', 'desktop:build')
    Write-Host "PASS: automated Windows build/test gates completed. Lockfiles and SBOM are available for review; SBOM: $sbomPath. The automated filesystem matrix covered NTFS/ReFS plus inherited cache ACLs. exFAT/FAT32/removable-media, reparse races, disk-full and crash-recovery checks remain separate." -ForegroundColor Green
} finally { Pop-Location }

param(
  [Parameter(Mandatory = $true)][string]$Tag,
  [switch]$PinToolchain,
  [switch]$SkipBuild,
  [switch]$UseExistingArtifacts
)
$ErrorActionPreference = 'Stop'
$desk = Split-Path $PSScriptRoot -Parent
$repo = Split-Path $desk -Parent
if ($Tag -notmatch '^v\d+\.\d+\.\d+$') { throw "тег должен быть vX.Y.Z: $Tag" }

function Step([string]$name, [scriptblock]$action) {
  Write-Host "`n=== $name ===" -ForegroundColor Cyan
  & $action
}
# Никакого перенаправления stderr: в PS 5.1 при EAP=Stop оно даёт
# NativeCommandError даже при успешном exit code. Continue — только на вызов.
function External([string]$File, [string[]]$Arguments) {
  $prev = $ErrorActionPreference
  $ErrorActionPreference = 'Continue'
  try {
    & $File @Arguments
    $code = $LASTEXITCODE
  } finally {
    $ErrorActionPreference = $prev
  }
  if ($code -ne 0) { throw "$File $($Arguments -join ' ') -> код $code" }
}

Push-Location $desk
try {
  if ($PinToolchain) {
    Step "pin toolchain" { External powershell @('-NoProfile','-File','scripts\pin-toolchain.ps1') }
  }
  Step "lockfiles" { External powershell @('-NoProfile','-File','scripts\prepare-lockfiles.ps1') }
  Step "icons" { External powershell @('-NoProfile','-File','scripts\make-icons.ps1') }
  Step "ui" { External powershell @('-NoProfile','-File','scripts\prepare-ui.ps1') }
  Step "csp" { External python @('scripts\make-csp.py','--apply') }
  Step "bundle config" { External powershell @('-NoProfile','-File','scripts\configure-bundle.ps1') }
  Step "release preflight" { External python @('scripts\check-project.py','--release','--tag',$Tag) }
  Step "npm ci" { External npm @('ci') }
  Step "bridge contract" { External npm @('run','test:bridges') }
  Step "static audit" { External python @('scripts\run-local-audit.py') }
  Step "rust fmt" { External cargo @('fmt','--all','--','--check') }
  Step "rust clippy" { External cargo @('clippy','--locked','--workspace','--all-targets','--','-D','warnings') }
  Step "rust tests" { External cargo @('test','--locked','--workspace') }

  $bundleRoot = Join-Path $desk 'target\release\bundle'
  $haveArtifacts = (Test-Path -LiteralPath (Join-Path $bundleRoot 'nsis')) -or
                   (Test-Path -LiteralPath (Join-Path $bundleRoot 'msi'))

  if ($SkipBuild -and -not $UseExistingArtifacts) {
    Write-Host "`nGATES ONLY: все проверки зелёные." -ForegroundColor Green
    Write-Host "Установщик, SBOM и манифест НЕ созданы (сборка пропущена)." -ForegroundColor Yellow
    Write-Host "Полный релиз: scripts\release-prep.ps1 -Tag $Tag" -ForegroundColor Yellow
    return
  }
  if (-not $SkipBuild) {
    Step "installer build (первый запуск скачивает WiX/NSIS)" { External npm @('run','desktop:build') }
  } elseif (-not $haveArtifacts) {
    throw "-UseExistingArtifacts указан, но установщиков в target\release\bundle нет"
  }

  $dist = Join-Path $desk 'dist'
  $release = Join-Path $dist 'release'
  if (Test-Path -LiteralPath $release) { Remove-Item -LiteralPath $release -Recurse -Force }
  New-Item -ItemType Directory -Force -Path $release | Out-Null

  $copied = 0
  foreach ($kind in 'nsis', 'msi') {
    $source = Join-Path $bundleRoot $kind
    if (-not (Test-Path -LiteralPath $source)) { continue }
    Get-ChildItem -LiteralPath $source -File | Where-Object { $_.Extension -eq '.sig' } | ForEach-Object {
      throw "updater-подпись в каталоге сборки: $($_.Name); updater не реализован"
    }
    $destination = Join-Path $release $kind
    New-Item -ItemType Directory -Force -Path $destination | Out-Null
    Get-ChildItem -LiteralPath $source -File | ForEach-Object {
      if ($_.Extension -in '.exe', '.msi') {
        Copy-Item -LiteralPath $_.FullName -Destination $destination -Force
        $copied++
      }
    }
  }
  if ($copied -eq 0) { throw "установщики не найдены в target\release\bundle (nsis/msi)" }
  Write-Host "артефактов скопировано: $copied"

  Step "sbom" { External python @('scripts\sbom.py','--out','dist\sbom.cdx.json') }
  Step "checksums" { External powershell @('-NoProfile','-File','scripts\checksums.ps1','-ArtifactsDir','dist\release','-OutFile','dist\SHA256SUMS.txt') }
  Step "release verify" {
    External python @('scripts\verify-release.py','--project-root',$repo,'--artifacts','dist\release',
      '--sums','dist\SHA256SUMS.txt','--sbom','dist\sbom.cdx.json','--tag',$Tag)
  }
  Write-Host "`nRELEASE PREPARED: $dist" -ForegroundColor Green
  Write-Host "НЕ сделано: Authenticode-подпись, updater-артефакты, установка на чистом профиле." -ForegroundColor Yellow
} finally { Pop-Location }
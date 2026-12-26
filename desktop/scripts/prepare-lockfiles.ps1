param([switch]$Force)
$ErrorActionPreference = 'Stop'
$desk = Split-Path $PSScriptRoot -Parent

# PS 5.1: при EAP=Stop перенаправленный stderr нативной команды становится
# terminating error. Поэтому stderr НЕ перенаправляем, а на время вызова
# ставим Continue и проверяем код возврата явно.
function Invoke-Native([string]$File, [string[]]$Arguments) {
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

foreach ($tool in 'cargo', 'npm') {
  if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "$tool не найден в PATH" }
}
$cargoLockPath = Join-Path $desk 'Cargo.lock'
$npmLockPath = Join-Path $desk 'package-lock.json'

Push-Location $desk
try {
  if ($Force -or -not (Test-Path -LiteralPath $cargoLockPath)) {
    Invoke-Native 'cargo' @('generate-lockfile')
    Write-Host "Cargo.lock создан/обновлён"
  } else {
    # Согласованность лока авторитетно проверяют cargo clippy/test --locked
    # ниже по конвейеру. Дублирующий cargo metadata только качал бы крейты.
    Write-Host "Cargo.lock сохранён без изменений (воспроизводимость)"
  }
  if ($Force -or -not (Test-Path -LiteralPath $npmLockPath)) {
    Invoke-Native 'npm' @('install','--package-lock-only','--ignore-scripts')
    Write-Host "package-lock.json создан/обновлён"
  } else {
    Write-Host "package-lock.json сохранён без изменений"
  }
} finally { Pop-Location }

foreach ($p in @($cargoLockPath, $npmLockPath)) {
  if (-not (Test-Path -LiteralPath $p)) { throw "lock-файл не создан: $p" }
}
$cargoLock = [System.IO.File]::ReadAllText($cargoLockPath)
foreach ($crate in 'ff-core', 'fileforge-desktop') {
  if ($cargoLock -notmatch ('name = "' + [regex]::Escape($crate) + '"')) {
    throw "Cargo.lock не содержит рабочий крейт $crate"
  }
}
$npmLockText = [System.IO.File]::ReadAllText($npmLockPath)
if ($npmLockText.Length -lt 100) { throw "package-lock.json подозрительно мал" }
if ($npmLockText -notmatch '"lockfileVersion"\s*:\s*[2-9]') { throw "package-lock.json: ожидался lockfileVersion >= 2" }
if ($npmLockText -notmatch '"packages"\s*:') { throw "package-lock.json не содержит packages" }
Write-Host "lockfiles OK: Cargo.lock + package-lock.json" -ForegroundColor Green
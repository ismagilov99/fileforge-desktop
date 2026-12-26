$ErrorActionPreference = 'Stop'
$desk = Split-Path $PSScriptRoot -Parent
$path = Join-Path $desk 'rust-toolchain.toml'
$previous = if (Test-Path -LiteralPath $path) { [System.IO.File]::ReadAllText($path) } else { $null }

function Read-NativeOutput([string]$File, [string[]]$Arguments) {
  $prev = $ErrorActionPreference
  $ErrorActionPreference = 'Continue'
  try {
    $text = (& $File @Arguments 2>&1 | Out-String).Trim()
    $code = $LASTEXITCODE
  } finally {
    $ErrorActionPreference = $prev
  }
  return @{ Text = $text; Code = $code }
}

$probe = Read-NativeOutput 'rustc' @('--version')
if ($probe.Code -ne 0 -or -not $probe.Text) { throw "rustc --version не выполнен: $($probe.Text)" }
if ($probe.Text -notmatch 'rustc (\d+\.\d+\.\d+)') { throw "не разобрана версия rustc: $($probe.Text)" }
$version = $Matches[1]

$lines = @('[toolchain]', ('channel = "{0}"' -f $version), 'components = ["rustfmt", "clippy"]', 'profile = "minimal"')
[System.IO.File]::WriteAllText($path, ($lines -join "`r`n") + "`r`n", [System.Text.UTF8Encoding]::new($false))

Push-Location $desk
try { $check = Read-NativeOutput 'cargo' @('--version') } finally { Pop-Location }
if ($check.Code -ne 0) {
  if ($null -ne $previous) {
    [System.IO.File]::WriteAllText($path, $previous, [System.Text.UTF8Encoding]::new($false))
  }
  throw "закреплённый toolchain $version не разрешается. Установи: rustup toolchain install $version --profile minimal --component rustfmt clippy. Вывод: $($check.Text)"
}
Write-Host "toolchain pinned: $version ($($check.Text))" -ForegroundColor Green
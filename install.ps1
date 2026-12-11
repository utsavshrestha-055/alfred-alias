$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$repo = 'utsavshrestha-055/alfred-alias'
$version = $env:VERSION

function Write-Step($num, $msg) {
  Write-Host "[$num] " -ForegroundColor Yellow -NoNewline
  Write-Host $msg
}

function Write-Ok($msg) {
  Write-Host "  [OK] " -ForegroundColor Yellow -NoNewline
  Write-Host $msg
}

function Write-Info($msg) {
  Write-Host "  $msg" -ForegroundColor DarkGray
}

function Format-Bytes($bytes) {
  if ($bytes -ge 1MB) { return ('{0:N2} MB' -f ($bytes / 1MB)) }
  if ($bytes -ge 1KB) { return ('{0:N1} KB' -f ($bytes / 1KB)) }
  return "$bytes B"
}

Write-Host 'alfred-alias installer (Windows)' -ForegroundColor Yellow

if (-not $version) {
  Write-Step '1/5' 'Checking GitHub for the latest release...'
  try {
    $req = [System.Net.HttpWebRequest]::Create("https://github.com/$repo/releases/latest")
    $req.Method = 'GET'
    $req.AllowAutoRedirect = $false
    $req.UserAgent = 'alfred-alias-installer'
    $resp = $req.GetResponse()
    try {
      $loc = $resp.Headers['Location']
      if ($loc -match '/tag/v([^/?#]+)') {
        $version = $Matches[1].Trim()
      }
    } finally {
      $resp.Close()
    }
  } catch {
    $version = $null
  }
  if (-not $version) {
    $version = (Invoke-RestMethod "https://api.github.com/repos/$repo/releases/latest").tag_name.TrimStart('v')
  }
} else {
  $version = $version.TrimStart('v')
  Write-Step '1/5' "Using requested release v$version..."
}
if (-not $version) { throw 'GitHub returned a release response without a vX.Y.Z tag.' }
Write-Ok "Release: v$version"

Write-Step '2/5' 'Detecting operating system and CPU...'
$arch = $env:PROCESSOR_ARCHITECTURE
if ($arch -ne 'AMD64') {
  throw "Unsupported Windows architecture: $arch. Prebuilt Windows binaries target x86_64 (AMD64). You can build from source with Cargo."
}
$target = 'x86_64-pc-windows-msvc'
$dest = if ($env:INSTALL_DIR) { $env:INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'alfred-alias\bin' }
$exePath = Join-Path $dest 'alfred-alias.exe'
$asset = "alfred-alias-v$version-$target.exe"
$base = "https://github.com/$repo/releases/download/v$version"
Write-Ok "Platform: Windows ($arch) -> $target"
Write-Info "Destination: $exePath"

$tmp = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
New-Item -ItemType Directory $tmp | Out-Null

try {
  $prevProgress = $ProgressPreference
  $ProgressPreference = 'SilentlyContinue'
  try {
    Write-Step '3/5' "Downloading $asset..."
    Write-Info "$base/$asset"
    $assetFile = Join-Path $tmp $asset
    Invoke-WebRequest -UseBasicParsing "$base/$asset" -OutFile $assetFile
    $size = (Get-Item $assetFile).Length
    Write-Ok "Downloaded $asset ($(Format-Bytes $size))"

    Write-Step '4/5' 'Downloading SHA256SUMS...'
    Write-Info "$base/SHA256SUMS"
    $sumsFile = Join-Path $tmp 'SHA256SUMS'
    Invoke-WebRequest -UseBasicParsing "$base/SHA256SUMS" -OutFile $sumsFile
    Write-Ok 'Checksums downloaded'
  } finally {
    $ProgressPreference = $prevProgress
  }

  Write-Step '5/5' 'Verifying SHA-256 checksum and installing...'
  $line = Get-Content $sumsFile | Where-Object { $_ -match "\s\*?$([regex]::Escape($asset))$" } | Select-Object -First 1
  if (-not $line) { throw "Asset $asset missing from SHA256SUMS" }
  $expected = ($line -split '\s+')[0].ToLower()
  $actual = (Get-FileHash $assetFile -Algorithm SHA256).Hash.ToLower()
  if ($actual -ne $expected) { throw "SHA-256 checksum mismatch for $asset" }
  Write-Ok 'Checksum verified (SHA-256)'

  New-Item -ItemType Directory -Force $dest | Out-Null
  Copy-Item $assetFile $exePath -Force

  $installedVer = try { & $exePath --version 2>$null } catch { $null }
  if (-not $installedVer) { $installedVer = "alfred-alias v$version" }
  Write-Ok "Installed $installedVer to $exePath"

  $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
  $pathAdded = $false
  if (($userPath -split ';') -notcontains $dest) {
    [Environment]::SetEnvironmentVariable('Path', (($userPath.TrimEnd(';') + ';' + $dest).Trim(';')), 'User')
    $pathAdded = $true
  }

  Write-Host ''
  if ($pathAdded) {
    Write-Ok "Added $dest to your user PATH."
    Write-Info 'Open a new PowerShell window, then run: alfred-alias setup'
  } else {
    Write-Info "Next step: run 'alfred-alias setup' to connect PowerShell."
  }
} finally {
  Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

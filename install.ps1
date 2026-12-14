# LyraLine installer for Windows (PowerShell 5.1 or 7+).
#
#   irm https://raw.githubusercontent.com/abhilash-asokan/lyraline/main/install.ps1 | iex
#
# With options:
#   & ([scriptblock]::Create((irm https://raw.githubusercontent.com/abhilash-asokan/lyraline/main/install.ps1))) -Version v0.3.0
#   & ([scriptblock]::Create((irm …/install.ps1))) -Uninstall
#
# Puts lyraline.exe in %LOCALAPPDATA%\lyraline\bin, adds that to your user PATH
# and hooks your PowerShell profile between "# >>> lyraline >>>" markers.
param(
    [string]$Version = 'latest',
    [switch]$NoHook,
    [switch]$Uninstall
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'   # Invoke-WebRequest is slow with the progress bar

$repo  = 'abhilash-asokan/lyraline'
$dir   = Join-Path $env:LOCALAPPDATA 'lyraline\bin'
$exe   = Join-Path $dir 'lyraline.exe'
$begin = '# >>> lyraline >>>'
$end   = '# <<< lyraline <<<'

function Say($m)  { Write-Host "▸ $m" -ForegroundColor Magenta }
function Ok($m)   { Write-Host "  ✓ $m" -ForegroundColor Green }

function Remove-Hook {
    if (-not (Test-Path $PROFILE)) { return }
    $text = Get-Content $PROFILE -Raw
    if (-not $text -or -not $text.Contains($begin)) { return }
    $pattern = '(?s)\r?\n?' + [regex]::Escape($begin) + '.*?' + [regex]::Escape($end) + '\r?\n?'
    Set-Content -Path $PROFILE -Value ([regex]::Replace($text, $pattern, "`n").TrimEnd()) -Encoding utf8
    Ok "removed the hook from $PROFILE"
}

if ($Uninstall) {
    Say 'Uninstalling LyraLine'
    Remove-Hook
    if (Test-Path $exe) { Remove-Item $exe -Force; Ok "removed $exe" }
    Write-Host '  Your XP and config are kept in ~\.local\share\lyraline and ~\.config\lyraline.'
    return
}

# x64 build; Windows on ARM runs it through emulation.
$asset = 'lyraline-x86_64-pc-windows-msvc.zip'
$base = if ($Version -eq 'latest') { "https://github.com/$repo/releases/latest/download" }
        else { "https://github.com/$repo/releases/download/$Version" }

Say "Downloading $asset ($Version)"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('lyraline-' + [guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Invoke-WebRequest "$base/$asset" -OutFile (Join-Path $tmp $asset) -UseBasicParsing
    Invoke-WebRequest "$base/$asset.sha256" -OutFile (Join-Path $tmp "$asset.sha256") -UseBasicParsing
    $want = ((Get-Content (Join-Path $tmp "$asset.sha256") -Raw).Trim() -split '\s+')[0].ToLower()
    $got  = (Get-FileHash (Join-Path $tmp $asset) -Algorithm SHA256).Hash.ToLower()
    if ($want -ne $got) { throw "checksum mismatch for $asset (expected $want, got $got)" }
    Ok 'checksum verified'
    Expand-Archive (Join-Path $tmp $asset) -DestinationPath $tmp -Force
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    Copy-Item (Join-Path $tmp 'lyraline.exe') $exe -Force
    Ok (& $exe --version)
} finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (($userPath -split ';') -notcontains $dir) {
    [Environment]::SetEnvironmentVariable('Path', "$dir;$userPath", 'User')
    Ok "added $dir to your PATH (new terminals pick it up)"
}

if (-not $NoHook) {
    Say "Hooking into PowerShell ($PROFILE)"
    if (-not (Test-Path $PROFILE)) { New-Item -ItemType File -Path $PROFILE -Force | Out-Null }
    Remove-Hook   # re-running replaces the old block instead of duplicating it
    Add-Content -Path $PROFILE -Value "`n$begin`nInvoke-Expression (& '$exe' init powershell | Out-String)`n$end" -Encoding utf8
    Ok 'added hook'
}

Write-Host ''
Write-Host '  Done! Open a new terminal tab. Windows Terminal + a Nerd Font looks best.' -ForegroundColor Green
Write-Host '  Try: lyraline doctor · /theme · /stats'

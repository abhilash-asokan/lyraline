/// `exe` is already a single-quoted PowerShell string.
pub fn init(exe: &str) -> String {
    let slash = super::slash_powershell();
    format!(
        r#"# LyraLine for PowerShell. Add to $PROFILE:
#   Invoke-Expression (& lyraline init powershell | Out-String)
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$global:__LyraExe = {exe}
$global:__LyraLastId = (Get-History -Count 1).Id

function global:prompt {{
    $ok = $global:?
    $code = $global:LASTEXITCODE
    $st = if ($ok) {{ 0 }} elseif ($code -is [int] -and $code -ne 0) {{ $code }} else {{ 1 }}
    $jobs = @(Get-Job -State Running -ErrorAction SilentlyContinue).Count
    $a = @('prompt', '--shell', 'powershell', "--jobs=$jobs")
    $h = Get-History -Count 1
    if ($h -and $h.Id -ne $global:__LyraLastId) {{
        $global:__LyraLastId = $h.Id
        $ms = [int]($h.EndExecutionTime - $h.StartExecutionTime).TotalMilliseconds
        $a += @("--status=$st", "--duration-ms=$ms", '--ran', "--cmd=$($h.CommandLine)")
    }} else {{
        $a += @('--status=0')
    }}
    $out = & $global:__LyraExe @a
    $global:LASTEXITCODE = $code
    if (-not $out) {{ return "PS $($executionContext.SessionState.Path.CurrentLocation)> " }}
    $out -join "`n"
}}

{slash}
# Once per terminal window: nested shells inherit the marker and skip it.
if (-not $env:LYRALINE_SPLASH_SHOWN) {{
    $env:LYRALINE_SPLASH_SHOWN = '1'
    & $global:__LyraExe splash --auto
    & $global:__LyraExe update --ask
}}
"#
    )
}

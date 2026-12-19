# Proves that this setup can open an app, list its controls, press a button and save a screenshot.
. "$PSScriptRoot\lib.ps1"
try { Start-App smoke "$S\apps\prezop\prezop.exe" 8195 @('--sample'); $null=Send 'ui.set' @{tab='Insert'}; Start-Sleep 1
 "controls: $(@(Els).Count)"; "press: $(Press '3D Models')"; Start-Sleep -Milliseconds 500; "status: $((Send 'ui.inspect').result.status | ConvertTo-Json -Compress)"; Shot 'smoke'; "shot saved: $(Test-Path "$S\roots\smoke\shots\smoke.png")"
} finally { if($proc -and -not $proc.HasExited){ $proc.Kill() } }

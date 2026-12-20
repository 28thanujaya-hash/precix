# Asks the press helper to run a list. Same list files and same answers as steps.ps1.
# Usage: pwsh -NoProfile -File tools/ask.ps1 <presew|prezop|precix> <list file .ps1> <run name>
# The list may hold only Case lines with these steps: Click PickNew Names Look Mark SetBox Key TypeText Drag Run Start-Sleep, with fixed values (no variables, no other commands).
param([Parameter(Mandatory)][string]$App,[Parameter(Mandatory)][string]$ListFile,[Parameter(Mandatory)][string]$RunName)
$ErrorActionPreference='Stop'
$q=Join-Path (Split-Path $PSScriptRoot) 'roots\queue'; $id=[guid]::NewGuid().ToString('N')
$body=@{app=$App;run=$RunName;list=[IO.File]::ReadAllText([IO.Path]::GetFullPath($ListFile,(Get-Location).ProviderPath))}|ConvertTo-Json
[IO.File]::WriteAllText("$q\$id.tmp",$body); [IO.File]::Move("$q\$id.tmp","$q\$id.ask.json")
$end=(Get-Date).AddMinutes(16); $o="$q\$id.out.txt"
while(-not [IO.File]::Exists($o)){ if((Get-Date) -gt $end){ 'NO ANSWER from the press helper. Stop and write this in PROGRESS.md'; exit 1 }; Start-Sleep -Milliseconds 500 }
[IO.File]::ReadAllText($o)

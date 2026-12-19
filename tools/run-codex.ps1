# Runs Codex on PROMPT.md until PROGRESS.md says DONE. Codex works in its sandbox: it can write only in this folder.
Set-Location C:\Pre3\codex-check
$push=Start-Process pwsh -ArgumentList '-NoProfile','-File','C:\Pre3\codex-check\tools\push-results.ps1','-ProcId',$PID -WindowStyle Hidden -PassThru
"runner $PID push $($push.Id) started $(Get-Date -Format s)" | Set-Content roots\runner.txt
$ask='Read PROMPT.md in this folder and do all of it. Read results/PROGRESS.md first and continue from there. Read the tools before you use them. Keep going until every button is checked.'
for($i=1;$i -le 40;$i++){
  if((Get-Content results\PROGRESS.md -Raw) -match '(?m)^\W*DONE\b'){break}
  $t=Get-Date; "run $i $($t.ToString('s'))" | Add-Content roots\runner.txt
  $null | codex exec --skip-git-repo-check -s workspace-write -c 'windows.sandbox="unelevated"' -c 'model_reasoning_effort="medium"' -C 'C:\Pre3\codex-check' $ask *> "roots\codex-$i.log"
  "  ended $LASTEXITCODE $(Get-Date -Format s)" | Add-Content roots\runner.txt
  if(((Get-Date)-$t).TotalMinutes -lt 2){ "  too short, waiting 30 minutes" | Add-Content roots\runner.txt; Start-Sleep 1800 }
}

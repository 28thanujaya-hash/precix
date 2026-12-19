# Sends results to GitHub every 10 minutes while the given process runs, and once more when it ends.
param([int]$ProcId)
Set-Location C:\Pre3\codex-check
$an=git -C C:\Pre3\precix log -1 --format=%an; $ae=git -C C:\Pre3\precix log -1 --format=%ae
$env:GIT_AUTHOR_NAME=$an;$env:GIT_COMMITTER_NAME=$an;$env:GIT_AUTHOR_EMAIL=$ae;$env:GIT_COMMITTER_EMAIL=$ae
function Push-Now { git add -A 2>$null; git diff --cached --quiet; if($LASTEXITCODE -ne 0){ git commit -q -m 'Update the button check results.' }; git push -q origin codex-button-check }
while($ProcId -and (Get-Process -Id $ProcId -EA 0)){ Push-Now; Wait-Process -Id $ProcId -Timeout 600 -EA 0 }
Push-Now

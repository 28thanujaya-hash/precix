# Runs every command of PreseW on real content, with nothing chosen and with strange values, and reports when the program closes, hangs or breaks.
# Usage: pwsh -NoProfile -File tools/crash.ps1 <program.exe> <port> <setup names, comma between them>
param([string]$Exe,[int]$Port=8207,[string]$Setups='text,table,shape,chart,pic,list,eq,header')
$appName='presew'
. "$PSScriptRoot\lib.ps1"
function Raw($m,$p=@{}){ $script:n++; $wr.WriteLine((@{id=$n;method=$m;params=$p}|ConvertTo-Json -Compress -Depth 12)); while($true){$l=$rd.ReadLine(); if($null -eq $l){throw 'closed'}; if($l -match ('"id":\s*'+$n+'\b')){return $l}} }
function Run($c,$p=@{}){ $null=Cmd $c $p }
$script:long='The studio opened in spring and it has grown every month since then. Many visitors come to see the potters at work, and they often stay for a class in the afternoon. The team plans a second room next year so that more people can take part in the weekend classes.'
. "$PSScriptRoot\setups-presew.ps1"
# Never print, leave, open the internet, speak, send, or change the computer.
$skip='quit|exit|print(?!Layout|Preview)|openUrl|discord|update|agent|mail(?!ings)|share|default|download|dictate|readAloud|speak|translate|researcher|screenshot|screenClip|newWindow|newComparison|^file\.(open|save|export|close|recent)|pack|zotero|onlinePic|video|login|signIn|restart|feedback|bug|report'
$bad=@(); $count=0; $slow=@()
$bags=@(@{},@{value=$true;name='x';text='x';index=0;count=3;size=12},@{value=-1;index=999999;count=0;size=0;width=0;height=0;degrees=99999;page=9999;x=-5;y=-5;rows=0;columns=0;text='';style='';kind='';color='zzz'})
Start-App 'crash-run' $Exe $Port @('--sample')
$list=(Send 'engine.commands').result; $ids=@($list|%{ if($_ -is [string]){$_}else{$_.id} }|?{$_ -and $_ -notmatch $skip}); "commands: $($ids.Count)"
foreach($set in $Setups -split ','){
 foreach($bag in 0..2){ foreach($id in $ids){
  if($count % 50 -eq 0){ Set-Content "$S\roots\crash-progress.txt" "$(Get-Date -f T) $set values $bag $count of $($ids.Count*3*($Setups -split ',').Count), $($bad.Count) problems, now $id" }
  try{ if($count % 12 -eq 0){ Setup $set }; $count++; $t=Get-Date; $r=Send 'engine.execute' @{command=$id;params=$bags[$bag]}; $ms=((Get-Date)-$t).TotalMilliseconds; if($ms -gt 4000){$slow+="$set $id $bag $([int]$ms) ms"}
   if(-not $r.ok -and "$($r.error)" -match 'panick|internal|crash'){ $bad+="$set / $id / values $bag / $($r.error)" } }
  catch{ Start-Sleep 1; $state=if($proc.HasExited){"CLOSED $($proc.ExitCode)"}else{'NO ANSWER'}; $bad+="$set / $id / values $bag / $state"; Add-Content "$S\roots\crash-found.txt" $bad[-1]; "$set / $id / values $bag / $state"; if(-not $proc.HasExited){$proc.Kill();$proc.WaitForExit()}; Start-App 'crash-run' $Exe $Port @('--sample') } } }
 "$set done, $count commands run, $($bad.Count) problems" }
if(-not $proc.HasExited){$proc.Kill()}
'PROBLEMS:'; $bad; 'SLOW:'; $slow; 'finished'

# prezop: press a list of buttons. Usage: pwsh -NoProfile -File tools/press-prezop.ps1 <list file .ps1> <run name>
# The list file has lines such as: T <setup> <tab> <button> ...   and   L <setup> <tab>   (L lists the buttons of a tab)
param($ListFile,$RunName='prezop-run',$Exe)
$listPath=(Resolve-Path $ListFile).Path; $runName=$RunName; $theExe=$Exe
. "$PSScriptRoot\lib.ps1"
$k=0; $script:b64=[Convert]::ToBase64String([IO.File]::ReadAllBytes('D:\Claude\Pre3\codex-check\tools\sample.png'))
function St { $i=(Send 'ui.inspect').result; $d=(Send 'document.inspect'); [pscustomobject]@{doc=[string](J $d.result 9999999).GetHashCode();status=J $i.status 200;dlgs=J @($i.dialogs) 200;tool=J $i.tool 150;ui=J $i.ui 5000;show=J $i.showing 200;docs=@($i.documents).Count} }
function Setup($c){ $r=Cmd 'slide.new' @{layout='blank'}; switch($c){
 'text'{$r=Cmd 'insert.textBox' @{text='Hello world'}} 'table'{$r=Cmd 'insert.table' @{rows=3;cols=3}} 'chart'{$r=Cmd 'insert.chart' @{}}
 'pic'{$r=Cmd 'insert.picture' @{data=$b64;name='sample.png'}}
 'art'{$r=Cmd 'insert.smartArt' @{kind='process';items=@('One','Two','Three')}}  'mas'{$r=Cmd 'view.slideMaster' @{}} 'han'{$r=Cmd 'view.handoutMaster' @{}} 'not'{$r=Cmd 'view.notesMaster' @{}} }; if(-not $r.ok){"  setup $c : $($r.error)"} }
function T($ctx,$tab,$btn,$sub=$null){ $script:k++; $f="{0:d2}-{1}" -f $k,($btn -replace '[^A-Za-z]',''); Setup $ctx; $null=Send 'ui.set' @{tab=$tab}; Start-Sleep -Milliseconds 300; $x=St; $e1=Shot "$f-a"; $p=Press $btn
 if($sub -and $p -like 'ok*'){ Start-Sleep -Milliseconds 300; $null=Shot "$f-menu"; $c=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty,$sub); $m=@(foreach($w in Root){$w.FindAll($TS::Descendants,$c)}); $pp=$null; if($m -and $m[-1].TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern,[ref]$pp)){$pp.Invoke()}else{$p+=" sub missing"} }
 for($i=0;$i -lt 12;$i++){ Start-Sleep -Milliseconds 80; if($proc.HasExited){"$f CRASH";return}; $y=St; if((J $x 99999) -ne (J $y 99999)){break} }
 Start-Sleep -Milliseconds 200; $y=St; $e2=Shot "$f-b"; $d=foreach($q in 'doc','status','dlgs','tool','show','docs'){ if($x.$q -ne $y.$q){"$q=$($y.$q)"} }; if($x.ui -ne $y.ui){$d=@($d)+'ui changed'}
 "$f | $ctx/$tab/$btn $sub | $p | $($d -join ' ; ') $e2"
 if($y.show -ne 'null' -and $y.show){$null=Send 'show.end'}; $null=Send 'ui.dialog.cancel' @{dialog='top'}; $null=Send 'ui.tool.select' @{tool='select'} }
$exe=if($theExe){$theExe}else{"$S\apps\prezop\prezop.exe"}
function L($ctx,$tab){ Setup $ctx; $null=Send 'ui.set' @{tab=$tab}; Start-Sleep -Milliseconds 400; "== $ctx / ${tab}: " + ((Els | ? { $_.Current.BoundingRectangle.Y -lt 420 -and $_.Current.ControlType.ProgrammaticName -match "Button|Spinner|Edit|Combo|CheckBox|ListItem|MenuItem|TabItem" } | % { "$($_.Current.Name) [$($_.Current.ControlType.ProgrammaticName -replace "ControlType.")$(if(-not $_.Current.IsEnabled){",grey"})]" }) -join "; ") }
try { Start-App $runName $exe 8202 @('--sample'); Top
. $listPath
"exited $($proc.HasExited)"
} finally { if($proc -and -not $proc.HasExited){ $proc.Kill() } }

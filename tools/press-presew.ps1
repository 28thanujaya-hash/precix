# presew: press a list of buttons. Usage: pwsh -NoProfile -File tools/press-presew.ps1 <list file .ps1> <run name>
# The list file has lines such as: T <setup> <tab> <button> ...   and   L <setup> <tab>   (L lists the buttons of a tab)
param($ListFile,$RunName='presew-run',$Exe)
$listPath=(Resolve-Path $ListFile).Path; $runName=$RunName; $theExe=$Exe
. "$PSScriptRoot\lib.ps1"
 $k=0
Add-Type -AssemblyName System.Drawing
# PreseW cannot photograph its own window here, so this draws the document page. Use Els to see menus and boxes.
function Grab($f,$page=1){ $r=Send 'ui.render' @{path="$S\roots\$runName\shots\$f.png";page=$page;scale=1.2}; if(-not $r.ok){"picture failed: $($r.error)"} }
function St { $i=(Send 'ui.inspect').result; $dr=Send 'document.inspect'; $d=J $dr.result 9999999; [pscustomobject]@{doc=if($dr.ok){[string]$d.GetHashCode()}else{$dr.error};status=J $i.status 300;dlgs=J @($i.dialogs|%{$_.key}) 300;ui=J $i.ui 5000;sel=J $dr.result.selection 200;docs=@($i.documents).Count} }
$script:b64=[Convert]::ToBase64String([IO.File]::ReadAllBytes("$S\tools\sample.png"))
function Setup($c){ switch($c){
 'para'{$r=Cmd 'select.text' @{text='Studio'}}
 'table'{$null=Cmd 'select.text' @{text='Studio'};$null=Cmd 'select.collapse' @{end=$true};$r=Cmd 'insert.table' @{rows=3;cols=3}}
 'pic'{$null=Cmd 'select.text' @{text='Studio'};$null=Cmd 'select.collapse' @{end=$true};$r=Cmd 'insert.picture' @{data=$b64}}
 'shape'{$null=Cmd 'select.text' @{text='Studio'};$null=Cmd 'select.collapse' @{end=$true};$r=Cmd 'insert.shape' @{kind='ellipse'}}
 'chart'{$null=Cmd 'select.text' @{text='Studio'};$null=Cmd 'select.collapse' @{end=$true};$r=Cmd 'insert.chart' @{type='column'}}
 'hf'{$r=Cmd 'insert.editHeader'}
 'eq'{$null=Cmd 'select.text' @{text='Studio'};$null=Cmd 'select.collapse' @{end=$true};$r=Cmd 'insert.equation' @{linear='a+b';edit=$true}}
 }; if(-not $r.ok){"  setup $c : $($r.error)"} }
function T($ctx,$tab,$btn,$idx=0,$sub=$null){ $script:k++; $f="{0:d2}-{1}" -f $k,($btn -replace '[^A-Za-z]',''); Setup $ctx; $null=Cmd 'ui.tab' @{tab=$tab}; Start-Sleep -Milliseconds 250; $x=St; Grab "$f-a"
 $p=Press $btn $idx; if($sub -and $p -like 'ok*'){ Start-Sleep -Milliseconds 250; Grab "$f-menu"; "   open menu: "+((Els|?{$_.Current.ControlType.ProgrammaticName -match "MenuItem|ListItem"}|%{$_.Current.Name}|select -First 60) -join "; "); $c=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty,$sub); $m=@(foreach($w in Root){$w.FindAll($TS::Descendants,$c)})|?{$_.Current.ControlType.ProgrammaticName -match 'MenuItem|Button|ListItem|Radio|Check'}; if($m){$pp=$null; if(@($m)[-1].TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern,[ref]$pp)){$pp.Invoke()}else{$p+=' sub-nopattern'}}else{$p+=" sub '$sub' missing"} }
 for($i=0;$i -lt 8;$i++){ Start-Sleep -Milliseconds 80; if($proc.HasExited){"$f CRASH";return}; $y=St; if((J $x 99999) -ne (J $y 99999)){break} }
 Start-Sleep -Milliseconds 350; Grab "$f-b"; $d=foreach($q in 'doc','status','dlgs','sel','docs'){ if($x.$q -ne $y.$q){"$q=$($y.$q)"} }; if($x.ui -ne $y.ui){$d+=' ; ui changed'}
 "$f | $ctx/$tab/$btn $sub | $p | $($d -join ' ; ')"
 foreach($z in 1..3){ $null=Send 'ui.dialog.cancel' @{dialog='top'} }; foreach($z in 1..6){ $null=Cmd 'edit.undo' }; $null=Cmd 'insert.closeHeader' }
$exe=if($theExe){$theExe}else{"$S\apps\presew\presew.exe"}
function L($ctx,$tab){ Setup $ctx; $null=Cmd 'ui.tab' @{tab=$tab}; Start-Sleep -Milliseconds 400; "== $ctx / ${tab}: " + ((Els | ? { $_.Current.BoundingRectangle.Y -lt 420 -and $_.Current.ControlType.ProgrammaticName -match "Button|Spinner|Edit|Combo|CheckBox|ListItem|MenuItem|TabItem" } | % { "$($_.Current.Name) [$($_.Current.ControlType.ProgrammaticName -replace "ControlType.")$(if(-not $_.Current.IsEnabled){",grey"})]" }) -join "; ") }
try { Start-App $runName $exe 8201 @('--sample'); Top
. $listPath
"exited $($proc.HasExited)"
} finally { if($proc -and -not $proc.HasExited){ $proc.Kill() } }

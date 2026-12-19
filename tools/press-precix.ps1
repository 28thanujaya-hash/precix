# precix: press a list of buttons. Usage: pwsh -NoProfile -File tools/press-precix.ps1 <list file .ps1> <run name>
# The list file has lines such as: T <setup> <tab> <button> ...   and   L <setup> <tab>   (L lists the buttons of a tab)
param($ListFile,$RunName='precix-run',$Exe)
$listPath=(Resolve-Path $ListFile).Path; $runName=$RunName; $theExe=$Exe
. "$PSScriptRoot\lib.ps1"

$k=0
function State { $i=(Send 'ui.inspect').result; $d=(Send 'document.inspect').result; [pscustomobject]@{msg=J $i.message 400;note=(J $i.notice 300)+(J $i.toast 300);dlg=J $i.dialog 300;back=$i.backstage;tab=$i.ui.ribbonTab;obj=J $i.selectedObject;undo=@($d.undo).Count;last=J (@($d.undo)|select -Last 1);wins=@($i.windows).Count;sheets=(@($d.sheets).name -join ',');jr=@((Send 'engine.journal').result).Count} }
function CloseDocs { foreach($w in @((Send "window.list").result | ? { -not $_.active })){ $null=Cmd "window.close" @{window=$w.window;force=$true} } }
function Setup($ctx){ if($ctx -eq "x"){return}
 $r=Cmd 'file.new' @{sample='sales'}; if(-not $r.ok){"  setup new: $($r.error)"}
 CloseDocs; switch($ctx){
  'plain' { $null=Cmd 'selection.set' @{range='M30'} }
  'table' { $null=Cmd 'selection.set' @{range='C6'} }
  'chart' { $r=Send 'ui.object.select' @{id=2;kind='chart'}; if(-not $r.ok){"  setup: $($r.error)"} }
  'shape' { $r=Cmd 'insert.shape' @{kind='rectangle';at='C14'}; $null=Cmd 'insert.shape' @{kind='ellipse';at='F14'}; "  shape reply: $(J $r 200)"; $id=@((Cmd "arrange.selectionPane").result | % { $_.objects ?? $_ } | ? { $_.kind -eq "shape" })[0].id; $r=Send 'ui.object.select' @{id=$id;kind='shape'}; if(-not $r.ok){"  setup: $($r.error)"} }
  'picture' { $r=Cmd 'insert.picture' @{path="$S\tools\sample.png";at='C14'}; if(-not $r.ok){"  setup pic: $($r.error)"}; $r=Send 'ui.object.select' @{id=$r.result.image;kind='image'}; if(-not $r.ok){"  setup pic: $($r.error)"} }
  'slicer' { $r=Cmd 'table.insertSlicer' @{table='Sales';column='Region';at='C14'}; $id=@((Cmd "arrange.selectionPane").result | % { $_.objects ?? $_ } | ? { $_.kind -eq "slicer" })[0].id; $r=Send 'ui.object.select' @{id=$id;kind='slicer'}; if(-not $r.ok){"  setup: $(J $r)"} }
  'pivot' { $r=Cmd 'insert.pivotTable' @{source='Sales';rows=@('Region');values=@('Q1','Q2')}; if(-not $r.ok){"  setup: $($r.error)"}; $null=Cmd 'selection.set' @{range='A5'} }
 } }
function T($ctx,$tab,$btn,$idx=0){
 $script:k++; Setup $ctx; Start-Sleep -Milliseconds 250; $r=Send 'ui.ribbon' @{tab=$tab}; $f="{0:d2}-{1}" -f $k,($btn -replace '[^A-Za-z]','')
 $null=Shot "$f-a"; $a=State; $p='?'; try { $p=Press $btn $idx } catch { $p="ERR $($_.Exception.Message)" }
 if($p -notlike 'ok*'){ "$f | $ctx/$tab/$btn | $p | tab now $($a.tab)"; return }
 for($i=0;$i -lt 8;$i++){ Start-Sleep -Milliseconds 60; if($proc.HasExited){"$f | $ctx/$tab/$btn | CRASH";return}; $b=State; if((J $a) -ne (J $b)){break} }
 $e2=Shot "$f-b"; $fa="$S\roots\$name\shots\$f-a.png"; $fb="$S\roots\$name\shots\$f-b.png"; $same=if((Test-Path $fa) -and (Test-Path $fb)){(Get-FileHash $fa).Hash -eq (Get-FileHash $fb).Hash}else{"NOPIC"}; if($e2){"   $e2"}
 $d=foreach($q in 'msg','note','dlg','back','obj','undo','last','wins','sheets','jr'){ if($a.$q -ne $b.$q){"$q=$($b.$q)"} }
 "$f | $ctx/$tab/$btn | same=$same | $($d -join ' ; ')"
 $null=Send 'ui.dialog.cancel'
}
$exe=if($theExe){$theExe}else{"$S\apps\precix\precix.exe"}
function L($ctx,$tab){ Setup $ctx; $null=Send 'ui.ribbon' @{tab=$tab}; Start-Sleep -Milliseconds 400; "== $ctx / ${tab}: " + ((Els | ? { $_.Current.BoundingRectangle.Y -lt 420 -and $_.Current.ControlType.ProgrammaticName -match "Button|Spinner|Edit|Combo|CheckBox|ListItem|MenuItem|TabItem" } | % { "$($_.Current.Name) [$($_.Current.ControlType.ProgrammaticName -replace "ControlType.")$(if(-not $_.Current.IsEnabled){",grey"})]" }) -join "; ") }
try { Start-App $runName $exe 8203 @('--sample','sales'); Top
. $listPath
"exited $($proc.HasExited)"
} finally { if($proc -and -not $proc.HasExited){ $proc.Kill() } }

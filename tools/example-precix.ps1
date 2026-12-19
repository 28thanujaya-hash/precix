. "$PSScriptRoot\lib.ps1"
$exe="$S\apps\precix\precix.exe"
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
try { Start-App precixO $exe 8186 @('--sample','sales'); Top
T plain "Home" "Office Clipboard"
T plain "Insert" "Forms"
T plain "Draw" "Action Pen"
T plain "Draw" "Can't Repeat"
T plain "Draw" "Ink Replay"
T plain "Draw" "Ink to Math"
T plain "Draw" "Pen"
T plain "Draw" "Lasso Select"
T plain "Formulas" "Insert Python"
T plain "Formulas" "Editor"
T plain "Formulas" "Initialization"
T plain "Formulas" "Reset"
T plain "Data" "From Picture"
T plain "Data" "Convert to Linked Data"
T plain "Data" "Existing Connections"
T plain "Data" "Recent Sources"
T plain "Review" "Hide Ink"
T plain "Review" "Unshare Workbook"
T plain "View" "Reset Window Position"
T plain "View" "Synchronous Scrolling"
T plain "View" "Focus Cell"
T plain "View" "Navigation"
T plain "Automate" "Office Scripts"
T plain "Automate" "View Scripts"
T plain "Help" "Community"
T plain "Help" "Contact Support"
T plain "Help" "Excel Blog"
T plain "Help" "Feedback"
T plain "Help" "Get Excel Mobile App"
T plain "Help" "Show Training"
T plain "Help" "What's New"
T plain "Page Layout" "Effects"
T plain "Page Layout" "Background..."
T table "Insert" "PivotChart"
T table "Insert" "Recommended PivotTables"
T table "Data" "Advanced..."
T slicer "Slicer" "Slicer Styles"
T slicer "Slicer" "Slicer Caption"
T slicer "Slicer" "Report Connections"
T chart "Format" "Shape Effects"
T chart "Format" "Alt Text"
T shape "Shape Format" "Shape Effects"
T shape "Shape Format" "Edit Points"
T shape "Shape Format" "Alt Text"
T shape "Shape Format" "Text Outline"
T picture "Shape Format" "Change Picture"
T picture "Shape Format" "Reset Picture"
T picture "Shape Format" "Compress Pictures"
T picture "Shape Format" "Picture Border"
T picture "Shape Format" "Picture Styles"
T picture "Shape Format" "Picture Effects"
T picture "Shape Format" "Artistic Effects"
T picture "Shape Format" "Corrections"
T picture "Shape Format" "Transparency"
T picture "Shape Format" "Remove Background"
T pivot "PivotTable Analyze" "Filter Connections"
T pivot "PivotTable Analyze" "Move PivotTable"
T pivot "PivotTable Analyze" "PivotTable Name"
T pivot "PivotTable Analyze" "PivotField Name"
T pivot "Design" "Blank Rows"
T plain Insert PivotTable; T plain Insert Equation; T plain Insert Slicer
foreach($b in "Colors","Fonts","Page Setup","Width","Height","Scale","Align","Bring Forward","Send Backward","Group","Rotate","Selection Pane..."){ T plain "Page Layout" $b }
foreach($b in "Advanced","Consolidate...","From Table/Range","Properties","Queries & Connections","Refresh All"){ T table Data $b }
foreach($b in "Previous Comment","Next Comment"){ T plain Review $b }
foreach($b in "New","Custom Views...","Split","Hide","Unhide...","Macros","Options"){ T plain View $b }
T plain Automate "New Script"
foreach($b in "Properties","Refresh","Summarize with PivotTable"){ T table "Table Design" $b }
foreach($b in "Change Colors","Move Chart...","Quick Layout"){ T chart "Chart Design" $b }
foreach($b in "Format Selection","Shape Fill","Shape Outline","Bring Forward","Send Backward","Group","Rotate","Selection Pane..."){ T chart "Format" $b }
foreach($b in "Subtotals","Grand Totals","Report Layout","Banded Rows","Banded Columns"){ T pivot "Design" $b }
foreach($b in "Edit Shape","Shape Fill","Shape Outline","Bring Forward","Send Backward","Group","Rotate","Align","Selection Pane..."){ T shape "Shape Format" $b }
foreach($b in "Slicer Caption","Bring Forward","Group","Rotate"){ T slicer "Slicer" $b }
foreach($b in "PivotChart","Insert Slicer...","Field List","Field Settings","Collapse Field","Expand Field","Refresh","Change Data Source...","Options"){ T pivot "PivotTable Analyze" $b }
foreach($x in @('plain','Home'),@('plain','Insert'),@('plain','Draw'),@('plain','Page Layout'),@('plain','Formulas'),@('table','Data'),@('plain','Review'),@('plain','View'),@('plain','Automate'),@('plain','Help'),@('chart','Chart Design'),@('chart','Format'),@('shape','Shape Format'),@('slicer','Slicer'),@('pivot','PivotTable Analyze'),@('pivot','Design')){ $c,$tb=$x; Setup $c; $null=Send 'ui.ribbon' @{tab=$tb}; Start-Sleep -Milliseconds 300; $null=Shot "tab-$c-$tb"; "LIST {0}/{1}: {2}" -f $c,$tb,((Els|?{$_.Current.ControlType.ProgrammaticName -match "Button|MenuItem|CheckBox" -and $_.Current.BoundingRectangle.Y -lt 260}|%{"$($_.Current.Name)$(if(-not $_.Current.IsEnabled){"(grey)"})@$([int]$_.Current.BoundingRectangle.X)"}) -join "; ") }
"exited: $($proc.HasExited)"
} finally { if($proc -and -not $proc.HasExited){ $proc.Kill() } }



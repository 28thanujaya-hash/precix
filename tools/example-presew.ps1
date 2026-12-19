. "$PSScriptRoot\lib.ps1"
$exe="$S\apps\presew\presew.exe"; $k=0
Add-Type -AssemblyName System.Drawing
function Grab($f){ $proc.Refresh(); $r=[W.R+RECT]::new(); [void][W.R]::GetWindowRect((Big),[ref]$r); $b=[Drawing.Bitmap]::new($r.R-$r.L,$r.B-$r.T); $g=[Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($r.L,$r.T,0,0,$b.Size); $b.Save("$S\roots\$name\shots\$f.png"); $g.Dispose(); $b.Dispose() }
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
 $p=Press $btn $idx; if($sub -and $p -like 'ok*'){ Start-Sleep -Milliseconds 250; Grab "$f-menu"; $c=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty,$sub); $m=@(foreach($w in Root){$w.FindAll($TS::Descendants,$c)})|?{$_.Current.ControlType.ProgrammaticName -match 'MenuItem|Button|ListItem|Radio|Check'}; if($m){$pp=$null; if(@($m)[-1].TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern,[ref]$pp)){$pp.Invoke()}else{$p+=' sub-nopattern'}}else{$p+=" sub '$sub' missing"} }
 for($i=0;$i -lt 8;$i++){ Start-Sleep -Milliseconds 80; if($proc.HasExited){"$f CRASH";return}; $y=St; if((J $x 99999) -ne (J $y 99999)){break} }
 Start-Sleep -Milliseconds 350; Grab "$f-b"; $d=foreach($q in 'doc','status','dlgs','sel','docs'){ if($x.$q -ne $y.$q){"$q=$($y.$q)"} }; if($x.ui -ne $y.ui){$d+=' ; ui changed'}
 "$f | $ctx/$tab/$btn $sub | $p | $($d -join ' ; ')"
 foreach($z in 1..3){ $null=Send 'ui.dialog.cancel' @{dialog='top'} }; foreach($z in 1..6){ $null=Cmd 'edit.undo' }; $null=Cmd 'insert.closeHeader' }
try { Start-App presewN $exe 8181 @('--sample'); Top
J (Send 'document.inspect') 600; foreach($c in 'table','pic','shape','chart','hf','eq'){ Setup $c; Start-Sleep -Milliseconds 300; "$c tabs: " + ((Els | ? { $_.Current.ControlType.ProgrammaticName -match 'TabItem' } | % { $_.Current.Name } | select -Skip 13) -join ','); Grab "ctx-$c"; foreach($z in 1..4){$null=Cmd 'edit.undo'}; $null=Cmd 'insert.closeHeader' }
foreach($b in 'Indent Left','Indent Right','Spacing Before','Spacing After'){ T para Layout $b }
T para References 'Footnote and Endnote Dialog...'; T para References 'Style' 0 'MLA'
foreach($b in 'Show Markup','Filter All Markup','Change Tracking Options...','Tracking','Protect','Display for Review'){ T para Review $b }
foreach($b in 'New Window','Arrange All','Switch Windows','Properties'){ T para View $b }
foreach($b in 'Insert Row Above','Insert Row Below','Insert Column Left','Insert Column Right','Table Row Height','Table Column Width'){ T table 'Table Layout' $b }
T table 'Table Design' 'Border Styles' 0 'Double'; T table 'Table Design' 'Pen Style' 0 'Dashed'; T table 'Table Design' 'Pen Weight' 0 '3 pt'; T table 'Table Design' 'Pen Color' 0 'Red'
foreach($b in 'Remove Background','Artistic Effects','Compress Pictures...','Change Picture','Reset Picture','PictureStylesGallery','Picture Border','Picture...','Shape Height','Shape Width','Selection Pane...'){ if($b -ne 'Change Picture'){ T pic 'Picture Format' $b } }
T shape 'Shape Format' 'Quick Styles'; T shape 'Shape Format' 'Format Object...'; T shape 'Shape Format' 'ShapesInsertGallery' 0 'Oval'; T shape 'Shape Format' 'Draw Text Box'
T chart 'Chart Design' 'Add Chart Element' 0 'Legend'; T chart 'Chart Design' 'Select Data...'
foreach($b in 'Shape Fill','Shape Outline','Shape Effects','Text Fill','Text Outline','Position','Wrap Text','Bring Forward','Send Backward','Align','Group','Rotate','Alt Text'){ T chart 'Format' $b }
foreach($b in 'Header','Footer','Page Number','Date & Time...','Document Info','Quick Parts','Online Pictures...','Go to Header','Go to Footer','Previous','Next','Link to Previous','Different First Page','Different Odd & Even Pages','Header Position from Top','Footer Position from Bottom','Close Header and Footer'){ T hf 'Header & Footer' $b }
foreach($b in 'Ink Equation','Text','Fraction','Radical','Matrix','Operator'){ T eq 'Equation' $b }
T shape "Shape Format" "Edit Shape" 0 "Edit Points"; T pic "Picture Format" "Picture Effects" 0 "Shadow"; T pic "Picture Format" "Picture Layout" 0 "Process"; T chart "Chart Design" "Change Colors" 0 "Monochrome"; T chart "Chart Design" "Switch Row/Column"; T chart "Format" "Quick Styles" 0 "Intense"; T table "Table Layout" "Insert Cells..." 0 "Shift Cells Right"; T para Insert "Online Videos..."; T para Help "Show Training"; T para Mailings "Update Labels"; T para Home "Dictate"
"exited $($proc.HasExited)"
} finally { if($proc -and -not $proc.HasExited){ $proc.Kill() } }



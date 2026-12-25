param($exe,$name,$port=8192)
$E=$exe;$NM=$name;$PT=$port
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
try { Start-App $NM $E $PT @('--sample'); Top
foreach($b in 'Add-ins','Design Suggestions','Dictate','Find and Replace','Format Object…','Office Clipboard…'){ T text Home $b }
foreach($b in '3D Models','Cameo','Object…','Screen Recording…','Screenshot'){ T text Insert $b }
foreach($b in 'Undo Last',"Can't Repeat",'Lasso Select','Ink Help','Ink Replay','Ink to Text','Ink to Math'){ T text Draw $b }
T text Design SlideThemesGallery; T text Design 'Design Suggestions'; T text Transitions AnimationTransitionGallery 'Fade'
foreach($b in 'Always Use Subtitles','Subtitle Settings','Keep Slides Updated','Rehearse with Coach','Monitor','Record'){ T text 'Slide Show' $b }
foreach($b in 'Cameo','Screen Recording','Clear Recording','Preview','Reset to Cameo','Save as Show','Export to Video'){ T text Record $b }
foreach($b in 'Hide Ink','Mark All as Read','Show Changes'){ T text Review $b }
foreach($b in 'Arrange All','Cascade','Switch Windows','Move Split','Black and White','Color','Grid Settings…','Macros'){ T text View $b }
foreach($b in 'Help','Contact Support','Feedback','Show Training',"What's New",'Get PowerPoint Mobile App'){ T text Help $b }
T table 'Table Design' 'Pen Color' 'Red'; T table 'Table Design' 'Pen Style' 'Dash'; T table 'Table Design' 'Pen Weight' '3 pt'; T table 'Table Design' 'Text Fill' 'Accent'; T table 'Table Design' 'Text Effects' 'Bold'; T table 'Table Design' 'Format Text Effects…'
T table Layout 'Lock Aspect Ratio'; T table Layout 'View Gridlines'
T pic 'Picture Format' 'Edit Picture'; T pic 'Picture Format' 'Picture Quality' 'Web (150 ppi)'; T pic 'Picture Format' 'Picture Layout' 'Picture Caption'; T pic 'Picture Format' 'Selection Pane…'
T text 'Shape Format' 'Format Object…'; T text 'Shape Format' TextStylesGallery
T chart 'Chart Design' 'Quick Layout' 'Clean'; T chart 'Chart Design' ChartStylesGallery 'Monochrome'; T chart 'Chart Design' 'Change Colors' 'Monochrome'
foreach($b in 'Switch Row/Column','Select Data…','Refresh Data'){ T chart 'Chart Design' $b }
foreach($b in 'Format Object…','Format Selection','Reset to Match Style','Selection Pane…','Text Fill','Text Effects','Format Text Effects…','TextStylesGallery','ShapesInsertGallery','Shape Fill','Shape Outline'){ T chart Format $b }
foreach($b in 'Add Bullet','Move Before','Move After','Reset Graphic'){ T art 'SmartArt Design' $b }
T mas 'Slide Master' 'Insert Slide Master'; T mas 'Slide Master' Colors
$null=Send 'ui.set' @{view='normal'}; T han 'Handout Master' 'Handout Orientation' Landscape; T han 'Handout Master' Colors; T not 'Notes Master' 'Notes Page Orientation' Landscape; T not 'Notes Master' Colors
"exited $($proc.HasExited)"
} finally { if($proc -and -not $proc.HasExited){ $proc.Kill() } }

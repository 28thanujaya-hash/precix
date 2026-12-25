# One tool for all three programs. It does a whole action step by step and tells you exactly what changed.
# Usage: pwsh -NoProfile -File tools/steps.ps1 <presew|prezop|precix> <list file .ps1> <run name>
# List file: one Case for each button, for example
#   Case 'Shape Fill' shape 'Shape Format' { Click 'Shape Fill'; PickNew 3 }
#   Case 'Page Borders' para 'Design' { Click 'Page Borders'; Names; Click 'Box'; Click 'OK' }
# Steps you can use inside { }:
#   Click 'name' [number]   clicks a button, menu item, tab, colour square or list box (number 0 is the first with that name)
#   PickNew 3               clicks the 4th thing that the last click opened (use it for colours and pictures without names)
#   Names                   lists everything the last click opened, with its number
#   SetBox 'name' '12'      types a new value in a box and presses Enter
#   Key 'Enter'  TypeText 'words'  Drag x1 y1 x2 y2   (points in the window)
#   Run 'command' @{...}     runs a setup command. It says so if the command fails
#   DragFrom 'name' 40 20   drags the middle of a named thing by 40 right and 20 down
#   Mark                    start comparing from here (use it after extra setup)
param([string]$App,[string]$ListFile,[string]$RunName='steps-run',[int]$Port=8205,[string]$Exe)
$listPath=(Resolve-Path $ListFile).Path; $runName=$RunName; $appName=$App; $thePort=$Port; $theExe=$Exe
. "$PSScriptRoot\lib.ps1"
Add-Type -AssemblyName System.Drawing
if(-not ('W.Q' -as [type])){ Add-Type -Namespace W -Name Q -MemberDefinition '[StructLayout(LayoutKind.Sequential)] public struct R4{public int L,T,R,B;} [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out R4 r); [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h,IntPtr dc,uint f);' }
if(-not ('W.P' -as [type])){ Add-Type -Namespace W -Name P -MemberDefinition '[StructLayout(LayoutKind.Sequential)] public struct PT{public int X,Y;} [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h,ref PT p); [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);' }
Add-Type -TypeDefinition @'
using System; using System.Collections.Generic; using System.Linq; using System.Text.Json;
public static class Doc { 
 static void Walk(JsonElement e,string p,Dictionary<string,string> d){ switch(e.ValueKind){ case JsonValueKind.Object: foreach(var x in e.EnumerateObject()) Walk(x.Value,p+"."+x.Name,d); break; case JsonValueKind.Array: int i=0; foreach(var x in e.EnumerateArray()) Walk(x,p+"["+(i++)+"]",d); break; default: var s=e.ToString(); d[p]=s.Length>80?s.Substring(0,60)+"#"+s.GetHashCode():s; break; } }
 static Dictionary<string,string> Flat(string j){ var d=new Dictionary<string,string>(); using(var t=JsonDocument.Parse(j,new JsonDocumentOptions{MaxDepth=512})) Walk(t.RootElement,"",d); return d; }
 public static string[] Diff(string a,string b,int max){ var x=Flat(a); var y=Flat(b); var r=new List<string>(); foreach(var k in y.Keys) if(!x.ContainsKey(k)) r.Add("new "+k+" = "+y[k]); else if(x[k]!=y[k]) r.Add(k+": "+x[k]+" => "+y[k]); foreach(var k in x.Keys) if(!y.ContainsKey(k)) r.Add("gone "+k+" = "+x[k]); int n=r.Count; return r.Take(max).Concat(n>max?new[]{"... and "+(n-max)+" more"}:new string[0]).ToArray(); } }
'@
function Raw($m,$p=@{}){ $script:n++; $wr.WriteLine((@{id=$n;method=$m;params=$p}|ConvertTo-Json -Compress -Depth 12)); while($true){$l=$rd.ReadLine(); if($null -eq $l){throw 'the program closed the connection'}; if($l -match ('"id":\s*'+$n+'\b')){return $l}} }
function Seen { $o=@(); foreach($e in Els){ try{ $c=$e.Current; $r=$c.BoundingRectangle; if($r.Width -gt 0 -and -not $c.IsOffscreen){ $o+=[pscustomobject]@{name=$c.Name;type=($c.ControlType.ProgrammaticName -replace 'ControlType.');on=$c.IsEnabled;x=$r.X;y=$r.Y;w=$r.Width;h=$r.Height;e=$e;key="$($c.Name)|$($c.ControlType.ProgrammaticName)|$([int]$r.X),$([int]$r.Y)"} } }catch{} }; $o }
function State { [pscustomobject]@{doc=(DocJson);ui=(Raw 'ui.inspect');seen=@(Seen)} }
# Pictures come from the program itself, never from the screen, so other windows are never in them.
function Photo($f){ if($appName -ne 'presew'){ $m=Shot $f; if($m){ "   no window picture: $m" } } else {
  try{ $h=Big; $r=[W.Q+R4]::new(); [void][W.Q]::GetWindowRect($h,[ref]$r); $b=[Drawing.Bitmap]::new($r.R-$r.L,$r.B-$r.T); $g=[Drawing.Graphics]::FromImage($b); $dc=$g.GetHdc(); $ok=[W.Q]::PrintWindow($h,$dc,2); $g.ReleaseHdc($dc); if($ok){ $b.Save("$S\roots\$runName\shots\$f.png") }; $g.Dispose(); $b.Dispose() }catch{}
  $null=Send 'ui.render' @{path="$S\roots\$runName\shots\$f-page.png";page=1;scale=1.2} } }
function Hit($o){ $w=[IntPtr]0; foreach($q in Root){ $z=$q.Current.BoundingRectangle; if($o.x -ge $z.X-1 -and $o.y -ge $z.Y-1 -and $o.x -le $z.Right -and $o.y -le $z.Bottom){ $w=[IntPtr]$q.Current.NativeWindowHandle; if($z.Width -lt 900){break} } }
 if($w -eq [IntPtr]::Zero){ $p=$null; if($o.e.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern,[ref]$p)){ $p.Invoke() } elseif($o.e.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern,[ref]$p)){ $p.Toggle() } elseif($o.e.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern,[ref]$p)){ $p.Expand() } else { "   cannot reach it: it is past the edge of the window"; $script:fail=1 }; Start-Sleep -Milliseconds 350; return }
 $pt=New-Object W.P+PT; [void][W.P]::ClientToScreen($w,[ref]$pt); $k=[W.P]::GetDpiForWindow($w)/96.0
 $r=Send 'ui.click' @{x=[math]::Round(($o.x+$o.w/2-$pt.X)/$k,1);y=[math]::Round(($o.y+$o.h/2-$pt.Y)/$k,1)}; if(-not $r.ok){ "   click failed: $($r.error)" }; Start-Sleep -Milliseconds 350 }
function Opened { $k=@{}; foreach($o in $script:prev){$k[$o.key]=1}; @($script:now|?{-not $k.ContainsKey($_.key) -and $_.type -notin 'Group','Pane','Window','Text','Menu','List','Custom'}) }
function Look { $script:prev=$script:now; $script:now=@(Seen) }
# Wait until the screen stops changing, so a box that opens slowly is seen.
function Settle { $script:prev=$script:now; $was=''; foreach($z in 1..8){ $script:now=@(Seen); $is=($script:now|%{$_.key}) -join ';'; if($is -eq $was){break}; $was=$is; Start-Sleep -Milliseconds 120 } }
function Click($name,$nr=0){ $script:now=@(Seen); $m=@($script:now|?{$_.name -eq $name -and $_.type -notin 'Text','Group','Menu','Pane','Window'}); if(-not $m){ $m=@($script:now|?{$_.name -like "$name*" -and $_.type -notin 'Text','Group','Menu','Pane','Window','TitleBar'}) }
 $fresh=@(); if($m.Count -gt 1 -and $script:prev){ $keys=@{}; Opened|%{$keys[$_.key]=1}; $fresh=@($m|?{$keys.ContainsKey($_.key)}) }; if($fresh){$m=$fresh}
 if($m.Count -le $nr){ "   NOT FOUND: $name. Use Names to see the real names"; $script:fail=1; return }; $o=$m[$nr]; if(-not $o.on){ "   GREY: $name"; $script:fail=1; return }
 $o=Reach $o
 "   click $($o.name) [$($o.type)]$(if($m.Count -gt 1){" ($($m.Count) with this name)"})"; Hit $o; Settle }
# A button past the right edge of the ribbon is scrolled into view first, as a person would do (added 25 Dec 2026).
function Reach($o){ $big=@(Root) | sort { $_.Current.BoundingRectangle.Width } -Desc | select -First 1; if(-not $big){return $o}; $edge=$big.Current.BoundingRectangle.Right
 for($s=0;$s -lt 10 -and ($o.x+$o.w) -gt ($edge-30);$s++){ $sr=@(Seen | ? { $_.name -like 'Scroll ribbon right*' -and $_.on }); if(-not $sr){break}; "   scroll the ribbon right to reach it"; Hit $sr[0]; Start-Sleep -Milliseconds 300
  $n=@(Seen | ? { $_.name -eq $o.name -and $_.type -eq $o.type } | sort { [math]::Abs($_.y-$o.y) }); if($n){$o=$n[0]} }
 $o }
function Names { $i=0; foreach($o in Opened){ "   #$i $($o.name) [$($o.type)$(if(-not $o.on){',grey'})]"; $i++; if($i -gt 80){break} }; if($i -eq 0){'   nothing new opened'} }
function PickNew($nr){ $l=@(Opened); if($l.Count -le $nr){ "   only $($l.Count) new things"; $script:fail=1; return }; "   pick #$nr $($l[$nr].name) [$($l[$nr].type)]"; Hit $l[$nr]; Settle }
function Key($k,$mods=@()){ $p=@{key=$k}; foreach($m in $mods){$p[$m]=$true}; $r=Send 'ui.key' $p; if(-not $r.ok){"   key failed: $($r.error)"}; Start-Sleep -Milliseconds 200 }
function TypeText($t){ $r=Send 'ui.type' @{text="$t"}; if(-not $r.ok){"   type failed: $($r.error)"}; Start-Sleep -Milliseconds 200 }
function SetBox($name,$v){ $script:now=@(Seen); $o=@($script:now|?{$_.name -like "$name*" -and $_.type -in 'Edit','Spinner','ComboBox'})[0]; if(-not $o){ $b=@($script:now|?{$_.name -eq $name})[0]; if($b){ $o=@($script:now|?{$_.type -in 'Edit','Spinner','ComboBox' -and [math]::Abs($_.y-$b.y) -lt 12 -and $_.x -ge $b.x-4}|sort x)[0] } }
 if(-not $o){ "   NOT FOUND: no box called $name"; $script:fail=1; return }; if(-not $o.on){ "   GREY: $name"; $script:fail=1; return }
 Hit $o; Key 'a' @('ctrl'); TypeText $v; Key 'Enter'; Settle; "   typed $v in $($o.name) [$($o.type)]" }
function Drag($x1,$y1,$x2,$y2){ $r=Send 'ui.drag' @{from=@{x=$x1;y=$y1};to=@{x=$x2;y=$y2}}; if(-not $r.ok){"   drag failed: $($r.error)"}; Start-Sleep -Milliseconds 300 }
function DragFrom($name,$dx,$dy){ $script:now=@(Seen); $o=@($script:now|?{$_.name -eq $name})[0]; if(-not $o){ "   NOT FOUND: $name"; $script:fail=1; return }; $w=[IntPtr](Big); $pt=New-Object W.P+PT; [void][W.P]::ClientToScreen($w,[ref]$pt); $k=[W.P]::GetDpiForWindow($w)/96.0; $x=($o.x+$o.w/2-$pt.X)/$k; $y=($o.y+$o.h/2-$pt.Y)/$k; Drag $x $y ($x+$dx) ($y+$dy); Settle; "   dragged $name from $([int]$x),$([int]$y)" }
function Run($c,$p=@{}){ $r=Cmd $c $p; if(-not $r.ok){ "   SETUP FAILED $c : $($r.error)"; $script:fail=1 }; $script:last=$r.result }
function Mark { $script:base=State; $script:now=$script:base.seen; $script:prev=$script:now }
function Case($title,$setup,$tab,[scriptblock]$steps){ $script:k++; $script:fail=0; $f='{0:d2}-{1}' -f $script:k,($title -replace '[^A-Za-z0-9]',''); "== $f | $setup / $tab / $title"; Setup $setup
 if($tab){ ShowTab $tab }; Start-Sleep -Milliseconds 250; Mark; Photo "$f-a"; . $steps; Start-Sleep -Milliseconds 300
 if($proc.HasExited){ '   CRASH: the program closed'; return }; $y=State; Photo "$f-b"
 $d=[Doc]::Diff($base.doc,$y.doc,400)|?{$_ -notmatch '^(new |gone )?(\[\d+\])?\.id\b|\.undo|revision|languageRuns'}; if($d){ "   FILE CHANGED ($(@($d).Count) places):"; $d|select -First 14|%{"     $_"} }else{ '   the file did not change'; $pa="$S\roots\$runName\shots\$f-a-page.png"; $pb="$S\roots\$runName\shots\$f-b-page.png"; if((Test-Path $pa) -and (Test-Path $pb) -and (Get-FileHash $pa).Hash -ne (Get-FileHash $pb).Hash){ "   THE PAGE PICTURE CHANGED: look at $f-a-page.png and $f-b-page.png and say what is different" } }
 $u=[Doc]::Diff($base.ui,$y.ui,300)|?{$_ -notmatch '^(new |gone )?\.id\b|frame|time|perf|fps|caret\.|dialogs\[\d+\]\.id'}; if($u){ '   SCREEN STATE:'; $u|select -First 10|%{"     $_"} }
 $a=@{}; $base.seen|%{$a["$($_.name)|$($_.type)"]=1}; $nw=@($y.seen|?{$_.name -and -not $a.ContainsKey("$($_.name)|$($_.type)")}|%{"$($_.name) [$($_.type)]"}|select -Unique -First 40); if($nw){ '   NOW ON SCREEN: '+($nw -join '; ') }
 $left=@($nw|?{$_ -match '\[(MenuItem|ListItem|RadioButton|ComboBox)\]$|^(OK|Insert|Apply) \[Button\]'}); if(-not $d -and $left -and -not $script:fail){ "   NOT FINISHED: a menu or box is open and nothing was chosen. Do not write a result yet. Run this Case again and add a step, for example: Click '$(($left[0] -replace ' \[\w+\]$'))' or PickNew 0, then Click 'OK' if there is one" }
 if($script:fail){ '   A STEP FAILED, so do not judge the button yet' }
 foreach($z in 1..3){ $null=Send 'ui.dialog.cancel' @{dialog='top'}; $null=Send 'ui.key' @{key='Escape'} }
 foreach($z in 1..40){ if(-not (Cmd 'edit.undo').ok){break} } }
$script:long='The studio opened in spring and it has grown every month since then. Many visitors come to see the potters at work, and they often stay for a class in the afternoon. The team plans a second room next year so that more people can take part in the weekend classes.'
. "$PSScriptRoot\setups-$appName.ps1"
$exePath=if($theExe){$theExe}else{"$S\apps\$appName\$appName.exe"}
try { Start-App $runName $exePath $thePort $script:startArgs; $null=Send 'ui.resize' @{width=1500;height=800}; Start-Sleep -Milliseconds 500
 . $listPath
 'finished' } finally { if($proc){ "program closed by itself: $($proc.HasExited) $(if($proc.HasExited){$proc.ExitCode})" }; if($proc -and -not $proc.HasExited){ $proc.Kill() } }

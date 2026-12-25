param()
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$script:S='D:\Claude\Pre3\codex-check'
$A=[System.Windows.Automation.AutomationElement]; $TS=[System.Windows.Automation.TreeScope]
function Start-App($name,$exe,$port,$more){
  $b=New-Object byte[] 32; [Security.Cryptography.RandomNumberGenerator]::Fill($b); $script:tok=[Convert]::ToHexString($b).ToLower()
  $psi=[Diagnostics.ProcessStartInfo]::new($exe); $psi.UseShellExecute=$false
  $psi.Environment['APPDATA']="$S\roots\$name\roaming"; $psi.Environment['LOCALAPPDATA']="$S\roots\$name\local"
  New-Item -ItemType Directory -Force "$S\roots\$name\roaming","$S\roots\$name\local","$S\roots\$name\shots" | Out-Null
  foreach($x in @('--control',"$port",'--control-token',$tok,'--automation-read-root',"$S\roots\$name",'--automation-write-root',"$S\roots\$name")+$more | ? { $name -like "precix*" -or ($_ -notlike "*roots*" -and $_ -notlike "--automation*") }){$psi.ArgumentList.Add($x)}
  $script:proc=[Diagnostics.Process]::Start($psi); $script:port=$port; $script:name=$name
  $end=(Get-Date).AddSeconds(60)
  while((Get-Date) -lt $end){ if($proc.HasExited){throw "app exited $($proc.ExitCode)"}; try{Connect-App;return}catch{Start-Sleep -Milliseconds 300} }
  throw 'no control port'
}
function Connect-App { $script:tcp=[Net.Sockets.TcpClient]::new('127.0.0.1',$port); $st=$tcp.GetStream(); $st.ReadTimeout=15000; $script:rd=[IO.StreamReader]::new($st); $script:wr=[IO.StreamWriter]::new($st); $wr.AutoFlush=$true; $script:n=0; $r=Send 'auth' @{token=$tok}; if(-not $r.ok){throw 'auth'} }
function Send($m,$p=@{}){ $script:n++; $wr.WriteLine((@{id=$n;method=$m;params=$p}|ConvertTo-Json -Compress -Depth 12)); while($true){$l=$rd.ReadLine(); if($null -eq $l){throw 'connection closed'}; $o=$l|ConvertFrom-Json -Depth 40; if($o.id -eq $n){return $o}} }
function Cmd($c,$p=@{}){ Send 'engine.execute' @{command=$c;params=$p} }
function Shot($f){ for($q=0;$q -lt 4;$q++){ $r=Send "ui.screenshot" @{path="$S\roots\$name\shots\$f.png"}; if($r.ok){return}; if($r.error -notmatch "changed while"){break} }; "shot failed: $($r.error)" }
function Root { $c=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::ProcessIdProperty,$proc.Id); @([System.Windows.Automation.AutomationElement]::RootElement.FindAll($TS::Children,$c)) | ? { $_.Current.ClassName -notmatch 'ConsoleWindow|CASCADIA|PseudoConsole' } }
function Els { foreach($w in Root){ $w.FindAll($TS::Descendants,[System.Windows.Automation.Condition]::TrueCondition) } }
Add-Type -Namespace W -Name U -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int cx, int cy, uint f); [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h,int c);'
function Top { $proc.Refresh(); [void][W.U]::SetWindowPos($proc.MainWindowHandle,[IntPtr](-1),0,0,0,0,0x13) }
function J($o,$m=700){ $t=$o|ConvertTo-Json -Depth 14 -Compress; if($t -and $t.Length -gt $m){$t.Substring(0,$m)}else{$t} }
function Btn($nm,$idx=0,$maxY=420){ $c=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty,$nm); $m=@(foreach($w in Root){$w.FindAll($TS::Descendants,$c)}) | ? { $_.Current.BoundingRectangle.Y -lt $maxY -and $_.Current.ControlType.ProgrammaticName -match 'Button|MenuItem|CheckBox|ListItem|RadioButton' }; @($m)[$idx] }
function Press($nm,$idx=0){ $e=Btn $nm $idx; if(-not $e){return 'NOT FOUND'}; if(-not $e.Current.IsEnabled){return 'GREY'}; $p=$null
 if($e.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern,[ref]$p)){$p.Invoke();return 'ok'}
 if($e.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern,[ref]$p)){$p.Toggle();return 'ok-toggle'}
 if($e.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern,[ref]$p)){try{$p.Expand();return 'ok-expand'}catch{}}; $q=Send "ui.click" @{label=$nm}; if($q.ok){return "ok-click"}else{return "click: $($q.error)"}; 'NO PATTERN' }





Add-Type -Namespace W -Name R -MemberDefinition '[StructLayout(LayoutKind.Sequential)] public struct RECT{public int L,T,R,B;} [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out RECT r);'


function Big { $w=@(Root) | sort { $_.Current.BoundingRectangle.Width } -Desc | select -First 1; [IntPtr]$w.Current.NativeWindowHandle }
function Top { [void][W.U]::SetWindowPos((Big),[IntPtr](-1),0,0,0,0,0x13) }


param($dir,$out,[string[]]$names,$h=700)
Add-Type -AssemblyName System.Drawing
$cols=2; $w=683; $hh=350; $rows=[math]::Ceiling($names.Count/$cols); $b=[Drawing.Bitmap]::new($w*$cols,($hh+18)*$rows); $g=[Drawing.Graphics]::FromImage($b); $g.Clear('White'); $g.InterpolationMode='HighQualityBicubic'; $f=[Drawing.Font]::new('Arial',11)
for($i=0;$i -lt $names.Count;$i++){ $p="$dir\$($names[$i]).png"; if(Test-Path $p){ $m=[Drawing.Image]::FromFile($p); $x=($i%$cols)*$w; $y=[math]::Floor($i/$cols)*($hh+18); $g.DrawString($names[$i],$f,[Drawing.Brushes]::Red,$x,$y); $g.DrawImage($m,$x,$y+18,$w,$hh); $m.Dispose() } }
$b.Save($out)

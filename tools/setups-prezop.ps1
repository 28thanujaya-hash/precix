# Real content for PrezoP. Each Case starts with a new file made by one of these.
$script:startArgs=@()
$script:b64=[Convert]::ToBase64String([IO.File]::ReadAllBytes("$S\tools\sample.png"))
function DocJson { $a=@((Raw 'document.inspect'),(Raw 'engine.execute' @{command='slide.inspect'}),(Raw 'engine.execute' @{command='comment.list'})); foreach($s in @(($a[1]|ConvertFrom-Json -Depth 60).result.shapes)){ if($s.id){ $a+=Raw 'engine.execute' @{command='shape.inspect';params=@{id=$s.id}} } }; '['+($a -join ',')+']' }
function ShowTab($t){ $null=Send 'ui.set' @{tab=$t} }
function Setup($c){
 Run 'file.new' @{blank=$true}; $null=Send 'ui.set' @{view='normal';pane=$null}; Run 'slide.new' @{layout='blank'}
 switch($c){
 'empty' { }
 'text'  { Run 'insert.textBox' @{text=$script:long}; $id=$last.id; Run 'text.edit' @{id=$id;at=@(0,0)}; Run 'text.select' @{anchor=@(0,0);caret=@(0,10)} }
 'textbox'{ Run 'insert.textBox' @{text=$script:long} }
 'shape' { Run 'shape.insert' @{preset='rect';rect=@(200,150,200,120);text='Open every weekend'} }
 'shapes'{ Run 'shape.insert' @{preset='rect';rect=@(200,150,200,120);text='A'}; $a=$last.id; Run 'shape.insert' @{preset='ellipse';rect=@(330,220,180,140);text='B'}; Run 'selection.select' @{ids=@($a,$last.id)} }
 'back'  { Run 'shape.insert' @{preset='rect';rect=@(200,150,200,120);text='A'}; $a=$last.id; Run 'shape.insert' @{preset='ellipse';rect=@(330,220,180,140);text='B'}; Run 'selection.select' @{id=$a} }
 'cells' { Run 'insert.table' @{rows=3;cols=3}; $t=$last.id; foreach($q in 0..2){foreach($w in 0..2){ Run 'text.set' @{id=$t;cell=@($q,$w);text="Word $($q*3+$w+1)"} }}; Run 'text.edit' @{id=$t;cell=@(1,1)}; Run 'table.selectCells' @{id=$t;from=@(1,1);to=@(1,2)} }
 'chart' { Run 'insert.chart' @{type='column';categories=@('Jan','Feb','Mar');series=@(@{name='Tea';values=@(3,5,2)},@{name='Coffee';values=@(4,1,6)})} }
 'pic'   { Run 'insert.picture' @{data=$script:b64;name='photo.png';rect=@(250,100,320,240)} }
 'smartart'{ Run 'insert.smartArt' @{kind='process';items=@('One','Two','Three')} }
 'anim'  { Run 'shape.insert' @{preset='rect';rect=@(100,150,200,120);text='A'}; $a=$last.id; Run 'animation.add' @{effect='fade'}; Run 'shape.insert' @{preset='ellipse';rect=@(430,220,180,140);text='B'}; Run 'animation.add' @{effect='fly'}; Run 'selection.select' @{id=$a} }
 'comments'{ Run 'comment.add' @{text='First note'}; Run 'comment.add' @{text='Second note'} }
 'slides'{ Run 'slide.new' @{layout='titleAndContent'}; Run 'slide.new' @{layout='titleOnly'}; Run 'slide.go' @{index=1} }
 default { "   no setup called $c"; $script:fail=1 } } }

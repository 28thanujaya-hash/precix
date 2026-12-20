# Real content for PreciX. Each Case starts with a new sales workbook.
$script:startArgs=@()
function DocJson { '['+((@((Raw 'document.inspect'),(Raw 'cell.get'),(Raw 'sheet.read' @{range='A1:P30';formatted=$true}),(Raw 'engine.execute' @{command='arrange.selectionPane'})) -join ','))+']' }
function ShowTab($t){ $null=Send 'ui.ribbon' @{tab=$t} }
function Obj($kind,$id){ if(-not $id){ $o=(Cmd 'arrange.selectionPane').result; $id=@(@($o.objects ?? $o)|?{$_.kind -eq $kind})[0].id }; $r=Send 'ui.object.select' @{id=$id;kind=$kind}; if(-not $r.ok){"   SETUP FAILED select $kind : $($r.error)"; $script:fail=1} }
function Setup($c){
 Run 'file.new' @{sample='sales'}
 foreach($w in @((Send 'window.list').result|?{-not $_.active})){ $null=Cmd 'window.close' @{window=$w.window;force=$true} }
 switch($c){
 'empty' { Run 'selection.set' @{range='M30'} }
 'cell'  { Run 'cell.set' @{cell='M4';input='Open every weekend'}; Run 'selection.set' @{range='M4'} }
 'numbers'{ Run 'range.setValues' @{range='M3';values=@(@('Name','Qty','Price'),@('Tea',3,1.5),@('Milk',5,2.25),@('Tea',3,1.5),@('Rice',8,4))}; Run 'selection.set' @{range='N4:O7'} }
 'list'  { Run 'range.setValues' @{range='M3';values=@(@('Name','Qty','Price'),@('Tea',3,1.5),@('Milk',5,2.25),@('Tea',3,1.5),@('Rice',8,4))}; Run 'selection.set' @{range='M3:O7'} }
 'names' { Run 'range.setValues' @{range='M3';values=@(,@('Ann Lee'),,@('Bob Ray'),,@('Cy Day'))}; Run 'selection.set' @{range='M3:M5'} }
 'sum'   { Run 'range.setValues' @{range='M3';values=@(@(1,2),@(3,4),@(5,6))}; Run 'cell.set' @{cell='N6';input='=SUM(N3:N5)'}; Run 'selection.set' @{range='N6'} }
 'table' { Run 'selection.set' @{range='C6'} }
 'comments'{ Run 'review.newComment' @{cell='C6';text='First'}; Run 'review.newComment' @{cell='D8';text='Second'}; Run 'selection.set' @{range='C6'} }
 'chart' { Obj 'chart' 2 }
 'shape' { Run 'insert.shape' @{kind='rectangle';at='C14';text='Box'}; $q=$last.shape; Run 'insert.shape' @{kind='ellipse';at='D15'}; Obj 'shape' $q }
 'pic'   { Run 'insert.picture' @{path="$S\tools\sample.png";at='C14';width=200;height=150}; Obj 'image' $last.image }
 'slicer'{ Run 'table.insertSlicer' @{table='Sales';column='Region';at='C14'}; Obj 'slicer' }
 'pivot' { Run 'insert.pivotTable' @{source='Sales';rows=@('Region');values=@('Q1','Q2')}; Run 'selection.set' @{range='A5'} }
 default { "   no setup called $c"; $script:fail=1 } } }

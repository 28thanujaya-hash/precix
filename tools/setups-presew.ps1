# Real content for PreseW. Each Case starts with a new file made by one of these.
$script:startArgs=@('--sample'); 
function DocJson { Raw 'document.inspect' }
function ShowTab($t){ Run 'ui.tab' @{tab=$t} }
# file.new opens a second window, so the words in this one are replaced instead.
function Fresh { Run 'select.all' @{}; Run 'text.insert' @{text=$script:long} }
function Setup($c){ switch($c){
 'text' { Fresh; Run 'select.text' @{text='visitors'} }
 'para' { Fresh; Run 'select.text' @{text='visitors'}; Run 'select.collapse' @{end=$true} }
 'empty'{ Run 'select.all' @{}; Run 'edit.delete' @{} }
 'shape'{ Fresh; Run 'insert.shape' @{kind='rectangle'}; Run 'arrange.wrap' @{wrap='inFrontOfText'} }
 'pic'  { Fresh; Run 'insert.picture' @{data=[Convert]::ToBase64String([IO.File]::ReadAllBytes("$S\tools\sample.png"))} }
 'chart'{ Fresh; Run 'insert.chart' @{type='column'} }
 'shapes'{ Fresh; Run 'insert.shape' @{kind='rectangle'}; Run 'arrange.wrap' @{wrap='inFrontOfText'}; Run 'arrange.position' @{h='left';v='top'}; Run 'select.text' @{text='visitors'}; Run 'select.collapse' @{end=$true}; Run 'insert.shape' @{kind='ellipse'}; Run 'arrange.wrap' @{wrap='inFrontOfText'}; Run 'select.objects' @{index=0}; Run 'select.addObject' @{index=1} }
 'shapetext'{ Fresh; Run 'insert.textBox' @{text='Open every weekend';width=200;height=90} }
 'table'{ Run 'select.all' @{}; Run 'text.insert' @{text="Name`tRole`tDays`nAda`tPotter`t12`nSam`tPainter and glazer`t7`nMina`tTeacher`t21";paragraphs=$true}; Run 'select.all' @{}; Run 'table.fromText' @{separator='tab'}; Run 'select.text' @{text='Potter'} }
 'cells'{ Setup 'table'; Run 'table.selectRow' @{} }
 'list' { Run 'select.all' @{}; Run 'text.insert' @{text="Pears`nApples`nOranges`nBananas`nGrapes";paragraphs=$true}; Run 'select.all' @{} }
 'eq'   { Fresh; Run 'insert.equation' @{linear='a+b';edit=$true} }
 'header'{ Fresh; Run 'insert.editHeader' @{} }
 default { "   no setup called $c"; $script:fail=1 } } }

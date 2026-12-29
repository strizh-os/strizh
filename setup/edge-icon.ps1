# Edge stays Edge, only the picture of its shortcuts is ours. Changes nothing when it is already so.
$i="$env:ProgramFiles\Strizh\icons\internet.ico"; if(!(Test-Path $i)){ exit }
$s=New-Object -ComObject WScript.Shell
foreach($f in "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\Microsoft Edge.lnk","$env:PUBLIC\Desktop\Microsoft Edge.lnk"){
  if(Test-Path $f){ $l=$s.CreateShortcut($f); if($l.IconLocation -ne "$i,0"){ $l.IconLocation="$i,0"; $l.Save() } } }

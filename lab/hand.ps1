# Clicks and typing in a VM through its virtual mouse and keyboard. X and Y are of a 1024x768 picture, see shot.ps1.
# -Key 40-9-13: codes one after another.
param([string]$Name='wl-offline',[int]$X=-1,[int]$Y,[string]$Text,[string]$Key,[switch]$Password)
$vm=Get-WmiObject -Namespace root\virtualization\v2 Msvm_ComputerSystem -Filter "ElementName='$Name'"
$v=$vm.GetRelated('Msvm_VideoHead')|select -First 1; "screen $($v.CurrentHorizontalResolution)x$($v.CurrentVerticalResolution)"
if($X -ge 0){ $m=$vm.GetRelated('Msvm_SyntheticMouse')|select -First 1; [void]$m.SetAbsolutePosition([int]($X*$v.CurrentHorizontalResolution/1024),[int]($Y*$v.CurrentVerticalResolution/768)); Start-Sleep -Milliseconds 400; "click $($m.ClickButton(1).ReturnValue)" }
$k=$vm.GetRelated('Msvm_Keyboard')|select -First 1
if($Password){ $Text=(Get-Content "$PSScriptRoot\..\password.txt").Trim() }
if($Text){ Start-Sleep 1; [void]$k.TypeText($Text) }; foreach($c in $Key -split "-" -ne ""){ Start-Sleep -Milliseconds 400; [void]$k.TypeKey($c) }

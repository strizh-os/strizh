# For very weak computers: gives up comfort for memory, disk and processor. -Off brings everything back as it was.
# Protection, updates, printing and sound are not touched. -Machine needs an administrator, the rest is the person's own.
param([switch]$Off,[switch]$Machine)
# Modules only of Windows itself: this runs as administrator, and other places are open to whoever is not.
$env:PSModulePath="$PSHOME\Modules"
$ErrorActionPreference='Stop'; $lm='HKLM:\SOFTWARE\Strizh\Weak'; $cu='HKCU:\Software\Strizh\Weak'
function Keep($store,$name,$value){ if(!(Test-Path $store)){ New-Item $store -Force|Out-Null }; if($null -eq (Get-ItemProperty $store -EA 0).$name){ Set-ItemProperty $store $name "$value" } }
function Kept($store,$name){ (Get-ItemProperty $store -EA 0).$name }
# A value with its past: remembers it once, sets the new one, or puts the old one back.
function Value($store,$path,$name,$new){
  $id="$path|$name" -replace '\\','/'
  if($Off){ $old=Kept $store $id; if($null -eq $old){ return }; if($old -eq '-'){ Remove-ItemProperty $path $name -EA 0 }else{ Set-ItemProperty $path $name ([int]$old) -Type DWord } }
  else{ if(!(Test-Path $path)){ New-Item $path -Force|Out-Null }; $now=(Get-ItemProperty $path -EA 0).$name; Keep $store $id $(if($null -eq $now){'-'}else{$now}); Set-ItemProperty $path $name $new -Type DWord } }
if($Machine){
  # The index of files and the assistant for old programs. The first reads the disk for hours after a lot of files has come.
  foreach($n in 'WSearch','PcaSvc'){
    if($Off){ $m=Kept $lm $n; if($m){ sc.exe config $n start= $m|Out-Null; Start-Service $n -EA 0 } }
    else{ $s=Get-Service $n -EA 0; if($s){ $d=(Get-ItemProperty "HKLM:\SYSTEM\CurrentControlSet\Services\$n").DelayedAutostart
      Keep $lm $n $(if($s.StartType -eq 'Automatic'){ if($d){'delayed-auto'}else{'auto'} }elseif($s.StartType -eq 'Manual'){'demand'}else{'disabled'}); Stop-Service $n -Force -EA 0; Set-Service $n -StartupType Disabled } } }
  # Store apps do nothing while they are closed: their notifications do not come either.
  Value $lm 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy' LetAppsRunInBackground 2
  # The protection stays whole; only its planned scan takes less of the processor.
  if($Off){ $l=Kept $lm scan; if($l){ Set-MpPreference -ScanAvgCPULoadFactor ([int]$l) -EnableLowCpuPriority ((Kept $lm low) -eq 'True') -EA 0 } }else{ $m=Get-MpPreference; Keep $lm scan $m.ScanAvgCPULoadFactor; Keep $lm low $m.EnableLowCpuPriority; Set-MpPreference -ScanAvgCPULoadFactor 20 -EnableLowCpuPriority $true -EA 0 }
  if($Off){ Remove-Item $lm -Recurse -EA 0 }
}else{
  # Movement goes back only if it was there before.
  if($Off){ if((Kept $cu moves) -ne '0'){ & "$PSScriptRoot\animations.ps1" } }
  else{ $m=(Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced -EA 0).TaskbarAnimations; Keep $cu moves $(if($m -eq 0){0}else{1}); & "$PSScriptRoot\animations.ps1" -Off }
  Value $cu 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' EnableTransparency 0
  Value $cu 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' ListviewShadow 0
  Value $cu 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' ListviewAlphaSelect 0
  if($Off){ Remove-Item $cu -Recurse -EA 0 }else{ Keep $cu on 1 }
}

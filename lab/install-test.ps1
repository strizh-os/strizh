. K:\win-lab\lab\common.ps1
try{
$t=Get-Date; & K:\win-lab\media\new-iso.ps1 -Source K:\win-lab\iso\win11-ru.iso -Out K:\win-lab\iso\light.iso -LabPassword (Get-Content K:\win-lab\password.txt).Trim()
"iso in $([int]((Get-Date)-$t).TotalSeconds) s"
New-VHD K:\win-lab\wl-install.vhdx -SizeBytes 64GB -Dynamic|Out-Null
New-VM wl-install -Generation 2 -MemoryStartupBytes 4GB -VHDPath K:\win-lab\wl-install.vhdx -SwitchName 'Default Switch' -Path K:\win-lab|Out-Null
Set-VM wl-install -StaticMemory -ProcessorCount 2 -AutomaticCheckpointsEnabled $false -AutomaticStartAction Nothing
$d=Add-VMDvdDrive wl-install -Path K:\win-lab\iso\light.iso -Passthru; Set-VMFirmware wl-install -BootOrder $d,(Get-VMHardDiskDrive wl-install)
Start-VM wl-install; Start-Sleep 90; "state $((Get-VM wl-install).State) up $((Get-VM wl-install).Uptime)" }catch{ "ERR $_ $($_.ScriptStackTrace)" }

# A clean installation from a new image of what is in setup now, in a virtual machine of its own. The first start asks its questions as on a real computer.
param([string]$Name='wl-new',[string]$Memory='4GB')
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
if(Get-VM $Name -EA 0){ throw "$Name is already there" }
$t=Get-Date; & $Lab\media\new-iso.ps1 -Source $Lab\iso\win11-ru.iso -Out $Lab\iso\light-ask.iso -Setup $Lab\setup -LabPassword (Get-Content $Lab\password.txt).Trim() -AskUser|select -Last 3; "image in $([int]((Get-Date)-$t).TotalSeconds) s"
New-VHD "$Lab\$Name.vhdx" -SizeBytes 64GB -Dynamic|Out-Null
New-VM $Name -Generation 2 -MemoryStartupBytes ([long]($Memory/1)) -VHDPath "$Lab\$Name.vhdx" -SwitchName 'Default Switch' -Path $Lab|Out-Null
Set-VM $Name -StaticMemory -ProcessorCount 2 -AutomaticCheckpointsEnabled $false -AutomaticStartAction Nothing
$d=Add-VMDvdDrive $Name -Path "$Lab\iso\light-ask.iso" -Passthru; Set-VMFirmware $Name -BootOrder $d,(Get-VMHardDiskDrive $Name)
Start-VM $Name; Start-Sleep 60; Get-VM|%{ "$($_.Name) $($_.State) $($_.Uptime)" }

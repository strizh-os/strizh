# Clean install with no network card at all; the first start asks its questions as on a real computer.
# The installer comes from new-iso.ps1 -LabPassword ... -AskUser. wl-install is paused meanwhile: the disk is slow.
. "$PSScriptRoot\common.ps1"; $n='wl-offline'
if(Get-VM $n -EA 0){ throw "$n is already there" }
if((Get-VM wl-install).State -eq 'Running'){ Suspend-VM wl-install }
New-VHD "$Lab\$n.vhdx" -SizeBytes 64GB -Dynamic|Out-Null
New-VM $n -Generation 2 -MemoryStartupBytes 4GB -VHDPath "$Lab\$n.vhdx" -Path $Lab|Out-Null
Get-VMNetworkAdapter -VMName $n|Remove-VMNetworkAdapter
Set-VM $n -StaticMemory -ProcessorCount 2 -AutomaticCheckpointsEnabled $false -AutomaticStartAction Nothing
$d=Add-VMDvdDrive $n -Path "$Lab\iso\light-ask.iso" -Passthru; Set-VMFirmware $n -BootOrder $d,(Get-VMHardDiskDrive $n)
Start-VM $n; "network cards: $(@(Get-VMNetworkAdapter -VMName $n).Count)"; Get-VM|%{ "$($_.Name) $($_.State)" }

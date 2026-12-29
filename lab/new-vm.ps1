# A weak PC: 4 GB, 2 threads. Every VM is a difference disk over the same base.
param([Parameter(Mandatory)][string]$Name,[string]$Lab='K:\win-lab',[int]$Gb=4)
$ErrorActionPreference='Stop'
New-VHD -Path "$Lab\$Name.vhdx" -ParentPath "$Lab\base.vhdx" -Differencing|Out-Null
New-VM -Name $Name -Generation 2 -MemoryStartupBytes ($Gb*1GB) -VHDPath "$Lab\$Name.vhdx" -SwitchName 'Default Switch' -Path $Lab|Out-Null
Set-VM $Name -StaticMemory -ProcessorCount 2 -AutomaticCheckpointsEnabled $false -AutomaticStartAction Nothing
Start-VM $Name; "$Name started"

# Boots the VM from off, lets the desktop settle and appends one JSON line to results.jsonl.
param([Parameter(Mandatory)][string]$Name,[int]$Settle=300)
. "$PSScriptRoot\common.ps1"
Off $Name; Start-VM $Name; $up=Wait-Desktop $Name 20; Start-Sleep $Settle
$r=In-Vm $Name {
  $f=@();$c=@();$k=@();1..6|%{ $o=Get-CimInstance Win32_OperatingSystem; $f+=($o.TotalVisibleMemorySize-$o.FreePhysicalMemory)/1KB
    $c+=(Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory).CommittedBytes/1MB; $k+=(Get-CimInstance Win32_PerfFormattedData_PerfDisk_PhysicalDisk -Filter "Name='_Total'").DiskTransfersPersec; Start-Sleep 5 }
  $d=Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'"
  @{ usedMB=[int]($f|measure -Average).Average; committedMB=[int]($c|measure -Average).Average; diskOps=[int]($k|measure -Average).Average; processes=(Get-Process).Count
     services=@(Get-Service|? Status -eq Running).Count; appx=@(Get-AppxPackage).Count; diskGB=[math]::Round(($d.Size-$d.FreeSpace)/1GB,1)
     top=((Get-Process|group Name|%{[pscustomobject]@{n=$_.Name;m=[int](($_.Group|measure PrivateMemorySize64 -Sum).Sum/1MB)}}|sort m -Desc|select -First 12|%{"$($_.n)=$($_.m)"}) -join ' ') } } 180
Off $Name
[pscustomobject]@{vm=$Name;at=(Get-Date -f s);desktopSec=[math]::Round($up,1);usedMB=$r.usedMB;committedMB=$r.committedMB;diskOps=$r.diskOps;processes=$r.processes;services=$r.services;appx=$r.appx;diskGB=$r.diskGB;top=$r.top}|ConvertTo-Json -Compress|Tee-Object -Append "$Lab\results.jsonl"

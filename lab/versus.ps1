# Our build against clean Windows 11 on the same disk: one machine at a time, taking turns, without a network. The first round only warms Windows' own learning up.
param([string[]]$Names=('wl-stock','wl-offline'),[int]$Rounds=4,[int]$Rest=150)
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8; $Names=$Names -split ','
# A machine on another disk does not disturb, and somebody may be looking at it.
$drive=(Get-VMHardDiskDrive $Names[0]).Path[0]; $ran=@(Get-VM|? { $_.State -eq 'Running' -and (Get-VMHardDiskDrive $_).Path[0] -eq $drive }|%{ $_.Name }); $ran|%{ Stop-VM $_ -Force }; $nets=@{}
foreach($n in $Names){ $a=@(Get-VMNetworkAdapter -VMName $n|? SwitchName); $nets[$n]=@($a|%{ @{a=$_;s=$_.SwitchName} }); $a|Disconnect-VMNetworkAdapter; "$n $((Get-VM $n).ProcessorCount) cpu, $((Get-VMMemory $n).Startup/1GB) GB, dynamic $((Get-VMMemory $n).DynamicMemoryEnabled)" }
try{ foreach($r in 1..$Rounds){ foreach($n in $Names){ Start-VM $n; $t=Get-Date; $up=$false
  while(!$up -and ((Get-Date)-$t).TotalMinutes -lt 7){ Start-Sleep 3; try{ $up=Invoke-Command -VMName $n -Credential $cred -EA Stop { [bool](Get-Process explorer -EA 0) } }catch{} }
  Start-Sleep $Rest
  try{ Invoke-Command -VMName $n -Credential $cred -EA Stop -ArgumentList $n,$r { param($n,$r) $o=Get-CimInstance Win32_OperatingSystem; $b=$o.LastBootUpTime
    $at={ param($p) $x=Get-Process $p -EA 0|sort StartTime|select -First 1; if($x){ [int]($x.StartTime-$b).TotalSeconds }else{ '-' } }
    $m=@();$k=@(); 1..5|%{ $o=Get-CimInstance Win32_OperatingSystem; $m+=($o.TotalVisibleMemorySize-$o.FreePhysicalMemory)/1KB; $k+=(Get-CimInstance Win32_PerfFormattedData_PerfDisk_PhysicalDisk -Filter "Name='_Total'").DiskTransfersPersec; Start-Sleep 3 }
    # Time depends on where the files happen to lie on a hard disk, what was read does not.
    $q=Get-CimInstance Win32_PerfRawData_PerfDisk_PhysicalDisk -Filter "Name='_Total'"; $read="read $([int]($q.DiskReadBytesPersec/1MB)) MB in $($q.DiskReadsPersec), wrote $([int]($q.DiskWriteBytesPersec/1MB)) MB in $($q.DiskWritesPersec)"
    $who=(Get-CimInstance Win32_Process|sort ReadTransferCount -Desc|select -First 14|%{ "$($_.Name -replace '\.exe$') $([int]($_.ReadTransferCount/1MB))" }) -join ', '
    $e=Get-WinEvent -FilterHashtable @{LogName='Microsoft-Windows-Diagnostics-Performance/Operational';Id=100;StartTime=$b} -MaxEvents 1 -EA 0; $d=@{}; if($e){ ([xml]$e.ToXml()).Event.EventData.Data|%{ $d[$_.Name]=$_.'#text' } }
    "$r $n $read | readers, MB with the cache: $who"
    "$r $n explorer $(& $at explorer) s, search $(& $at SearchHost) s, bar $(& $at smooth) s | event: main $($d.MainPathBootTime) all $($d.BootTime) explorer $($d.BootExplorerInitTime) | used $([int]($m|measure -Average).Average) MB, disk $([int]($k|measure -Average).Average) ops, processes $((Get-Process).Count), services $(@(Get-Service|? Status -eq Running).Count), C: $([math]::Round((Get-Volume C).Size/1GB-(Get-Volume C).SizeRemaining/1GB,1)) GB" } }catch{ "$r $n FAILED $_" }
  Stop-VM $n -Force } } }
finally{ foreach($n in $Names){ $nets[$n]|%{ Connect-VMNetworkAdapter -VMNetworkAdapter $_.a -SwitchName $_.s } }; $ran|? { $Names -notcontains $_ }|%{ Start-VM $_ } }

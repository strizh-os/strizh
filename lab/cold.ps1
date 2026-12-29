# Opens programs right after a proper restart, each after a restart of its own: cold.ps1 -Exe a.exe,b.exe [-Rounds 2]. Prints ms from the start to every mark.
# Not Restart-VM -Force: it loses files that were copied a moment ago.
param([string[]]$Exe,[int]$Rounds=2,[string]$Name='wl-offline',[string]$User='five')
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
foreach($r in 1..$Rounds){ foreach($e in $Exe){
  Stop-VM $Name -Force; Start-VM $Name; $calm=0; $end=(Get-Date).AddMinutes(8); $seen=$false; $gone=0
  while((Get-Date) -lt $end){ Start-Sleep 5; try{ $x=Invoke-Command -VMName $Name -Credential $cred -EA Stop { [pscustomobject]@{ bar=[bool](Get-Process smooth -EA 0); guard=[bool](Get-Process tune -EA 0); disk=(Get-CimInstance Win32_PerfFormattedData_PerfDisk_LogicalDisk -Filter "Name='C:'").DiskBytesPersec } } }catch{ continue }
    if($x.guard){ $seen=$true }; if($x.bar -and !$x.guard -and $x.disk -lt 2MB){ $calm++ }else{ $calm=0 }; if($calm -ge 6){ break } }
  $o=Invoke-Command -VMName $Name -Credential $cred { $o=Get-CimInstance Win32_OperatingSystem; "up $([int]((Get-Date)-$o.LastBootUpTime).TotalSeconds) s, free $([int]($o.FreePhysicalMemory/1024)) MB" }
  "round $r $(Split-Path $e -Leaf): $o, guard seen $seen"
  & "$PSScriptRoot\open-time.ps1" -Exe $e -Times 2 } }

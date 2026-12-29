# What the mode for very weak computers gives: the same VM from a cold start before and after.
param([string]$Name='wl-offline',[string]$User='five',[int]$Settle=150)
. "$PSScriptRoot\common.ps1"
function Weak([string]$arg){ $s=New-PSSession -VMName $Name -Credential $cred; Copy-Item "$Lab\setup\weak.ps1","$Lab\setup\animations.ps1" 'C:\Program Files\Strizh\setup' -Force -ToSession $s; Remove-PSSession $s
 In-Vm $Name ([scriptblock]::Create("powershell -NoProfile -ExecutionPolicy Bypass -File `"C:\Program Files\Strizh\setup\weak.ps1`" -Machine $arg 2>&1; Register-ScheduledTask weak -Action (New-ScheduledTaskAction -Execute powershell.exe -Argument '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File `"C:\Program Files\Strizh\setup\weak.ps1`" $arg') -Principal (New-ScheduledTaskPrincipal -UserId $User -LogonType Interactive) -Force|Out-Null; Start-ScheduledTask weak; Start-Sleep 12; `"task `$((Get-ScheduledTaskInfo weak).LastTaskResult)`"; Get-Service WSearch,PcaSvc|%{ `"`$(`$_.Name) `$(`$_.Status) `$(`$_.StartType)`" }")) 60 }
'before'; & "$PSScriptRoot\measure.ps1" $Name -Settle $Settle
Start-VM $Name; [void](Wait-Desktop $Name 20); Start-Sleep 20; Weak ''
'after'; & "$PSScriptRoot\measure.ps1" $Name -Settle $Settle
Start-VM $Name

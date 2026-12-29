# Puts setup\programs.ps1 and setup\user.ps1 to work in the running VM.
param([string]$Name='wl-install')
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
$s=New-PSSession -VMName $Name -Credential $cred; Invoke-Command -Session $s { New-Item -ItemType Directory -Force 'C:\Program Files\Strizh\setup'|Out-Null }
Copy-Item "$Lab\setup\programs","$Lab\setup\look","$Lab\setup\programs.ps1","$Lab\setup\user.ps1","$Lab\setup\animations.ps1" 'C:\Program Files\Strizh\setup' -Recurse -Force -ToSession $s
Invoke-Command -Session $s { powershell -NoProfile -ExecutionPolicy Bypass -File "C:\Program Files\Strizh\setup\programs.ps1"
 $log='C:\Users\lab\AppData\Local\Strizh\user.log'; Remove-Item $log -EA 0
 Register-ScheduledTask user -Action (New-ScheduledTaskAction -Execute powershell.exe -Argument '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "C:\Program Files\Strizh\setup\user.ps1"') -Principal (New-ScheduledTaskPrincipal -UserId lab -LogonType Interactive) -Force|Out-Null; Start-ScheduledTask user
 foreach($i in 1..90){ Start-Sleep 2; if((Get-ScheduledTask user).State -eq 'Ready' -and (Test-Path $log)){ break } }; Unregister-ScheduledTask user -Confirm:$false
 Get-Content $log|? { $_ -match '^(ok|FAILED|pins)' }; Get-Process smooth,hypersnip,rustyfiles,ask -EA 0|%{ "$($_.Name) $([int]($_.PrivateMemorySize64/1MB)) MB" } }; Remove-PSSession $s

# Puts the present setup folder into an installed VM the way an update does, then the look for the person signed in there. Their other settings stay; the pins of the bar are ours again.
param([string]$Name='wl-install',[string]$User='lab')
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
$s=New-PSSession -VMName $Name -Credential $cred; $l='C:\Program Files\Strizh\setup'
Invoke-Command -Session $s { Stop-Process -Name ask,tune,music,viewrs,smooth -Force -EA 0; Remove-Item 'C:\Program Files\Strizh\coming' -Recurse -Force -EA 0; New-Item -ItemType Directory -Force 'C:\Program Files\Strizh\coming'|Out-Null }
Copy-Item "$Lab\setup\*" 'C:\Program Files\Strizh\coming' -Recurse -Force -ToSession $s
Invoke-Command -Session $s -ArgumentList $User { param($u) $l='C:\Program Files\Strizh\setup'
 if(Test-Path $l){ Remove-Item $l -Recurse -Force }; Rename-Item 'C:\Program Files\Strizh\coming' setup
 powershell -NoProfile -ExecutionPolicy Bypass -File "$l\machine.ps1" -Again; "machine exit $LASTEXITCODE"
 Get-Content "$l\machine.log"|? { $_ -match '^step' }|select -Last 5
 Copy-Item "$l\programs\smooth.exe" "C:\Users\$u\AppData\Local\Programs\Smooth\smooth.exe" -Force
 # Of the person's steps only these: the others would undo what was chosen.
 $t=(Get-Content "$l\user.ps1" -Raw -Encoding UTF8) -replace "Step '(?!look|files|bar')([^']+)' \{","if(`$false){"; [IO.File]::WriteAllText("$l\refresh.ps1",$t,[Text.UTF8Encoding]::new($true))
 Register-ScheduledTask refresh -Action (New-ScheduledTaskAction -Execute powershell.exe -Argument "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$l\refresh.ps1`"") -Principal (New-ScheduledTaskPrincipal -UserId $u -LogonType Interactive) -Settings (New-ScheduledTaskSettingsSet -ExecutionTimeLimit 0) -Force|Out-Null; Start-ScheduledTask refresh; Start-Sleep 20
 Unregister-ScheduledTask refresh -Confirm:$false; Remove-Item "$l\refresh.ps1" -EA 0
 Get-Content "C:\Users\$u\AppData\Local\Strizh\user.log" -EA 0|select -Last 4; "smooth: $(@(Get-Process smooth -EA 0).Count)" }
Remove-PSSession $s

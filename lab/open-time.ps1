# How long «Каталог» takes to open in wl-offline: ms from the start to the window, the engine and the ready page. Needs tune.exe with "--features lab". -Exe: another build, copied beside.
param([string]$Exe,[int]$Times=3,[string]$Arg='--catalog',[string]$Name='wl-offline',[string]$User='five',[switch]$Boot)
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
$s=New-PSSession -VMName $Name -Credential $cred; Invoke-Command -Session $s { New-Item -ItemType Directory -Force C:\strizh-lab\t|Out-Null; Get-Process tune -EA 0|? { $_.Path -like 'C:\strizh-lab*' }|Stop-Process -Force }
Copy-Item $Exe C:\strizh-lab\t\tune.exe -Force -ToSession $s; Copy-Item "$Lab\tune-app\*.ico" C:\strizh-lab\t -ToSession $s
Invoke-Command -Session $s -ArgumentList $Times,$Arg,$User { param($n,$a,$u) $l="C:\Users\$u\AppData\Local\Temp\strizh-time.log"
 Register-ScheduledTask ot -Action (New-ScheduledTaskAction -Execute C:\strizh-lab\t\tune.exe -Argument $a) -Principal (New-ScheduledTaskPrincipal -UserId $u -LogonType Interactive) -Force|Out-Null
 foreach($i in 1..$n){ Remove-Item $l -EA 0; Get-Process tune -EA 0|Stop-Process -Force; Start-Sleep 3; $t=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds(); Start-ScheduledTask ot
  foreach($w in 1..150){ Start-Sleep -Milliseconds 200; if((Get-Content $l -EA 0) -match ' page'){ break } }; (Get-Content $l -EA 0|%{ $x=$_ -split ' '; "$($x[1]) $([long]$x[0]-$t)" }) -join ', ' }
 Get-Process tune -EA 0|Stop-Process -Force; Unregister-ScheduledTask ot -Confirm:$false }
Remove-PSSession $s

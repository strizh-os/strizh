# Opens a build of tune.exe in the test machine and leaves it there to look at: show.ps1 -Arg --catalog [-Exe path]. Without -Exe the one copied last.
param([string]$Exe,[string]$Arg='--catalog',[string]$Name='wl-offline',[string]$User='five')
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
$s=New-PSSession -VMName $Name -Credential $cred; Invoke-Command -Session $s { New-Item -ItemType Directory -Force C:\strizh-lab\t|Out-Null; Get-Process tune,ask,proto -EA 0|Stop-Process -Force; Start-Sleep 1 }
if($Exe){ Copy-Item $Exe C:\strizh-lab\t\tune.exe -Force -ToSession $s; Copy-Item "$Lab\tune-app\*.ico" C:\strizh-lab\t -ToSession $s }
Invoke-Command -Session $s -ArgumentList $Arg,$User { param($a,$u)
 Register-ScheduledTask ot -Action (New-ScheduledTaskAction -Execute C:\strizh-lab\t\tune.exe -Argument $a) -Principal (New-ScheduledTaskPrincipal -UserId $u -LogonType Interactive) -Force|Out-Null; Start-ScheduledTask ot; Start-Sleep 8
 Get-Process tune -EA 0|select Id,MainWindowTitle,@{n='MB';e={[int]($_.WorkingSet64/1MB)}},@{n='private';e={[int]($_.PrivateMemorySize64/1MB)}},@{n='cpu';e={$_.CPU}}|Out-String; Get-Content "C:\Users\$u\AppData\Local\Strizh\window.log" -EA 0; Unregister-ScheduledTask ot -Confirm:$false }
Remove-PSSession $s

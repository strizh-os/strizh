# Runs candidate programs one by one in the VM's own session: start time, memory at rest, a picture of each.
# The VM goes back to the state it had before. Programs lie in K:\win-lab\cand\<name>.
param([string]$Name='wl-install',[string[]]$Only)
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8; $ProgressPreference='SilentlyContinue'
$snap='before-candidates'
if(Get-VMSnapshot -VMName $Name -Name $snap -EA 0){ throw "checkpoint $snap is still there" }
Checkpoint-VM -Name $Name -SnapshotName $snap
try{
 foreach($i in 1..30){ $s=New-PSSession -VMName $Name -Credential $cred -EA 0; if($s){ break }; Start-Sleep 5 }; if(!$s){ throw 'no session' }; "session after $i tries $(Get-Date -Format T)"
 Invoke-Command -Session $s { New-Item -ItemType Directory -Force C:\cand|Out-Null }; Get-ChildItem "$Lab\cand" -Directory|? { !$Only -or $_.Name -in $Only }|%{ Copy-Item $_.FullName C:\cand -Recurse -Force -ToSession $s }; Copy-Item "$Lab\cand\test.pdf" C:\cand -ToSession $s; Copy-Item "$PSScriptRoot\candidates-guest.ps1" C:\cand -Force -ToSession $s
 Invoke-Command -Session $s -ArgumentList (,$Only) { param($o)
  "$($o -join ',')"|Set-Content C:\cand\only.txt
  Register-ScheduledTask cand -Action (New-ScheduledTaskAction -Execute powershell.exe -Argument '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File C:\cand\candidates-guest.ps1') -Principal (New-ScheduledTaskPrincipal -UserId lab -LogonType Interactive) -Force|Out-Null; Start-ScheduledTask cand }
 "started $(Get-Date -Format T)"
 foreach($i in 1..140){ Start-Sleep 5; if(Invoke-Command -Session $s { Test-Path C:\cand\done.txt }){ break } }
 New-Item -ItemType Directory -Force "$Lab\cand-out"|Out-Null
 Copy-Item C:\cand\out\* "$Lab\cand-out" -Force -FromSession $s; Remove-PSSession $s; Get-Content "$Lab\cand-out\result.txt" -Encoding UTF8
}finally{ Restore-VMSnapshot -VMName $Name -Name $snap -Confirm:$false; if((Get-VM $Name).State -ne 'Running'){ Start-VM $Name }; Remove-VMSnapshot -VMName $Name -Name $snap }

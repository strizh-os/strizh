# Full comparison. One VM at a time: the lab lives on a hard disk, like the PCs this is for.
param([int]$Rounds=3,[int]$FirstSettle=1200)
. "$PSScriptRoot\common.ps1"
function Light {
  $s=New-PSSession -VMName wl-light -Credential $cred
  Copy-Item "$Lab\setup" 'C:\win-light' -Recurse -Force -ToSession $s; Remove-PSSession $s
  # Runs in the user's own session with full rights, the way a person would start it.
  In-Vm wl-light { $a=New-ScheduledTaskAction -Execute powershell.exe -Argument '-NoProfile -ExecutionPolicy Bypass -Command "& C:\win-light\light.ps1 *> C:\win-light\out.log; $? | Set-Content C:\win-light\done.txt"'
    Register-ScheduledTask light -Action $a -Principal (New-ScheduledTaskPrincipal -UserId lab -LogonType Interactive -RunLevel Highest) -Force|Out-Null; Start-ScheduledTask light }
  $until=(Get-Date).AddMinutes(60); $d=$null
  while(!$d -and (Get-Date) -lt $until){ Start-Sleep 20; try{ $d=In-Vm wl-light { if(Test-Path C:\win-light\done.txt){ Get-Content C:\win-light\done.txt } } }catch{} }
  In-Vm wl-light { Get-Content C:\win-light\out.log -Tail 400 }|Set-Content "$Lab\light-out.log" -Encoding UTF8
  if($d -ne 'True'){ throw "cleanup failed: $d" }
  In-Vm wl-light { Unregister-ScheduledTask light -Confirm:$false }
}
try{
  foreach($n in 'wl-stock','wl-light'){
    if(Test-Path "$Lab\$n.ready"){ continue }
    'wl-stock','wl-light'|? {$_ -ne $n}|%{ if((Get-VM $_).State -eq 'Running'){ Suspend-VM $_ } }
    if((Get-VM $n).State -eq 'Paused'){ Resume-VM $n }else{ if((Get-VM $n).State -eq 'Off'){ Start-VM $n } }
    Log "$n first desktop: $(Wait-Desktop $n 60) s"
    if($n -eq 'wl-light'){ Light; Log 'cleanup done' }
    Start-Sleep $FirstSettle   # Store updates and first-run work, the same time for both
    Off $n; Set-Content "$Lab\$n.ready" ok; Log "$n ready"
  }
  1..$Rounds|%{ foreach($n in 'wl-stock','wl-light'){ Log "round $_ $n"; & "$PSScriptRoot\measure.ps1" $n } }
  Log 'finished'
}catch{ Log "FAILED $_ $($_.ScriptStackTrace)"; exit 1 }

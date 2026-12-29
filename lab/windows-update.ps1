# Does the system survive an update of Windows, and what does it cost? Memory at rest before and after, on a checkpoint that can be gone back to.
# -After <when it had started, like 2026-12-28T02:54:48>: the updates are in and the restart is under way, only measure.
param([string]$Name='wl-offline',[string]$After)
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8; $log="$Lab\windows-update.log"
function Say($t){ "$(Get-Date -f HH:mm:ss) $t"|Tee-Object -Append $log }
function Booted { In-Vm $Name { (Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToString('s') } 30 }
# Windows finishes an update while it goes down and again while it comes up: on a slow disk that is far more than Restart-VM waits for.
function Came($was){ $t=(Get-Date).AddMinutes(90); while((Get-Date) -lt $t){ Start-Sleep 15; try{ $b=Booted; if($b -and $b -ne $was){ return } }catch{} }; Say 'did not come back in 90 minutes'; exit 1 }
function Again { $was=Booted; Restart-VM $Name -Force -Type Reboot; Came $was }
function Rest($label){ $t=(Get-Date).AddMinutes(12); while((Get-Date) -lt $t){ try{ $up=In-Vm $Name { ((Get-Date)-(Get-CimInstance Win32_OperatingSystem).LastBootUpTime).TotalSeconds } 20; if($up -gt 240){ break } }catch{}; Start-Sleep 10 }
 $r=In-Vm $Name { $v=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'; $m=1..5|%{ $o=Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory; [pscustomobject]@{a=$o.AvailableMBytes;c=$o.CommittedBytes/1MB}; Start-Sleep 4 }
  "build $($v.CurrentBuild).$($v.UBR), free memory $([int]($m.a|measure -Average).Average) MB, committed $([int]($m.c|measure -Average).Average) MB, processes $(@(Get-Process).Count), bar $(@(Get-Process smooth -EA 0).Count), programs $(@('Tune\tune','Ask\ask','Music\music','ViewRS\viewrs','HyperSnip\hypersnip'|? { Test-Path "C:\Program Files\$_.exe" }).Count) of 5, folder $(Get-Content 'C:\Program Files\Strizh\setup\version.txt' -EA 0)" } 400; Say "$label`: $r" }
if(!$After){
Again; Rest 'before'
Checkpoint-VM $Name -SnapshotName "before Windows update"; Say 'checkpoint'
In-Vm $Name { [IO.File]::WriteAllText('C:\strizh-lab\wu.ps1',@'
$ErrorActionPreference='Stop'; $l='C:\strizh-lab\wu.log'; "start $(Get-Date)">$l
try{ $s=New-Object -ComObject Microsoft.Update.Session; $f=$s.CreateUpdateSearcher().Search("IsInstalled=0 and Type='Software' and IsHidden=0").Updates; $c=New-Object -ComObject Microsoft.Update.UpdateColl
foreach($u in $f){ "found $($u.Title) $([int]($u.MaxDownloadSize/1MB)) MB">>$l; $u.AcceptEula(); [void]$c.Add($u) }
if($c.Count){ $d=$s.CreateUpdateDownloader(); $d.Updates=$c; "download $($d.Download().ResultCode) $(Get-Date)">>$l; $i=$s.CreateUpdateInstaller(); $i.Updates=$c; $r=$i.Install(); "install $($r.ResultCode) reboot $($r.RebootRequired) $(Get-Date)">>$l } }catch{ "error $_">>$l }; "end">>$l
'@); $a=New-ScheduledTaskAction -Execute powershell.exe -Argument '-NoProfile -ExecutionPolicy Bypass -File C:\strizh-lab\wu.ps1'; Register-ScheduledTask wu -Action $a -User SYSTEM -RunLevel Highest -Settings (New-ScheduledTaskSettingsSet -ExecutionTimeLimit 0) -Force|Out-Null; Start-ScheduledTask wu }
$t=(Get-Date).AddHours(3); while((Get-Date) -lt $t){ Start-Sleep 30; try{ $x=In-Vm $Name { Get-Content C:\strizh-lab\wu.log } 20; if($x -contains 'end'){ break } }catch{} }; $x|%{ Say "  $_" }
}
if($After){ Came $After } else { Again }; Say 'back after the update'; Rest 'after'
Start-Sleep 900; Again; Rest 'after, second start'

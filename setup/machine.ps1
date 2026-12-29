# Runs once during Setup as SYSTEM, before there is any user. Setup must go on whatever happens here.
# Nothing here needs the internet: everything lies in this folder.
# -Again: on a ready Windows, after an update or to repair. Says by its exit code whether everything went well.
param([switch]$Again)
# Windows gives us its own folder to come in, and empties it at a big update. So everything moves to ours, and works from there.
$home_="$env:ProgramFiles\Strizh\setup"
if($PSScriptRoot -ne $home_){ New-Item -ItemType Directory -Force $home_|Out-Null; robocopy $PSScriptRoot $home_ /MIR /R:2 /W:1 /NP /NFL /NDL|Out-Null
  if($LASTEXITCODE -lt 8){ & "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "$home_\machine.ps1"; if($LASTEXITCODE -eq 0){ Remove-Item $PSScriptRoot -Recurse -Force -EA 0 }; exit 0 } }
# Modules only of Windows itself: this runs as administrator, and other places are open to whoever is not.
$env:PSModulePath="$PSHOME\Modules"
$log="$PSScriptRoot\machine.log"; $bad=0
function Step($name,[scriptblock]$do){ try{ & $do *>> $log; "step=$name ok $(Get-Date -f s)"|Add-Content $log }catch{ $script:bad++; "step=$name FAILED $_ $($_.ScriptStackTrace)"|Add-Content $log } }
# Windows 11 otherwise stops at "Let's connect you to a network" and goes no further without one.
if(!$Again){
Step 'no-network' { reg add HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\OOBE /v BypassNRO /t REG_DWORD /d 1 /f }
Step 'light' { & "$PSScriptRoot\light.ps1" -Machine }
}
Step 'programs' { & "$PSScriptRoot\programs.ps1" }
# Our name and pictures. Windows' own files stay as they are: only what it lets a PC maker set.
Step 'strizh' {
  $d="$env:ProgramFiles\Strizh"; New-Item -ItemType Directory -Force $d; Copy-Item "$PSScriptRoot\look\strizh\*" $d -Recurse -Force
  $k='HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\OEMInformation'; New-Item $k -Force; Set-ItemProperty $k Manufacturer 'StrizhOS'; Set-ItemProperty $k Logo "$d\about.bmp"
  $p="$env:ProgramData\Microsoft\User Account Pictures"; Copy-Item "$d\user*.png","$d\user.bmp" $p -Force
  # Folder closed and open, a disk: numbers of Windows' own pictures.
  $k='HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons'; New-Item $k -Force; foreach($i in @{'3'='folder';'4'='folder-open';'8'='drive'}.GetEnumerator()){ Set-ItemProperty $k $i.Key "$d\icons\$($i.Value).ico,0" }
  # Edge stays Edge, only the picture of its shortcuts is ours.
  & "$PSScriptRoot\edge-icon.ps1" }
# Every new user gets the look at the first sign-in.
Step 'users' {
  reg load HKU\LightUser "$env:SystemDrive\Users\Default\NTUSER.DAT"
  reg add HKU\LightUser\Software\Microsoft\Windows\CurrentVersion\RunOnce /v Strizh /t REG_SZ /d "\`"$env:ProgramFiles\Tune\tune.exe\`" --prepare" /f
  # Windows opens its own Start by itself at the first sign-in.
  reg add HKU\LightUser\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced /v StartShownOnUpgrade /t REG_DWORD /d 1 /f
  # Windows holds back everything that starts by itself until the disk is quiet: minutes on a slow one, and our bar with it.
  foreach($v in 'StartupDelayInMSec','WaitForIdleState'){ reg add HKU\LightUser\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize /v $v /t REG_DWORD /d 0 /f }
  reg unload HKU\LightUser }
# Looks for a new version of ours once a day, in the session of whoever is there, and only tells. Nothing stays in memory.
Step 'news' {
  $t="$env:ProgramFiles\Tune\tune.exe"; $k='HKLM:\Software\Classes\strizh'; New-Item -Force "$k\shell\open\command" -Value "`"$t`" --part=fresh"; Set-ItemProperty $k 'URL Protocol' ''; New-Item -Force "$k\DefaultIcon" -Value "$env:ProgramFiles\Tune\tune.ico"
  $at=New-ScheduledTaskTrigger -Daily -At 12:00 -RandomDelay (New-TimeSpan -Hours 4)
  Register-ScheduledTask 'Strizh news' -Force -Trigger $at -Action (New-ScheduledTaskAction -Execute $t -Argument '--news') -Principal (New-ScheduledTaskPrincipal -GroupId S-1-5-32-545) -Settings (New-ScheduledTaskSettingsSet -StartWhenAvailable -RunOnlyIfNetworkAvailable -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit (New-TimeSpan -Minutes 5)) }
# Edge writes its shortcuts anew when it updates, and with them its own picture.
Step 'edge icon' {
  $at=New-ScheduledTaskTrigger -AtLogOn; $at.Delay='PT2M'
  Register-ScheduledTask 'Strizh Edge icon' -Force -Trigger $at -Action (New-ScheduledTaskAction -Execute powershell.exe -Argument "-NoProfile -NonInteractive -ExecutionPolicy Bypass -File `"$PSScriptRoot\edge-icon.ps1`"") -Principal (New-ScheduledTaskPrincipal -UserId S-1-5-18 -LogonType ServiceAccount) -Settings (New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -Priority 8 -ExecutionTimeLimit (New-TimeSpan -Minutes 5)) }
# Edge otherwise starts with Windows and stays in memory. "Recommended": the person can turn it back on in Edge.
Step 'edge' { foreach($v in 'StartupBoostEnabled','BackgroundModeEnabled'){ reg add HKLM\SOFTWARE\Policies\Microsoft\Edge\Recommended /v $v /t REG_DWORD /d 0 /f } }
# The search of Windows' own Start keeps a browser in memory, about 150 MB. Without it the search is the plain one and works the same.
Step 'search' { reg add 'HKLM\SYSTEM\CurrentControlSet\Control\FeatureManagement\Overrides\8\1694661260' /v EnabledState /t REG_DWORD /d 1 /f }
if($Again -and $bad){ exit 1 }
exit 0

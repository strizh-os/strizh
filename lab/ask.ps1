# Installs "Ask" into the running VM, pins it to Smooth and opens it.
param([string]$Name='wl-install',[switch]$Open)
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
$s=New-PSSession -VMName $Name -Credential $cred
Invoke-Command -Session $s { Get-Process ask -EA 0|Stop-Process -Force; New-Item -ItemType Directory -Force 'C:\Program Files\Ask'|Out-Null }
Copy-Item "$Lab\ask-app\target\release\ask.exe","$Lab\ask-app\ask.ico" 'C:\Program Files\Ask' -Force -ToSession $s; Invoke-Command -Session $s { if($using:Open){ Set-Content C:\light-look\open 1 }else{ Remove-Item C:\light-look\open -EA 0 } }; Remove-PSSession $s
In-Vm $Name {
 $l=(New-Object -ComObject WScript.Shell).CreateShortcut("$env:ProgramData\Microsoft\Windows\Start Menu\Programs\Ask.lnk"); $l.TargetPath='C:\Program Files\Ask\ask.exe'; $l.IconLocation='C:\Program Files\Ask\ask.ico'; $l.Save()
 @'
Start-Sleep 2
$id=(Get-StartApps|? Name -eq 'Ask').AppID; $ex=(Get-StartApps|? AppID -match 'Microsoft.Windows.Explorer').AppID; $ed=(Get-StartApps|? Name -eq 'Microsoft Edge').AppID; $st=(Get-StartApps|? AppID -match 'WindowsStore').AppID
$c="$env:LOCALAPPDATA\Smooth\config.toml"; $sm="$env:LOCALAPPDATA\Programs\Smooth\smooth.exe"
Start-Process $sm --quit -Wait; Start-Sleep 2
$pins='pins = ['+(($id,$ex,$ed,$st|? {$_}|%{"'$_'"}) -join ', ')+']'
$t=[IO.File]::ReadAllText($c); $t=[regex]::Replace($t,'(?ms)^pins = .*?\]\r?\n',''); $t=$t -replace '(?m)^\[bar\]\r?$',("[bar]`n"+$pins.Replace('$','$$')); [IO.File]::WriteAllText($c,$t)
Start-Process $sm; "$pins"|Set-Content C:\light-look\ask.txt; Start-Sleep 6; if(Test-Path C:\light-look\open){ Start-Process 'C:\Program Files\Ask\ask.exe' }
'@|Set-Content C:\light-look\ask.ps1 -Encoding UTF8
 Register-ScheduledTask ask -Action (New-ScheduledTaskAction -Execute powershell.exe -Argument '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File C:\light-look\ask.ps1') -Principal (New-ScheduledTaskPrincipal -UserId lab -LogonType Interactive) -Force|Out-Null
 Start-ScheduledTask ask; Start-Sleep 24; Get-Content C:\light-look\ask.txt; "ask=$(@(Get-Process ask -EA 0).Count) smooth=$(@(Get-Process smooth -EA 0).Count) webview=$(@(Get-Process msedgewebview2 -EA 0).Count)"; Unregister-ScheduledTask ask -Confirm:$false } 90

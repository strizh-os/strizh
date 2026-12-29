# Puts the "beautiful" look into a running VM, in the user's own session.
param([string]$Name='wl-install')
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
In-Vm $Name { ipconfig /release|Out-Null; ipconfig /renew|Out-Null; "internet: $([bool](Resolve-DnsName ya.ru -EA 0))"; New-Item -ItemType Directory -Force C:\light-look|Out-Null } 90
$s=New-PSSession -VMName $Name -Credential $cred; Copy-Item "$Lab\setup\look\*","$Lab\tools\smooth.exe","$Lab\tools\vc_redist.x64.exe" C:\light-look -Force -ToSession $s; Remove-PSSession $s
# A clean Windows has no Visual C++ runtime, and Smooth does not start without it.
In-Vm $Name { if(!(Test-Path C:\Windows\System32\vcruntime140.dll)){ $p=Start-Process C:\light-look\vc_redist.x64.exe '/install /quiet /norestart' -Wait -PassThru; "vc++ exit $($p.ExitCode)" } } 180
In-Vm $Name {
 @'
$p='HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
Set-ItemProperty $p AppsUseLightTheme 0; Set-ItemProperty $p SystemUsesLightTheme 0; Set-ItemProperty $p EnableTransparency 1
Add-Type 'using System.Runtime.InteropServices; public class W{[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern bool SystemParametersInfo(int a,int b,string c,int d);}'
[void][W]::SystemParametersInfo(20,0,'C:\Windows\Web\Wallpaper\Windows\img19.jpg',3)
New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\Smooth"|Out-Null; Copy-Item C:\light-look\smooth.toml "$env:LOCALAPPDATA\Smooth\config.toml" -Force
C:\light-look\smooth.exe --install *> C:\light-look\log.txt
# Smooth leaves this to its settings page.
Set-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run Smooth ('"'+$env:LOCALAPPDATA+'\Programs\Smooth\smooth.exe"')
'@|Set-Content C:\light-look\user.ps1
 $a=New-ScheduledTaskAction -Execute powershell.exe -Argument '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File C:\light-look\user.ps1'
 Register-ScheduledTask look -Action $a -Principal (New-ScheduledTaskPrincipal -UserId lab -LogonType Interactive) -Force|Out-Null; Start-ScheduledTask look; Start-Sleep 25
 Get-Content C:\light-look\log.txt -EA 0; "smooth running: $(@(Get-Process smooth -EA 0).Count)"; Get-ChildItem $env:LOCALAPPDATA\Programs\Smooth,$env:LOCALAPPDATA\Smooth -EA 0|%{$_.FullName}; Unregister-ScheduledTask look -Confirm:$false } 90

# After an installation: did our files arrive, did the cleanup run, what is in the system.
param([string]$Name='wl-install',[int]$Minutes=90)
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
"desktop: $(Wait-Desktop $Name $Minutes) s after the last boot, vm up $((Get-VM $Name).Uptime)"
In-Vm $Name { $d='C:\Program Files\Strizh\setup'
 "files: $(Test-Path $d\light.ps1)  installed: $((Get-CimInstance Win32_OperatingSystem).Caption) $((Get-CimInstance Win32_OperatingSystem).InstallDate)"
 if(Test-Path $d\machine.log){ Get-Content $d\machine.log|? {$_ -match 'result=|rror|ailed|Warning|не удалось|Exception'}|select -Last 25 }
 'user apps: '+@(Get-AppxPackage).Count+' | left over: '+((Get-AppxPackage|? Name -match 'Xbox|Gaming|YourPhone|CrossDevice|GetHelp|Outlook|Copilot|Teams|Clipchamp|Bing|Solitaire|Todos|PowerAutomate|Widgets|WebExp|OfficeHub|Feedback').Name -join ' ')
 'onedrive: '+(Test-Path "$env:LOCALAPPDATA\Microsoft\OneDrive\OneDrive.exe")+' '+(Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run -EA 0).OneDriveSetup
 'transparency: '+(Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize -EA 0).EnableTransparency+'  extensions hidden: '+(Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced).HideFileExt
 'store/edge/defender/updates: '+@(Get-AppxPackage Microsoft.WindowsStore).Count+' '+(Test-Path 'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe')+' '+(Get-Service WinDefend).Status+' '+(Get-Service wuauserv).StartType } 90

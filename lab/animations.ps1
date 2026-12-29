# The switch from setup\animations.ps1 in the VM user's session.
param([string]$Name='wl-install',[switch]$Off)
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
$s=New-PSSession -VMName $Name -Credential $cred; Copy-Item "$Lab\setup\animations.ps1" C:\light-look -Force -ToSession $s; Remove-PSSession $s
$flag=if($Off){' -Off'}else{''}
In-Vm $Name ([scriptblock]::Create("Register-ScheduledTask anim -Action (New-ScheduledTaskAction -Execute powershell.exe -Argument '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File C:\light-look\animations.ps1$flag') -Principal (New-ScheduledTaskPrincipal -UserId lab -LogonType Interactive) -Force|Out-Null; Start-ScheduledTask anim; Start-Sleep 6; Unregister-ScheduledTask anim -Confirm:`$false; `$sid=(Get-CimInstance Win32_UserAccount -Filter `"Name='lab'`").SID; 'animations in windows: '+[bool]((gp `"Registry::HKEY_USERS\`$sid\Control Panel\Desktop`").UserPreferencesMask[4] -band 2)")) 60

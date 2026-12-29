# First sign-in of a new user in an installed VM, without installing Windows again. Times are counted from the start of their desktop.
# Use shutdown inside the VM, never Restart-VM: it spoiled a file just copied.
param([string]$Name='wl-offline',[string]$User='two')
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
if((Get-VM $Name).State -ne 'Running'){ Start-VM $Name }
foreach($i in 1..30){ try{ $s=New-PSSession -VMName $Name -Credential $cred -EA Stop; break }catch{ Start-Sleep 4 } }
$l='C:\Program Files\Strizh\setup'; Copy-Item "$Lab\setup\*.ps1","$Lab\setup\look" $l -Recurse -Force -ToSession $s; Copy-Item "$Lab\setup\programs\Ask","$Lab\setup\programs\HyperSnip","$Lab\setup\programs\Tune","$Lab\setup\programs\ViewRS" "$l\programs" -Recurse -Force -ToSession $s
Invoke-Command -Session $s -ArgumentList $User,(Get-Content "$Lab\password.txt").Trim() { param($u,$p) $l='C:\Program Files\Strizh\setup'
 powershell -NoProfile -ExecutionPolicy Bypass -File "$l\programs.ps1"|select -Last 4
 # Only the steps about users and Edge: the rest has been done by the installation.
 $t=(Get-Content "$l\machine.ps1" -Raw -Encoding UTF8); $t=$t -replace "(?m)^Step '(no-network|light|programs)'.*$",''; [IO.File]::WriteAllText("$l\part.ps1",$t,[Text.UTF8Encoding]::new($true)); powershell -NoProfile -ExecutionPolicy Bypass -File "$l\part.ps1"; Remove-Item "$l\part.ps1"
 Get-Content "$l\machine.log"|select -Last 6|? { $_ -match 'step' }
 New-LocalUser $u -Password (ConvertTo-SecureString $p -AsPlainText -Force)|Out-Null; Add-LocalGroupMember -SID S-1-5-32-545 -Member $u
 $w='HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon'; Set-ItemProperty $w AutoAdminLogon 1; Set-ItemProperty $w DefaultUserName $u; Set-ItemProperty $w DefaultPassword $p; Set-ItemProperty $w DefaultDomainName $env:COMPUTERNAME }
# From inside: Restart-VM is a reset button and loses what is not on the disk yet.
Invoke-Command -Session $s { shutdown /r /t 2 }; "restarted $(Get-Date -f T)"

# The update people get: K:\win-lab\release\strizh-<version>.zip and system.json, to be signed by lab/sign.py and published by hand.
# release.ps1 0.9.1 -Notes 'What is new','And this'. The tag of the release is v<version>.
param([Parameter(Mandatory)][ValidatePattern('^\d+(\.\d+)+$')][string]$Version,[Parameter(Mandatory)][string[]]$Notes)
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
# A build for the test machine takes updates from its own disk.
$t="$Lab\tune-app\target\release\tune.exe"; if([Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($t)).Contains('strizh-lab')){ throw 'tune.exe is a test build' }
& "$PSScriptRoot\pack.ps1" -Version $Version|select -Last 1
$r="$Lab\release"; $d="$r\$Version"; New-Item -ItemType Directory -Force $r|Out-Null; Remove-Item $d -Recurse -Force -EA 0; robocopy "$Lab\setup" "$d\setup" /MIR /NP /NFL /NDL /NJH /NJS|Out-Null
Remove-Item "$d\setup\machine.log" -EA 0
# For a new computer: the build and what turns Microsoft's image into ours.
New-Item -ItemType Directory "$d\media"|Out-Null; Copy-Item "$Lab\media\autounattend.xml","$Lab\media\new-iso.ps1","$Lab\media\make-iso.ps1" "$d\media"; Copy-Item "$Lab\media\make-iso.cmd" $d
$i="$r\StrizhOS-$Version.zip"; Remove-Item $i -EA 0; tar.exe -a -cf $i -C $d .; "$i $([math]::Round((Get-Item $i).Length/1MB)) MB"
# «Файлы» update themselves, and Defender takes their installer for a trojan. It only comes with the installation.
Remove-Item "$d\setup\programs\rustyfiles-setup.exe" -EA 0
$z="$r\strizh-$Version.zip"; Remove-Item $z -EA 0; tar.exe -a -cf $z -C "$d\setup" .; Remove-Item $d -Recurse -Force; $f=Get-Item $z
$j=[ordered]@{format=1;kind='system';serial=[DateTimeOffset]::UtcNow.ToUnixTimeSeconds();version=$Version;url="https://github.com/strizh-os/strizh/releases/download/v$Version/strizh-$Version.zip";size=$f.Length;sha256=(Get-FileHash $f).Hash.ToLower();notes=@($Notes)}
[IO.File]::WriteAllText("$r\system.json",($j|ConvertTo-Json),[Text.UTF8Encoding]::new($false)); "$z $([math]::Round($f.Length/1MB)) MB"

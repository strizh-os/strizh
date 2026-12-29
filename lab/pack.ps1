# Gathers the programs for setup\programs from the tested downloads. What is not ours must be exactly what was tested: programs\pins.txt.
param([string]$Tune="target\release",[string]$Version)
. "$PSScriptRoot\common.ps1"; $ErrorActionPreference='Stop'; $c="$Lab\cand"; $p="$Lab\setup\programs"
$pins=@{}; Get-Content "$Lab\setup\pins.txt"|? { $_ -match '^[0-9a-f]{64} ' }|%{ $pins[$_.Substring(66)]=$_.Substring(0,64) }
function Same($name,$hash){ if(!$pins[$name] -or $pins[$name] -ne $hash){ throw "$name is not the file that was tested: $hash" } }
function Check($name,$file){ Same $name (Get-FileHash $file).Hash.ToLower() }
Check rustyfiles-setup.exe "$c\rustyfiles-setup.exe"; Check rclone.exe "$c\hyperdrive\1.76.1\rclone.exe"; Check vc_redist.x64.exe "$Lab\tools\vc_redist.x64.exe"; Check SumatraPDF.exe (Get-ChildItem "$c\sumatra\*.exe").FullName
Check hypertask.exe (Get-ChildItem "$c\hypertask" -Recurse -Filter hypertask.exe|select -First 1).FullName
$d="$Lab\setup\Win11Debloat"; $l=[string[]](Get-ChildItem $d -Recurse -File -Force|%{ $_.FullName.Substring($d.Length+1).ToLower()+' '+(Get-FileHash $_.FullName).Hash.ToLower() }); [Array]::Sort($l,[StringComparer]::Ordinal)
Same Win11Debloat ([BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($l -join "`n"))).Replace('-','').ToLower())
if(Test-Path $p){ Remove-Item $p -Recurse -Force }
function Put($name,$src){ New-Item -ItemType Directory -Force "$p\$name"|Out-Null; Copy-Item $src "$p\$name" -Recurse -Force }
Put Tune "$Lab\tune-app\$Tune\tune.exe","$Lab\tune-app\tune.ico","$Lab\tune-app\catalog.ico","$Lab\tune-app\guide.ico"
Put Ask "$Lab\ask-app\target\release\ask.exe","$Lab\ask-app\ask.ico"
Put Music "$Lab\music-app\target\release\music.exe"
foreach($x in @('HyperSnip','hypersnip','hypersnip.exe'),@('HyperTask','hypertask','hypertask.exe'),@('ViewRS','viewrs','viewrs.exe')){ Put $x[0] "$((Get-ChildItem "$c\$($x[1])" -Recurse -Filter $x[2]|select -First 1).DirectoryName)\*" }
# Ours, with Russian: programs\hypersnip.
Copy-Item "$env:USERPROFILE\light-build\hypersnip\target\release\hypersnip.exe" "$p\HyperSnip" -Force
# Ours, in Russian: programs\viewrs.
Copy-Item "$env:USERPROFILE\light-build\viewrs\target\release\viewrs.exe" "$p\ViewRS" -Force
New-Item -ItemType Directory -Force "$p\SumatraPDF"|Out-Null; Copy-Item (Get-ChildItem "$c\sumatra\*.exe").FullName "$p\SumatraPDF\SumatraPDF.exe"
Copy-Item "$c\rustyfiles-setup.exe","$env:USERPROFILE\light-build\smooth\target\release\smooth.exe","$Lab\tools\vc_redist.x64.exe" $p
# The add-on of Files for cloud drives. Its folder is named by the version.
Put hyperdrive "$c\hyperdrive\1.76.1"
Get-ChildItem $p|%{ "$($_.Name) $([math]::Round((Get-ChildItem $_.FullName -Recurse -File|measure Length -Sum).Sum/1MB,1)) MB" }
if($Version){ [IO.File]::WriteAllText("$Lab\setup\version.txt",$Version) }
# What repairing compares with: every file of the folder and its hash.
$d="$Lab\setup"; $l=Get-ChildItem $d -Recurse -File -Force|? { $_.Name -notin 'files.txt','machine.log' }|%{ (Get-FileHash $_.FullName).Hash.ToLower()+'  '+$_.FullName.Substring($d.Length+1) }; [IO.File]::WriteAllText("$d\files.txt",($l -join "`n")+"`n",[Text.UTF8Encoding]::new($false)); "version $((Get-Content "$d\version.txt").Trim()), $($l.Count) files"

# Trying updates in wl-offline without publishing anything. Needs tune.exe built with "--features lab": it reads C:\strizh-lab instead of GitHub.
#   update-test.ps1 pack 0.9.1            the setup folder as K:\win-lab\updates\0.9.1.zip, with its system.json to be signed by lab/sign.py
#   update-test.ps1 pack 0.9.2 -Break     the same with programs that cannot be put in place
#   update-test.ps1 offer 0.9.1           gives it to the VM
#   update-test.ps1 do update|repair|back runs the administrator's part and says how it ended
#   update-test.ps1 state
param([string]$What,[string]$Which,[switch]$Break,[string]$Name='wl-offline')
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8; $u="$Lab\updates"
function Hashes($d){ $l=Get-ChildItem $d -Recurse -File -Force|? { $_.Name -notin 'files.txt','machine.log' }|%{ (Get-FileHash $_.FullName).Hash.ToLower()+'  '+$_.FullName.Substring($d.Length+1) }; [IO.File]::WriteAllText("$d\files.txt",($l -join "`n")+"`n",[Text.UTF8Encoding]::new($false)) }
switch($What){
 'pack' { $d="$u\$Which"; New-Item -ItemType Directory -Force $u|Out-Null; robocopy "$Lab\setup" $d /MIR /NP /NFL /NDL /NJH /NJS|Out-Null
  [IO.File]::WriteAllText("$d\version.txt",$Which); if($Break){ Remove-Item "$d\programs\Ask" -Recurse -Force }; Hashes $d
  Remove-Item "$d.zip","$d\programs\rustyfiles-setup.exe" -EA 0; tar.exe -a -cf "$d.zip" -C $d .; $f=Get-Item "$d.zip"
  $j=[ordered]@{format=1;kind='system';serial=[DateTimeOffset]::UtcNow.ToUnixTimeSeconds();version=$Which;url="file:///C:/strizh-lab/$Which.zip";size=$f.Length;sha256=(Get-FileHash $f).Hash.ToLower();notes=@("Проверка $Which")}
  [IO.File]::WriteAllText("$d.json",($j|ConvertTo-Json),[Text.UTF8Encoding]::new($false)); "$Which $([math]::Round($f.Length/1MB)) MB"; Remove-Item $d -Recurse -Force }
 'offer' { $s=New-PSSession -VMName $Name -Credential $cred; Invoke-Command -Session $s { New-Item -ItemType Directory -Force C:\strizh-lab|Out-Null }
  Copy-Item "$u\$Which.zip" "C:\strizh-lab\" -ToSession $s; Copy-Item "$u\$Which.json" C:\strizh-lab\system.json -ToSession $s; Copy-Item "$u\$Which.json.sig" C:\strizh-lab\system.json.sig -ToSession $s; Remove-PSSession $s; "offered $Which" }
 'do' { $t=Get-Date; In-Vm $Name ([scriptblock]::Create("`$p=Start-Process 'C:\Program Files\Tune\tune.exe' '--$Which' -Wait -PassThru; 'exit '+`$p.ExitCode")) 600; "$([math]::Round(((Get-Date)-$t).TotalSeconds)) s" } }
In-Vm $Name { $b='C:\Program Files\Strizh'; "setup $(Get-Content "$b\setup\version.txt" -EA 0), back $(Get-Content "$b\back\version.txt" -EA 0), folders: $((Get-ChildItem $b|select -Expand Name) -join ' ')"; Get-Content "$b\update.log" -Tail 3 -EA 0
 Get-Content "$b\setup\machine.log" -EA 0|? { $_ -match '^step.*FAILED' }|select -Last 3
 foreach($x in 'Tune\tune','Ask\ask','Music\music','ViewRS\viewrs','HyperSnip\hypersnip'){ $f="C:\Program Files\$x.exe"; if(!(Test-Path $f)){ "NO $x" } }; "running: $((Get-Process smooth,tune,ask,music,hypersnip,rustyfiles -EA 0|%{ $_.Name }) -join ' ')" } 60

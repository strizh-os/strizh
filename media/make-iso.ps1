# What a person runs, by make-iso.cmd: asks for Microsoft's image and puts the image of StrizhOS next to it.
param([string]$Source)
$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[Text.Encoding]::UTF8
$setup="$PSScriptRoot\..\setup"; $version=(Get-Content "$setup\version.txt").Trim()
"Стриж $version`n"
if(!$Source){
  'Выберите образ Windows 11, скачанный с сайта Microsoft: https://www.microsoft.com/software-download/windows11'
  Add-Type -AssemblyName System.Windows.Forms; $d=New-Object Windows.Forms.OpenFileDialog -Property @{Title='Образ Windows 11 с сайта Microsoft';Filter='Образ диска (*.iso)|*.iso'}
  if($d.ShowDialog() -ne 'OK'){ 'Образ не выбран.'; exit 1 }; $Source=$d.FileName
}
try{
  # Every file as it left us: a half unpacked archive makes a system without half of its programs.
  $bad=@(Get-Content "$setup\files.txt" -Encoding UTF8|? { $_ }|? { $f="$setup\"+$_.Substring(66); !(Test-Path -LiteralPath $f) -or (Get-FileHash -LiteralPath $f).Hash -ne $_.Substring(0,64) })
  if($bad){ throw "Не хватает файлов или они повреждены ($($bad.Count)). Распакуйте архив ещё раз, целиком. Если антивирус убрал файл, он назовёт его в своём журнале." }
  $Source=(Resolve-Path -LiteralPath $Source).Path; $out=Join-Path (Split-Path $Source) "StrizhOS-$version.iso"
  if($Source -eq $out){ throw 'Это уже образ Стрижа. Нужен образ с сайта Microsoft.' }
  $need=(Get-Item -LiteralPath $Source).Length+2GB; $free=(Get-PSDrive (Split-Path $out -Qualifier).TrimEnd(':')).Free
  if($free -lt $need){ throw "Не хватает места: нужно $([math]::Ceiling($need/1GB)) ГБ рядом с образом." }
  'Собираю. Это займёт несколько минут...'
  & "$PSScriptRoot\new-iso.ps1" -Source $Source -Out $out -Setup $setup|Out-Null
  "`nГотово: $out`nТеперь запишите его на флешку, например программой Rufus: https://rufus.ie"
  Start-Process explorer.exe "/select,`"$out`""
}catch{
  $why=switch -Wildcard ("$_"){ '*not signed*' {'Образ не от Microsoft: подпись установщика не сошлась.'} '*not for x64*' {'Нужен образ для обычных компьютеров, x64.'} '*not in Russian*' {'Нужен образ на русском языке: на странице загрузки выберите «Русский».'} default {"$_"} }
  Write-Host "`nНе получилось. $why" -ForegroundColor Yellow; exit 1
}

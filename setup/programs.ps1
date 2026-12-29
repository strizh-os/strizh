# Our programs, for every user of the computer. Runs as administrator: during Setup and on a ready Windows alike.
# Their files lie in "programs" beside this script, see lab\pack.ps1.
# Modules only of Windows itself: this runs as administrator, and other places are open to whoever is not.
$env:PSModulePath="$PSHOME\Modules"
$ErrorActionPreference='Stop'; $from="$PSScriptRoot\programs"; $to=$env:ProgramFiles; $menu="$env:ProgramData\Microsoft\Windows\Start Menu\Programs"
# A clean Windows has no Visual C++ runtime, and Smooth does not start without it.
if(!(Test-Path "$env:SystemRoot\System32\vcruntime140.dll")){ $p=Start-Process "$from\vc_redist.x64.exe" '/install /quiet /norestart' -Wait -PassThru; "vc++ exit $($p.ExitCode)" }
$list=@(
 @{dir='Tune';exe='tune.exe';name='Настройки';icon='tune.ico';id='Strizh.Tune'},
 @{dir='Tune';exe='tune.exe';name='Каталог';icon='catalog.ico';args='--catalog';id='Strizh.Catalog'},
 @{dir='Tune';exe='tune.exe';name='Справка';icon='guide.ico';args='--guide';id='Strizh.Guide'},
 @{dir='Ask';exe='ask.exe';name='Спросить';look='ask'}, @{dir='HyperSnip';exe='hypersnip.exe';name='Снимок экрана';look='snip'}, @{dir='HyperTask';exe='hypertask.exe';name='Нагрузка';look='load'},
 @{dir='Music';exe='music.exe';name='Музыка';look='music'},
 @{dir='SumatraPDF';exe='SumatraPDF.exe';name='Чтение PDF';look='pdf'}, @{dir='ViewRS';exe='viewrs.exe';name='Фото';look='photo'})
# Called by what they do: the makers' names say nothing to most people. Theirs are in the programs themselves.
'Ask','HyperSnip','HyperTask','SumatraPDF','ViewRS','Настройка'|%{ Remove-Item "$menu\$_.lnk" -EA 0 }
$shell=New-Object -ComObject WScript.Shell
# The same file under a second name, not a copy: the disk of a weak computer is small. A file in use can be renamed, not replaced.
# With -Recurse, Get-ChildItem says nothing about a folder that is not there.
function Put($src,$dst){ if(!(Test-Path $src)){ throw "no $src" }; New-Item -ItemType Directory -Force $dst|Out-Null
  Get-ChildItem $dst -Recurse -Force -File -Filter *.gone|Remove-Item -Force -EA 0
  foreach($f in Get-ChildItem $src -Recurse -Force -File){ $t=Join-Path $dst $f.FullName.Substring($src.Length+1); New-Item -ItemType Directory -Force (Split-Path $t)|Out-Null
    if(Test-Path -LiteralPath $t){ try{ Remove-Item -LiteralPath $t -Force }catch{ Rename-Item -LiteralPath $t "$([IO.Path]::GetFileName($t)).$(Get-Random).gone" } }
    New-Item -ItemType HardLink -Path $t -Target $f.FullName|Out-Null } }
$done=@()
foreach($x in $list){
  if($done -notcontains $x.dir){ Put "$from\$($x.dir)" "$to\$($x.dir)"; $done+=$x.dir }
  if(!(Test-Path "$to\$($x.dir)\$($x.exe)")){ throw "no $($x.exe)" }
  $l=$shell.CreateShortcut("$menu\$($x.name).lnk"); $l.TargetPath="$to\$($x.dir)\$($x.exe)"; $l.Arguments="$($x.args)"; if($x.icon){ $l.IconLocation="$to\$($x.dir)\$($x.icon)" }elseif($x.look){ $l.IconLocation="$to\Strizh\icons\$($x.look).ico" }; $l.Save()
  if($x.id){ $p=Start-Process "$to\Tune\tune.exe" "--label `"$menu\$($x.name).lnk`" $($x.id)" -Wait -PassThru; if($p.ExitCode){ throw "no name for $($x.name)" } }; $x.name }
# Its charts glide, and for that it draws its window 60 times a second: 80% of a core without a good graphics card. Once a second, like the Task Manager, takes 2%.
if(!$env:HYPERTASK_CHART_MODE){ [Environment]::SetEnvironmentVariable('HYPERTASK_CHART_MODE','off','Machine') }
# What opens what. Windows lets only the person change it later, so the defaults are for users who are not there yet.
$open=@{ 'Strizh.Pdf'=@("$to\SumatraPDF\SumatraPDF.exe",'SumatraPDF',@('.pdf','.epub','.djvu','.fb2')); 'Strizh.Picture'=@("$to\ViewRS\viewrs.exe",'ViewRS',@('.jpg','.jpeg','.png','.webp','.gif','.bmp','.tif','.tiff','.heic','.heif')) }
$xml="<?xml version=`"1.0`" encoding=`"UTF-8`"?>`n<DefaultAssociations>`n"
foreach($id in $open.Keys){ $exe,$name,$ext=$open[$id]; $c="HKLM:\Software\Classes\$id"
  New-Item -Force "$c\shell\open\command" -Value "`"$exe`" `"%1`""|Out-Null; New-Item -Force "$c\DefaultIcon" -Value "$exe,0"|Out-Null
  $cap="HKLM:\Software\Strizh\$name\Capabilities"; New-Item -Force "$cap\FileAssociations"|Out-Null; Set-ItemProperty $cap ApplicationName $name; Set-ItemProperty $cap ApplicationDescription $name
  Set-ItemProperty HKLM:\Software\RegisteredApplications "Strizh $name" "Software\Strizh\$name\Capabilities"
  foreach($e in $ext){ Set-ItemProperty "$cap\FileAssociations" $e $id; New-Item -Force "HKLM:\Software\Classes\$e\OpenWithProgids" -EA 0|Out-Null; Set-ItemProperty "HKLM:\Software\Classes\$e\OpenWithProgids" $id ''; $xml+="  <Association Identifier=`"$e`" ProgId=`"$id`" ApplicationName=`"$name`" />`n" } }
# The links other programs take a screenshot by. Windows has a handler of its own for them besides the removed Snipping Tool, and asks which one to use unless told.
$c='HKLM:\Software\Classes\Strizh.Snip'; New-Item -Force "$c\shell\open\command" -Value "`"$to\HyperSnip\hypersnip.exe`" --snip"|Out-Null; Set-ItemProperty $c 'URL Protocol' ''
$cap='HKLM:\Software\Strizh\HyperSnip\Capabilities'; New-Item -Force "$cap\UrlAssociations"|Out-Null; Set-ItemProperty $cap ApplicationName HyperSnip; Set-ItemProperty $cap ApplicationDescription HyperSnip; Set-ItemProperty HKLM:\Software\RegisteredApplications 'Strizh HyperSnip' 'Software\Strizh\HyperSnip\Capabilities'
foreach($n in 'ms-screenclip','ms-screensketch'){ Remove-Item "HKLM:\Software\Classes\$n" -Recurse -EA 0; Set-ItemProperty "$cap\UrlAssociations" $n Strizh.Snip; $xml+="  <Association Identifier=`"$n`" ProgId=`"Strizh.Snip`" ApplicationName=`"HyperSnip`" />`n" }
$f="$PSScriptRoot\open.xml"; [IO.File]::WriteAllText($f,$xml+'</DefaultAssociations>'); $r=dism /online /Import-DefaultAppAssociations:$f; "associations exit $LASTEXITCODE"

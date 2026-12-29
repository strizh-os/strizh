# The look and the programs for the person signed in now. Runs in their own session, once, at the first sign-in.
$ErrorActionPreference='Stop'; $from="$PSScriptRoot\programs"; $run='HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$mark="$env:LOCALAPPDATA\Strizh"; New-Item -ItemType Directory -Force $mark|Out-Null; Start-Transcript "$mark\user.log" -Force|Out-Null
# The name of the step is for the screen that stands in front of all this: tune-app\src\panel.rs.
function Step($name,[scriptblock]$do){ Set-Content "$mark\step" $name -EA 0; try{ & $do; "ok $name" }catch{ "FAILED $name $_" } }
Step 'look' { & "$PSScriptRoot\look.ps1" }
# The person's own setting, not a policy: it can be changed as usual.
Step 'lock screen' {
  Add-Type -AssemblyName System.Runtime.WindowsRuntime
  $m=[WindowsRuntimeSystemExtensions].GetMethods()|? {$_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1}
  $f=($m|? {$_.IsGenericMethod -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'})[0].MakeGenericMethod([Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime]).Invoke($null,@([Windows.Storage.StorageFile]::GetFileFromPathAsync("$env:ProgramFiles\Strizh\lock.jpg"))); if(!$f.Wait(15000)){ throw 'file' }
  $t=($m|? {!$_.IsGenericMethod -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncAction'})[0].Invoke($null,@([Windows.System.UserProfile.LockScreen,Windows.System.UserProfile,ContentType=WindowsRuntime]::SetImageFileAsync($f.Result))); if(!$t.Wait(15000)){ throw 'set' }
  # Otherwise Windows shows its own pictures and advice there.
  $c='HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager'; foreach($v in 'RotatingLockScreenEnabled','RotatingLockScreenOverlayEnabled','SubscribedContent-338387Enabled'){ Set-ItemProperty $c $v 0 -Type DWord } }
Step 'animations' { & "$PSScriptRoot\animations.ps1" }
Step 'snips' {
  $d="$env:APPDATA\hypersnip"; New-Item -ItemType Directory -Force $d|Out-Null
  if(!(Test-Path "$d\settings.toml")){ [IO.File]::WriteAllText("$d\settings.toml","hotkey = `"PrintScreen`"`nstart_with_windows = true`n") }
  # A profile made while the Snipping Tool was there still sends its links to it, and Win+Shift+S answers with an error.
  if(!(Get-AppxPackage Microsoft.ScreenSketch)){ foreach($n in 'ms-screenclip','ms-screensketch'){ Remove-Item "HKCU:\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\$n","HKCU:\Software\Classes\$n" -Recurse -Force -EA 0 } }
  # Otherwise Windows gives the key to its own Snipping Tool.
  Set-ItemProperty 'HKCU:\Control Panel\Keyboard' PrintScreenKeyForSnippingEnabled 0 -Type DWord
  Set-ItemProperty $run HyperSnip "`"$env:ProgramFiles\HyperSnip\hypersnip.exe`" --resident"; Start-Process "$env:ProgramFiles\HyperSnip\hypersnip.exe" --resident }
Step 'files' {
  # Closed means closed. Otherwise it stays in the background, and Smooth cannot open the menu of its icon with "Exit" in it.
  $r="$env:APPDATA\rustyfiles"; New-Item -ItemType Directory -Force $r|Out-Null; if(!(Test-Path "$r\settings.toml")){ [IO.File]::WriteAllText("$r\settings.toml","run_in_background = false`nquick_setup_closed = true`ntips_off = true`n") }
  # Defender has taken some of its versions for a trojan. Then the file is gone and Explorer stays.
  if(!(Test-Path "$env:LOCALAPPDATA\rustyfiles") -and (Test-Path "$from\rustyfiles-setup.exe")){ $p=Start-Process "$from\rustyfiles-setup.exe" --silent -PassThru; if(!$p.WaitForExit(120000)){ throw 'no end after 2 minutes' } }; Get-Process rustyfiles -EA 0|Stop-Process -Force
  # Its add-on for cloud drives comes with the first cloud: tune-app\src\shop.rs.
  Remove-Item "$([Environment]::GetFolderPath('Desktop'))\rustyfiles.lnk" -EA 0
  $m=[Environment]::GetFolderPath('Programs'); if(Test-Path "$m\rustyfiles.lnk"){ Move-Item "$m\rustyfiles.lnk" "$m\Файлы.lnk" -Force }
  if(Test-Path "$m\Файлы.lnk"){ $l=(New-Object -ComObject WScript.Shell).CreateShortcut("$m\Файлы.lnk"); $l.IconLocation="$env:ProgramFiles\Strizh\icons\files.ico,0"; $l.Save() }
  # Folders, This PC and the bin open here and not in Explorer. The same values its own switch writes, so the switch in its settings can undo them.
  $x="$env:LOCALAPPDATA\rustyfiles\current\rustyfiles.exe"; $k='HKCU:\Software\Classes'
  if((Test-Path $x) -and !(Test-Path "$k\Folder\shell\open\command")){
    foreach($v in @('Folder\shell\open','%1'),@('Folder\shell\explore','%1'),@('CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}\shell\opennewwindow',''),@('CLSID\{645FF040-5081-101B-9F08-00AA002F954E}\shell\open','shell:RecycleBinFolder'),@('CLSID\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\shell\open','shell:MyComputerFolder')){
      $c="$k\$($v[0])\command"; New-Item -Force $c -Value $(if($v[1]){ "`"$x`" `"$($v[1])`"" }else{ "`"$x`"" })|Out-Null; New-ItemProperty $c DelegateExecute -Value '' -Force|Out-Null } } }
Step 'bar' {
  $sm="$env:LOCALAPPDATA\Programs\Smooth\smooth.exe"; $c="$env:LOCALAPPDATA\Smooth\config.toml"
  if(Test-Path $sm){ Start-Process $sm --quit -Wait; Start-Sleep 2 }else{ New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\Smooth"|Out-Null; Copy-Item "$PSScriptRoot\look\smooth.toml" $c -Force; Start-Process "$from\smooth.exe" --install; foreach($i in 1..30){ Start-Sleep 1; if(Test-Path $sm){ break } }; Start-Sleep 3; Start-Process $sm --quit -Wait; Start-Sleep 2 }
  # Smooth leaves this to its settings page. A task at the sign-in starts it earlier, but it waits for Windows' own taskbar anyway and its icons came out squeezed.
  Set-ItemProperty $run Smooth "`"$sm`""
  # Gives the Windows taskbar back if Smooth does not start.
  Set-ItemProperty $run StrizhGuard "`"$env:ProgramFiles\Tune\tune.exe`" --guard"
  $all=Get-StartApps; $id={ param($n,$a) ($all|? {($n -and $_.Name -eq $n) -or ($a -and $_.AppID -match $a)}|select -First 1).AppID }
  $files= & $id $null '^velopack\.rustyfiles$'; if(!$files){ $files= & $id $null '^Microsoft\.Windows\.Explorer$' }
  $pins=@((& $id 'Спросить'),$files,(& $id 'Microsoft Edge'),(& $id $null '^Strizh\.Catalog$'))|? {$_}
  $t=[IO.File]::ReadAllText($c); $t=[regex]::Replace($t,'(?ms)^pins = .*?\]\r?\n',''); $line='pins = ['+(($pins|%{"'$_'"}) -join ', ')+']'
  $more=@(@('WindowsNotepad_','notepad'),@('Microsoft\.Paint_','paint'),@('WindowsCamera_','camera'),@('ZuneMusic_','player'),@('^Microsoft\.Windows\.Explorer$','folder'),@('WindowsCalculator_','calculator'),@('SecHealthUI_','security'),@('AdministrativeTools$','tools'),@('\\osk\.exe$','keyboard'),@('\\magnify\.exe$','magnifier'),@('\\narrator\.exe$','narrator'),@('\\voiceaccess\.exe$','voice'),@('\\LiveCaptions\.exe$','captions')|%{ ,@((& $id $null $_[0]),$_[1]) })
  $i="$env:ProgramFiles\Strizh\icons"; $t=[regex]::Replace($t,'(?ms)^\[bar\.icons\]\r?\n.*?(?=^\[|\z)',''); $t=$t.TrimEnd()+"`n`n[bar.icons]`n"+(@(@($pins[0],'ask'),@($files,'files'),@('MSEdge','internet'),@((& $id $null 'WindowsStore'),'store'),@('Strizh.Catalog','catalog'))+$more|? {$_[0]}|%{ "'$($_[0])' = '$i\$($_[1]).ico'`n" })
  [IO.File]::WriteAllText($c,($t -replace '(?m)^\[bar\]\r?$',("[bar]`n"+$line.Replace('$','$$')))); Start-Process $sm; $line }
# What the person may want otherwise.
Step 'questions' { Start-Process "$env:ProgramFiles\Tune\tune.exe" --first }
Remove-Item "$mark\step" -EA 0
Stop-Transcript|Out-Null

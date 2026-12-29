# What a slow disk is busy with after the start, and how long each program takes to show a window: the first time and the second.
# Everything else on the disk of the VM has to be quiet meanwhile.
param([string]$Name='wl-new',[int]$Seconds=240,[int]$Step=15,[switch]$NoPrograms,[switch]$SignIn)
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
if((Get-VM $Name).State -ne 'Off'){ Invoke-Command -VMName $Name -Credential $cred { shutdown /s /t 0 }; while((Get-VM $Name).State -ne 'Off'){ Start-Sleep 2 } }
"others running: $((Get-VM|? { $_.State -ne 'Off' }|% Name) -join ', ')"; Start-VM $Name; $t0=Get-Date; $s=$null
while(!$s){ try{ $s=New-PSSession -VMName $Name -Credential $cred -EA Stop }catch{ Start-Sleep 2 }; if(((Get-Date)-$t0).TotalSeconds -gt 300){ throw 'no answer' } }; "answers after $([int]((Get-Date)-$t0).TotalSeconds) s"
Invoke-Command -Session $s -ArgumentList $Seconds,$Step { param($all,$step)
  $io={ $h=@{}; Get-CimInstance Win32_Process|%{ $h["$($_.ProcessId) $($_.Name)"]=@([double]$_.ReadTransferCount,[double]$_.WriteTransferCount) }; $h }
  $disk={ Get-CimInstance Win32_PerfRawData_PerfDisk_PhysicalDisk -Filter "Name='_Total'" }
  $up={ [int]((Get-Date)-(Get-CimInstance Win32_OperatingSystem).LastBootUpTime).TotalSeconds }
  $svc=@{}; Get-CimInstance Win32_Service|? ProcessId|%{ $svc[[string]$_.ProcessId]+=" $($_.Name)" }
  $a=& $io; $d=& $disk; "second $(& $up): read since the start $([int]($d.DiskReadBytesPersec/1MB)) MB, written $([int]($d.DiskWriteBytesPersec/1MB)) MB"
  'by then: '+(($a.GetEnumerator()|sort { $_.Value[0]+$_.Value[1] } -Desc|select -First 8|%{ "$($_.Key.Split(' ',2)[1])$($svc[$_.Key.Split(' ')[0]]) $([int](($_.Value[0]+$_.Value[1])/1MB))" }) -join '; ')
  while((& $up) -lt $all){ Start-Sleep $step; $b=& $io; $e=& $disk; $idle=100*($e.PercentIdleTime-$d.PercentIdleTime)/($e.Timestamp_Sys100NS-$d.Timestamp_Sys100NS)
    $top=$b.GetEnumerator()|%{ $o=$a[$_.Key]; [pscustomobject]@{ k=$_.Key; m=($_.Value[0]+$_.Value[1]-$(if($o){ $o[0]+$o[1] }else{ 0 }))/1MB } }|sort m -Desc|select -First 5|? m -gt 1
    "{0,4} s  busy {1,3}%  read {2,4} MB  written {3,4} MB  | {4}" -f (& $up),[int](100-$idle),[int](($e.DiskReadBytesPersec-$d.DiskReadBytesPersec)/1MB),[int](($e.DiskWriteBytesPersec-$d.DiskWriteBytesPersec)/1MB),(($top|%{ "$($_.k.Split(' ',2)[1])$($svc[$_.k.Split(' ')[0]]) $([int]$_.m)" }) -join '; ')
    $a=$b; $d=$e } }
if($NoPrograms){ return }
# A machine installed like a real one asks for the password.
if($SignIn){ & "$PSScriptRoot\hand.ps1" -Name $Name -Key 13|Out-Null; Start-Sleep 5; & "$PSScriptRoot\hand.ps1" -Name $Name -Password -Key 13|Out-Null; $t=Get-Date
  while(!(Invoke-Command -Session $s { [bool](Get-Process smooth -EA 0) }) -and ((Get-Date)-$t).TotalSeconds -lt 240){ Start-Sleep 2 }; "bar $([int]((Get-Date)-$t).TotalSeconds) s after the password"; Start-Sleep 60 }
Invoke-Command -Session $s { $u=(Get-CimInstance Win32_Process -Filter "Name='explorer.exe'"|select -First 1|%{ (Invoke-CimMethod $_ -MethodName GetOwner).User })
  Set-Content C:\Users\Public\open.ps1 -Encoding UTF8 -Value @'
$l=[Environment]::GetFolderPath('CommonPrograms'),[Environment]::GetFolderPath('Programs')|%{ Get-ChildItem $_ -Recurse -Filter *.lnk }; $w=New-Object -ComObject WScript.Shell; $out="$env:TEMP\open.txt"; Set-Content $out "start"
$all=$l|%{ $x=$w.CreateShortcut($_.FullName); [pscustomobject]@{ n=$_.BaseName; p=$x.TargetPath; a=$x.Arguments } }|? { $_.p -match 'ask\.exe|rustyfiles|hypertask|sumatra|viewrs|tune\.exe|music' }
Add-Content $out ("found: "+(($all|%{ "$($_.n)=$(Split-Path $_.p -Leaf) $($_.a)" }) -join '; '))
foreach($x in $all+@([pscustomobject]@{n='Notepad';p='notepad.exe';a=''})){ $r=@(); foreach($i in 1,2){ $had=(Get-Process|? MainWindowHandle -ne 0).Id; $c=[Diagnostics.Stopwatch]::StartNew(); $k=@{FilePath=$x.p}; if($x.a){ $k.ArgumentList=$x.a }; try{ Start-Process @k }catch{ $r+='error'; continue }
  $new=$null; while(!$new -and $c.Elapsed.TotalSeconds -lt 40){ Start-Sleep -Milliseconds 40; $new=Get-Process|? { $_.MainWindowHandle -ne 0 -and $had -notcontains $_.Id } }; $r+=$(if($new){ [int]$c.ElapsedMilliseconds }else{ 'none' }); Start-Sleep 2; $new|Stop-Process -Force -EA 0; Start-Sleep 2 }
  Add-Content $out "$($x.n): $($r[0]) then $($r[1]) ms" }; Add-Content $out 'end'
'@
  Register-ScheduledTask oo -Force -Action (New-ScheduledTaskAction -Execute powershell.exe -Argument '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File C:\Users\Public\open.ps1') -Principal (New-ScheduledTaskPrincipal -UserId $u -LogonType Interactive)|Out-Null; $f="C:\Users\$u\AppData\Local\Temp\open.txt"; Remove-Item $f -EA 0; Start-ScheduledTask oo
  foreach($i in 1..150){ Start-Sleep 2; if((Test-Path $f) -and (Get-Content $f -Tail 1) -eq 'end'){ break } }; Get-Content $f -Encoding Default; Unregister-ScheduledTask oo -Confirm:$false; Remove-Item C:\Users\Public\open.ps1 }

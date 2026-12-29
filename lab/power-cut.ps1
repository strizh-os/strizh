# Takes the power away in the middle of an update, at several moments, and looks whether the computer still works and «Починить» finishes it.
# An update newer than what is there must be offered already: update-test.ps1 offer. The VM comes back to where it was after each.
# -Turning: the seconds count from the moment the folders are turned and the programs are put in place.
param([int[]]$After=(5,10,14,18),[switch]$Turning,[string]$Name='wl-offline')
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8; $ErrorActionPreference='Continue'
$state={ $b='C:\Program Files\Strizh'; $s="$b\setup"; $bad=@(Get-Content "$s\files.txt" -EA 0|?{ $_ -match '^([0-9a-f]{64})  (.+)$' }|?{ $h=$Matches[1]; $f=$Matches[2]; $f -ne 'programs\rustyfiles-setup.exe' -and (Get-FileHash "$s\$f" -EA 0).Hash -ne $h }).Count
 $p=@('Tune\tune','Ask\ask','Music\music','ViewRS\viewrs','HyperSnip\hypersnip'|?{ (Get-Item "C:\Program Files\$_.exe" -EA 0).Length -gt 100000 }).Count
 "setup $((Get-Content "$s\version.txt" -EA 0) -replace '\x00','') back $((Get-Content "$b\back\version.txt" -EA 0) -replace '\x00',''), listed $(@(Get-Content "$s\files.txt" -EA 0).Count), damaged $bad, unfinished $(Test-Path "$b\unfinished"), programs $p of 5, bar $(@(Get-Process smooth -EA 0).Count); $((Get-ChildItem $b -Directory|select -Expand Name) -join ' ')" }
function Up { $t=(Get-Date).AddMinutes(8); while((Get-Date) -lt $t){ Start-Sleep 5; try{ if(In-Vm $Name { @(Get-Process explorer -EA 0).Count } 20){ Start-Sleep 45; return } }catch{} }; 'did not start' }
Checkpoint-VM $Name -SnapshotName 'power cut'
foreach($d in $After){ "=== cut after $d s"
 In-Vm $Name { Register-ScheduledTask cut -Action (New-ScheduledTaskAction -Execute 'C:\Program Files\Tune\tune.exe' -Argument '--update') -User SYSTEM -RunLevel Highest -Force|Out-Null; Start-ScheduledTask cut }
 if($Turning){ "turning: $(In-Vm $Name { $t=(Get-Date).AddMinutes(3); while(!(Test-Path 'C:\Program Files\Strizh\unfinished') -and (Get-Date) -lt $t){ Start-Sleep -Milliseconds 50 }; Test-Path 'C:\Program Files\Strizh\unfinished' } 200)" }
 Start-Sleep $d; Stop-VM $Name -TurnOff -Force; Start-VM $Name; Up
 try{ "started: $(In-Vm $Name $state 200)"
  "repair: $(In-Vm $Name { $p=Start-Process 'C:\Program Files\Tune\tune.exe' '--repair' -Wait -PassThru -EA 0; "exit $($p.ExitCode)" } 400)"; "then: $(In-Vm $Name $state 200)" }catch{ "FAILED: $_" }
 Restore-VMSnapshot -VMName $Name -Name 'power cut' -Confirm:$false; if((Get-VM $Name).State -ne 'Running'){ Start-VM $Name }; Up }
Remove-VMSnapshot -VMName $Name -Name 'power cut'; 'done'

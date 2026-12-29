# Answers the first start's questions in a test VM without a network: user "lab" with the lab password.
param([string]$Name='wl-offline')
$h="$PSScriptRoot\hand.ps1"
& $h -Name $Name -X 706 -Y 658; Start-Sleep 12
& $h -Name $Name -X 700 -Y 311 -Text lab; Start-Sleep 1; & $h -Name $Name -X 866 -Y 657; Start-Sleep 7
& $h -Name $Name -X 700 -Y 311 -Password -Key 13; Start-Sleep 7
& $h -Name $Name -X 700 -Y 262 -Password -Key 13; Start-Sleep 8
foreach($i in 1..3){ & $h -Name $Name -X 690 -Y 331; Start-Sleep 1; & $h -Name $Name -Key 40-13; & $h -Name $Name -X 690 -Y 387 -Text a; Start-Sleep 1; & $h -Name $Name -Key 13; Start-Sleep 5 }

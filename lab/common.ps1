$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'
$Lab='K:\win-lab'
$cred=[pscredential]::new('lab',(ConvertTo-SecureString (Get-Content "$Lab\password.txt").Trim() -AsPlainText -Force))
function Log($m){ "$(Get-Date -f HH:mm:ss) $m"|Tee-Object -Append "$Lab\run.log" }
# PowerShell Direct can hang while Windows is still setting up, so every call has a time limit.
function In-Vm($Name,[scriptblock]$Do,[int]$Limit=60){
  $j=Invoke-Command -VMName $Name -Credential $cred -ScriptBlock $Do -AsJob
  try{ if(!(Wait-Job $j -Timeout $Limit)){ throw "timeout $Name" }; Receive-Job $j -EA Stop }finally{ Remove-Job $j -Force }
}
function Wait-Desktop($Name,[int]$Minutes){
  $until=(Get-Date).AddMinutes($Minutes)
  while((Get-Date) -lt $until){
    try{ $s=In-Vm $Name { $b=(Get-CimInstance Win32_OperatingSystem).LastBootUpTime
      $x=Get-Process explorer -EA 0|? SessionId -gt 0|sort StartTime|select -First 1
      if($x -and !(Get-Process CloudExperienceHostBroker,WWAHost,FirstLogonAnim -EA 0|? SessionId -gt 0)){ ($x.StartTime-$b).TotalSeconds } } 30; if($s){ return $s } }catch{}
    Start-Sleep 5 }
  throw "$Name has no desktop after $Minutes min"
}
function Off($Name){ if((Get-VM $Name).State -ne 'Off'){ Stop-VM $Name -Force } }

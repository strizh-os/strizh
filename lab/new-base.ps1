# Builds base.vhdx from the official ISO: no installer clicks, no changes to the image itself.
param([string]$Lab='K:\win-lab',[string]$Iso="$Lab\iso\win11-ru.iso",[string]$Edition='Windows 11 Pro',[string]$Vhd="$Lab\base.vhdx")
$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'
if(Test-Path $vhd){ throw "$vhd already exists" }
if(!(Test-Path "$Lab\password.txt")){ -join((48..57)+(65..90)+(97..122)|Get-Random -Count 20|%{[char]$_})|Set-Content "$Lab\password.txt" }
$pw=(Get-Content "$Lab\password.txt").Trim()
$ok=$false
try{
  $cd=(Mount-DiskImage $Iso -PassThru|Get-Volume).DriveLetter
  $sig=Get-AuthenticodeSignature "${cd}:\setup.exe"; "setup.exe: $($sig.Status) $($sig.SignerCertificate.Subject)"
  if($sig.Status -ne 'Valid'){ throw 'setup.exe is not signed' }
  $wim=Get-ChildItem "${cd}:\sources\install.*"|?{$_.Extension -in '.wim','.esd'}|select -First 1
  $img=Get-WindowsImage -ImagePath $wim.FullName; $img|%{"$($_.ImageIndex) $($_.ImageName)"}
  $idx=($img|?{$_.ImageName -eq $Edition}).ImageIndex; if(!$idx){ throw "no edition $Edition" }
  New-VHD -Path $vhd -SizeBytes 64GB -Dynamic|Out-Null
  $n=(Mount-VHD $vhd -PassThru|Get-Disk).Number
  Initialize-Disk $n -PartitionStyle GPT
  # Windows gives no letter to an EFI partition, so it becomes one only after bcdboot.
  $efi=New-Partition -DiskNumber $n -Size 260MB -AssignDriveLetter
  Format-Volume -Partition $efi -FileSystem FAT32 -Confirm:$false|Out-Null
  $os=New-Partition -DiskNumber $n -UseMaximumSize -AssignDriveLetter
  Format-Volume -Partition $os -FileSystem NTFS -NewFileSystemLabel Windows -Confirm:$false|Out-Null
  $w="$($os.DriveLetter):"; $e="$($efi.DriveLetter):"
  Expand-WindowsImage -ImagePath $wim.FullName -Index $idx -ApplyPath "$w\"|Out-Null
  $out=bcdboot "$w\Windows" /s $e /f UEFI; if($LASTEXITCODE){ throw "bcdboot $w $e $out" }
  Set-Partition -DiskNumber $n -PartitionNumber $efi.PartitionNumber -GptType '{c12a7328-f81f-11d2-ba4b-00a0c93ec93b}'
  New-Item -ItemType Directory -Force "$w\Windows\Panther"|Out-Null
  $xml=(Get-Content "$PSScriptRoot\unattend.xml" -Raw).Replace('@@PASSWORD@@',$pw)
  [IO.File]::WriteAllText("$w\Windows\Panther\unattend.xml",$xml)
  # Updates would run at random moments and spoil the numbers, so the lab (not the product) pauses them.
  reg load HKLM\LAB "$w\Windows\System32\config\SOFTWARE"|Out-Null
  reg add HKLM\LAB\Policies\Microsoft\Windows\WindowsUpdate\AU /v NoAutoUpdate /t REG_DWORD /d 1 /f|Out-Null
  reg unload HKLM\LAB|Out-Null
  $ok=$true
}finally{
  Dismount-VHD $vhd -EA SilentlyContinue; Dismount-DiskImage $Iso|Out-Null
  if(!$ok){ Remove-Item $vhd -EA SilentlyContinue }
}
"base ready: $([math]::Round((Get-Item $vhd).Length/1GB,1)) GB"

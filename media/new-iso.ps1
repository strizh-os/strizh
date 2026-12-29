# Official ISO + our files = installer. Microsoft's files are copied as they are.
# -LabPassword: for the empty disk of a virtual machine only: erases it and creates a user without asking.
# -AskUser with it: still erases the disk, but the first start asks its questions as it will on a real computer.
param([Parameter(Mandatory)][string]$Source,[Parameter(Mandatory)][string]$Out,[string]$Setup="$PSScriptRoot\..\setup",[string]$LabPassword,[switch]$AskUser)
$ErrorActionPreference='Stop'
Add-Type -TypeDefinition @'
using System; using System.IO; using System.Runtime.InteropServices.ComTypes;
public static class IsoOut { public static void Save(object o,string path){ var s=(IStream)o; System.Runtime.InteropServices.ComTypes.STATSTG st; s.Stat(out st,1);
 var b=new byte[4<<20]; long left=st.cbSize; var n=System.Runtime.InteropServices.Marshal.AllocHGlobal(4);
 using(var f=File.Create(path)) while(left>0){ s.Read(b,b.Length,n); int r=System.Runtime.InteropServices.Marshal.ReadInt32(n); if(r==0) throw new IOException("short image"); f.Write(b,0,r); left-=r; } } }
'@
# A folder of its own, so that nothing of the person's is ever in it. In the temporary one: its name has no brackets.
$work=Join-Path ([IO.Path]::GetTempPath()) ('strizh-'+[guid]::NewGuid().ToString('N'))
$to=New-Item -ItemType Directory "$work\sources\`$OEM`$\`$`$\Setup\light"
Get-ChildItem -LiteralPath $Setup -Force|%{ Copy-Item -LiteralPath $_.FullName $to.FullName -Recurse }
$xml=Get-Content "$PSScriptRoot\autounattend.xml" -Raw -Encoding UTF8
if($LabPassword){
  $xml=$xml.Replace('<!--LAB-DISK-->','<DiskConfiguration><Disk wcm:action="add"><DiskID>0</DiskID><WillWipeDisk>true</WillWipeDisk><CreatePartitions><CreatePartition wcm:action="add"><Order>1</Order><Type>EFI</Type><Size>260</Size></CreatePartition><CreatePartition wcm:action="add"><Order>2</Order><Type>MSR</Type><Size>16</Size></CreatePartition><CreatePartition wcm:action="add"><Order>3</Order><Type>Primary</Type><Extend>true</Extend></CreatePartition></CreatePartitions><ModifyPartitions><ModifyPartition wcm:action="add"><Order>1</Order><PartitionID>1</PartitionID><Format>FAT32</Format></ModifyPartition><ModifyPartition wcm:action="add"><Order>2</Order><PartitionID>3</PartitionID><Format>NTFS</Format></ModifyPartition></ModifyPartitions></Disk></DiskConfiguration><ImageInstall><OSImage><InstallFrom><MetaData wcm:action="add"><Key>/IMAGE/NAME</Key><Value>Windows 11 Pro</Value></MetaData></InstallFrom><InstallTo><DiskID>0</DiskID><PartitionID>3</PartitionID></InstallTo></OSImage></ImageInstall>')
  if(!$AskUser){
  $xml=$xml.Replace('<!--LAB-OOBE-->','<HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>')
  $p="<Password><Value>$LabPassword</Value><PlainText>true</PlainText></Password>"
  $xml=$xml.Replace('<!--LAB-USER-->',"<UserAccounts><LocalAccounts><LocalAccount wcm:action=`"add`"><Name>lab</Name><Group>Administrators</Group>$p</LocalAccount></LocalAccounts></UserAccounts><AutoLogon><Enabled>true</Enabled><Username>lab</Username><LogonCount>999</LogonCount>$p</AutoLogon>")
  }
}
[void][xml]$xml; [void](New-Item -ItemType Directory "$work\root"); [IO.File]::WriteAllText("$work\root\autounattend.xml",$xml,[Text.UTF8Encoding]::new($false))
try{
  $cd=(Mount-DiskImage -ImagePath $Source -PassThru|Get-Volume).DriveLetter+':'
  $sign=Get-AuthenticodeSignature "$cd\setup.exe"; if($sign.Status -ne 'Valid' -or $sign.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation'){ throw 'the source is not signed by Microsoft' }
  if(!(Test-Path "$cd\efi\boot\bootx64.efi")){ throw 'the source is not for x64' }
  if((Get-Content "$cd\sources\lang.ini" -Raw) -notmatch 'ru-ru'){ throw 'the source is not in Russian' }
  $boot=New-Object -ComObject ADODB.Stream; $boot.Type=1; $boot.Open(); $boot.LoadFromFile("$cd\efi\microsoft\boot\$(if($LabPassword){'efisys_noprompt.bin'}else{'efisys.bin'})")
  $opt=New-Object -ComObject IMAPI2FS.BootOptions; $opt.AssignBootImage($boot); $opt.PlatformId=0xEF; $opt.Emulation=0
  $fs=New-Object -ComObject IMAPI2FS.MsftFileSystemImage; $fs.FileSystemsToCreate=4; $fs.UDFRevision=0x102; $fs.FreeMediaBlocks=0; $fs.VolumeName=$(if($LabPassword){'LAB-ERASES-DISK'}else{'STRIZH'})
  $fs.BootImageOptions=$opt; $fs.Root.AddTree("$cd\",$false); $fs.Root.AddTree("$work\root",$false)
  # Root.AddTree refuses a folder that is already there, so ours goes inside Microsoft's.
  $fs.Root.Item('sources').AddTree("$work\sources",$false)
  [IsoOut]::Save($fs.CreateResultImage().ImageStream,$Out)
}finally{ Dismount-DiskImage -ImagePath $Source|Out-Null; Remove-Item -LiteralPath $work -Recurse -Force -EA 0 }
"$Out $([math]::Round((Get-Item -LiteralPath $Out).Length/1GB,2)) GB"

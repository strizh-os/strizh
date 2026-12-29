# Colours, wallpaper and icons of the person signed in now: ours, or with -Off those of Windows. Light or dark stays as it is when going back.
param([switch]$Off)
$ErrorActionPreference='Stop'
if($Off){ $shades='99EBFF','4CC2FF','0091F8','0078D4','0067C0','003E92','001A68','F7630C'; $main='0078D4'; $deep='0067C0' }
# Coral of the sunset, from light to dark.
else{ $shades='FFD9CC','FFBBA3','FFA184','F07F5E','D9654A','A84A36','7A3427','4A2D66'; $main='F07F5E'; $deep='D9654A' }
$p='HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
if(!$Off){ Set-ItemProperty $p AppsUseLightTheme 0; Set-ItemProperty $p SystemUsesLightTheme 0; Set-ItemProperty $p EnableTransparency 1 }
# Windows keeps the shades as R G B 0, and single colours turned round.
function Parts($h){ 0..2|%{ [Convert]::ToByte($h.Substring($_*2,2),16) } }
function Number($r,$g,$b,$a){ [BitConverter]::ToInt32([byte[]]($r,$g,$b,$a),0) }
$m=Parts $main; $d=Parts $deep; $abgr=Number $m[0] $m[1] $m[2] 0xFF; $argb=Number $m[2] $m[1] $m[0] 0xC4
$a='HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent'; New-Item $a -Force|Out-Null; Set-ItemProperty $a AccentPalette ([byte[]]($shades|%{ Parts $_; 0 })) -Type Binary
Set-ItemProperty $a AccentColorMenu $abgr -Type DWord; Set-ItemProperty $a StartColorMenu (Number $d[0] $d[1] $d[2] 0xFF) -Type DWord
$w='HKCU:\Software\Microsoft\Windows\DWM'; Set-ItemProperty $w AccentColor $abgr -Type DWord; Set-ItemProperty $w ColorizationColor $argb -Type DWord; Set-ItemProperty $w ColorizationAfterglow $argb -Type DWord
Set-ItemProperty 'HKCU:\Control Panel\Desktop' AutoColorization 0 -Type DWord
# The icons say to the settings page which look is on.
$i="$env:ProgramFiles\Strizh\icons"; $c='HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\CLSID'; $bin="$c\{645FF040-5081-101B-9F08-00AA002F954E}\DefaultIcon"; $pc="$c\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\DefaultIcon"
if($Off){ Remove-Item $bin,$pc -Recurse -Force -EA 0 }else{
  New-Item $bin -Force|Out-Null; Set-ItemProperty $bin '(default)' "$i\bin.ico,0"; Set-ItemProperty $bin Empty "$i\bin.ico,0"; Set-ItemProperty $bin Full "$i\bin-full.ico,0"
  New-Item $pc -Force|Out-Null; Set-ItemProperty $pc '(default)' "$i\computer.ico,0" }
Add-Type 'using System;using System.Runtime.InteropServices; public class Look{[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern bool SystemParametersInfo(int a,int b,string c,int d);[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern IntPtr SendMessageTimeout(IntPtr h,uint m,IntPtr w,string l,uint f,uint t,out IntPtr r);[DllImport("shell32.dll")]public static extern void SHChangeNotify(int e,uint f,IntPtr a,IntPtr b);}'
$ours="$env:ProgramFiles\Strizh\desktop.jpg"
# A picture of the person's own is not ours to take away.
$now=(Get-ItemProperty 'HKCU:\Control Panel\Desktop').WallPaper
if(!$Off -or $now -eq $ours){ $f=if(!$Off){ $ours }elseif((Get-ItemProperty $p).AppsUseLightTheme){ "$env:SystemRoot\Web\Wallpaper\Windows\img0.jpg" }else{ "$env:SystemRoot\Web\Wallpaper\Windows\img19.jpg" }
  if(![Look]::SystemParametersInfo(20,0,$f,3)){ throw 'wallpaper' } }
$r=[IntPtr]::Zero; [void][Look]::SendMessageTimeout([IntPtr]0xffff,0x1A,[IntPtr]::Zero,'ImmersiveColorSet',2,2000,[ref]$r)
[Look]::SHChangeNotify(0x08000000,0,[IntPtr]::Zero,[IntPtr]::Zero)

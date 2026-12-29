# Changes the resolution inside a running VM: resolution.ps1 1366 768
param([int]$W=1920,[int]$H=1080,[string]$Name='wl-install')
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
$v=Get-VMVideo $Name
if($v.ResolutionType -ne 'Maximum' -or $v.HorizontalResolution -lt 1920){ Off $Name; Set-VMVideo $Name -ResolutionType Maximum -HorizontalResolution 1920 -VerticalResolution 1080; Start-VM $Name; "desktop $(Wait-Desktop $Name 5)" ; Start-Sleep 12 }
$code=@"
Add-Type 'using System;using System.Runtime.InteropServices; public class D{[StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]public struct M{[MarshalAs(UnmanagedType.ByValTStr,SizeConst=32)]public string n;public short sv,dv,size,ex;public int f;public int x,y,o,fo;public short c,du,yr,tt,co;[MarshalAs(UnmanagedType.ByValTStr,SizeConst=32)]public string fn;public short lp;public int bpp,w,h,fl,fr,i1,i2,i3,i4,i5,i6,i7,i8;}
[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern int ChangeDisplaySettingsW(ref M m,int f);
public static int Set(int w,int h){var m=new M();m.size=(short)Marshal.SizeOf(typeof(M));m.w=w;m.h=h;m.f=0x180000;return ChangeDisplaySettingsW(ref m,1);}}'
[D]::Set($W,$H) | Set-Content C:\light-look\res.txt
"@
$j=Invoke-Command -VMName $Name -Credential $cred -AsJob -ArgumentList $code { param($c) $c|Set-Content C:\light-look\res.ps1; Remove-Item C:\light-look\res.txt -EA 0
 Register-ScheduledTask res -Action (New-ScheduledTaskAction -Execute powershell.exe -Argument '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File C:\light-look\res.ps1') -Principal (New-ScheduledTaskPrincipal -UserId lab -LogonType Interactive) -Force|Out-Null
 Start-ScheduledTask res; 1..12|%{ if(!(Test-Path C:\light-look\res.txt)){ Start-Sleep 1 } }; "set $(Get-Content C:\light-look\res.txt -EA 0)"; Unregister-ScheduledTask res -Confirm:$false }
[void](Wait-Job $j -Timeout 40); Receive-Job $j

# One switch for all movement: Windows, Smooth and "Ask" follow it at once. Runs in the user's own session.
param([switch]$Off)
Add-Type 'using System;using System.Runtime.InteropServices;public class Spi{[StructLayout(LayoutKind.Sequential)]public struct A{public int size,min;}
[DllImport("user32.dll",EntryPoint="SystemParametersInfoW")]public static extern bool Set(uint a,uint b,IntPtr c,uint f);[DllImport("user32.dll",EntryPoint="SystemParametersInfoW")]public static extern bool SetA(uint a,uint b,ref A c,uint f);}'
$on=[int](!$Off)
# Inside windows (the one programs ask about), menus, lists, tooltips, selection.
foreach($a in 0x1043,0x1003,0x1005,0x1007,0x1015,0x1017){ [void][Spi]::Set($a,0,[IntPtr]$on,3) }
$i=New-Object Spi+A; $i.size=8; $i.min=$on; [void][Spi]::SetA(0x49,8,[ref]$i,3)
Set-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced TaskbarAnimations $on

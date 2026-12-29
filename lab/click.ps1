# Real mouse clicks in the VM and what they do to "Ask".
param([string]$Name='wl-install',[int]$X=1093,[int]$Y=1048)
. "$PSScriptRoot\common.ps1"; [Console]::OutputEncoding=[Text.Encoding]::UTF8
$m=(Get-WmiObject -Namespace root\virtualization\v2 Msvm_ComputerSystem -Filter "ElementName='$Name'").GetRelated('Msvm_SyntheticMouse')|select -First 1
function Click($x,$y){ [void]$m.SetAbsolutePosition($x,$y); Start-Sleep -Milliseconds 300; "click $x,$y ret=$($m.ClickButton(1).ReturnValue)" }
$see={ Add-Type 'using System;using System.Runtime.InteropServices; public class V{[DllImport("user32.dll")]public static extern bool IsWindowVisible(IntPtr h);}'; "ask running=$(@(Get-Process ask -EA 0).Count)" }
Click $X $Y; Start-Sleep 8; In-Vm $Name $see

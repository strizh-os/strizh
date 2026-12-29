# The screen of a VM as raw BGR565, 1024x768: works before there is any Windows in it.
param([string]$Name='wl-offline',[int]$W=1024,[int]$H=768)
$ns='root\virtualization\v2'; $vm=Get-WmiObject -Namespace $ns Msvm_ComputerSystem -Filter "ElementName='$Name'"
$set=$vm.GetRelated('Msvm_VirtualSystemSettingData')|? VirtualSystemType -eq 'Microsoft:Hyper-V:System:Realized'
$r=(Get-WmiObject -Namespace $ns Msvm_VirtualSystemManagementService).GetVirtualSystemThumbnailImage($set.__PATH,$W,$H)
[IO.File]::WriteAllBytes("K:\win-lab\$Name.raw",[byte[]]$r.ImageData); "$Name up $((Get-VM $Name).Uptime) cpu $((Get-VM $Name).CPUUsage)% disk $([math]::Round((Get-Item K:\win-lab\$Name.vhdx).Length/1GB,1)) GB"

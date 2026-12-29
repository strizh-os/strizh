# win-light: official Windows 11 -> light Windows 11 for a 4 GB PC.
# Windows Update, Defender, Store, Edge/WebView2, printing and recovery are left alone on purpose.
# -Machine: during Setup, for every user there will be. Without it: for the one signed in now.
param([string]$Debloat="$PSScriptRoot\Win11Debloat",[switch]$Machine)
# Modules only of Windows itself: this runs as administrator, and other places are open to whoever is not.
$env:PSModulePath="$PSHOME\Modules"
$ErrorActionPreference='Stop'
$extra='Microsoft.OutlookForWindows','Microsoft.GamingApp','Microsoft.Xbox.TCUI','Microsoft.XboxGamingOverlay',
 'Microsoft.XboxIdentityProvider','Microsoft.XboxSpeechToTextOverlay','Microsoft.YourPhone','MicrosoftWindows.CrossDevice',
 'Microsoft.BingSearch','Microsoft.StartExperiencesApp','Microsoft.WidgetsPlatformRuntime','MicrosoftWindows.Client.WebExperience','Microsoft.M365Companions','Microsoft.GetHelp'
# Win11Debloat needs winget for OneDrive and skips every later app when it is missing, so OneDrive goes first and on its own.
$one="$env:SystemRoot\System32\OneDriveSetup.exe","$env:SystemRoot\SysWOW64\OneDriveSetup.exe"|? {Test-Path $_}|select -First 1
if($Machine){
  # A new user gets OneDrive from this one line in the default profile.
  reg load HKU\LightDefault "$env:SystemDrive\Users\Default\NTUSER.DAT"|Out-Null
  reg delete HKU\LightDefault\Software\Microsoft\Windows\CurrentVersion\Run /v OneDriveSetup /f 2>$null|Out-Null
  reg unload HKU\LightDefault|Out-Null
}elseif($one){ Get-Process OneDrive -EA 0|Stop-Process -Force; Start-Process $one /uninstall -Wait }
$default=(Get-Content "$Debloat\Config\Apps.json" -Raw -Encoding UTF8|ConvertFrom-Json).Apps|? SelectedByDefault|%{$_.AppId}
$opt=@{Silent=$true;RemoveApps=$true;AppRemovalTarget='AllUsers';SkipRegistryBackup=$true;Apps=(@($default)+$extra) -join ','}
'DisableTelemetry','DisableSuggestions','DisableEdgeAds','DisableEdgeAI','DisableLockscreenTips','DisableDesktopSpotlight','DisableBing',
'DisableStoreSearchSuggestions','DisableCopilot','DisableRecall','DisableAISvcAutoStart','DisablePaintAI','DisableNotepadAI','DisableWidgets','HideChat',
'DisableSettings365Ads','DisableDVR','DisableGameBarIntegration','DisableDeliveryOptimization','DisableStartPhoneLink','DisableStartRecommended',
'DisableTransparency','DisableDeviceAutoAppDownload','ShowKnownFileExt','ExplorerToThisPC','PreventUpdateAutoReboot'|%{$opt[$_]=$true}
# Its Start has pins of programs that are not there: a click would bring them from the Store.
if($Machine){ $opt.Sysprep=$true; $opt.ClearStartAllUsers=$true }
& "$Debloat\Win11Debloat.ps1" @opt
# In Russia Windows itself brings this one as soon as there is a network, all its switches for advertised apps being off.
# The mark says "removed by the administrator". The person can still install it from the Store.
$ad='A025C540.Yandex.Music_vfvw9svesycw6'; Get-AppxPackage -AllUsers ($ad -split '_')[0]|Remove-AppxPackage -AllUsers -EA 0
New-Item "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Deprovisioned\$ad" -Force|Out-Null
# Ours took over (.claude/decisions/008-replaced.md): HyperSnip the screenshots, together with the links that called this one (programs.ps1), and ViewRS the pictures. The Store can bring both back.
foreach($gone in 'Microsoft.ScreenSketch_8wekyb3d8bbwe','Microsoft.Windows.Photos_8wekyb3d8bbwe'){ $name=($gone -split '_')[0]
  Get-AppxProvisionedPackage -Online|? DisplayName -eq $name|Remove-AppxProvisionedPackage -Online -EA 0|Out-Null; Get-AppxPackage -AllUsers $name|Remove-AppxPackage -AllUsers -EA 0
  New-Item "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Deprovisioned\$gone" -Force|Out-Null }

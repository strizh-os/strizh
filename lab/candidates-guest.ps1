Add-Type -AssemblyName System.Drawing,System.Windows.Forms
Add-Type 'using System;using System.Text;using System.Runtime.InteropServices;public class W{public delegate bool P(IntPtr h,IntPtr l);[DllImport("user32.dll")]public static extern bool EnumWindows(P p,IntPtr l);[DllImport("user32.dll")]public static extern bool IsWindowVisible(IntPtr h);[DllImport("user32.dll")]public static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);[DllImport("user32.dll")]public static extern bool GetWindowRect(IntPtr h,out R r);public struct R{public int l,t,r,b;}
public static string All(){var s=new StringBuilder();EnumWindows((h,l)=>{R r;uint p;if(IsWindowVisible(h)&&GetWindowRect(h,out r)&&r.r-r.l>200&&r.b-r.t>120){GetWindowThreadProcessId(h,out p);s.Append(p+" ");}return true;},IntPtr.Zero);return s.ToString();}}'
$o='C:\cand\out'; New-Item -ItemType Directory -Force $o|Out-Null; $res="$o\result.txt"; '' |Set-Content $res -Encoding UTF8
# Something to open: a 24 Mpx photo and a PDF.
$b=New-Object Drawing.Bitmap 6000,4000; $g=[Drawing.Graphics]::FromImage($b); $r=New-Object Random 1
1..1500|%{ $c=[Drawing.Color]::FromArgb($r.Next(256),$r.Next(256),$r.Next(256)); $g.FillEllipse((New-Object Drawing.SolidBrush $c),$r.Next(6000),$r.Next(4000),$r.Next(600),$r.Next(600)) }
$b.Save('C:\cand\photo.jpg',[Drawing.Imaging.ImageFormat]::Jpeg); $g.Dispose(); $b.Dispose()
function Find($n,$like){ (Get-ChildItem "C:\cand\$n" -Recurse -Filter $like|Sort-Object Length -Descending|select -First 1).FullName }
$tests=@(
 @{n='hypersnip';e=(Find hypersnip hypersnip.exe);a='--snip'}, @{n='hypertask';e=(Find hypertask hypertask.exe)},
 @{n='greenshot';e=(Find greenshot Greenshot.exe);tray=1}, @{n='snowshot';e=(Find snowshot snow*shot*.exe)}, @{n='tinycorder';e=(Find tinycorder *.exe)},
 @{n='rustyfiles';e=(Find rustyfiles rustyfiles*.exe)}, @{n='win-explorer';e='explorer.exe';a='C:\Windows';delta=1},
 @{n='argus';e=(Find argus *.exe)}, @{n='rustwtm';e=(Find rustwtm rustwtm.exe)}, @{n='win-taskmgr';e='taskmgr.exe';p='Taskmgr'},
 @{n='quickview';e=(Find quickview *.exe);a='C:\cand\photo.jpg'}, @{n='viewrs';e=(Find viewrs *.exe);a='C:\cand\photo.jpg'}, @{n='imageglass';e=(Find imageglass ImageGlass.exe);a='C:\cand\photo.jpg'}, @{n='win-photos';e='C:\cand\photo.jpg';p='Photos|PhotosApp|PhotosService'},
 @{n='kitab';e=(Find kitab *.exe);a='C:\cand\test.pdf'}, @{n='sumatra';e=(Find sumatra *.exe);a='C:\cand\test.pdf'}, @{n='win-edge-pdf';e='C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe';a='C:\cand\test.pdf';p='msedge'},
 @{n='kensaku';e=(Find kensaku kensaku*.exe)}, @{n='win-snip';e='SnippingTool.exe';p='SnippingTool'})
$only=(Get-Content C:\cand\only.txt -EA 0) -split ','|? {$_}; if($only){ $tests=$tests|? {$_.n -in $only} }
function Mem($ids){ $s=0; Get-CimInstance Win32_PerfRawData_PerfProc_Process|? {$_.IDProcess -in $ids}|%{ $s+=$_.WorkingSetPrivate }; [int]($s/1MB) }
foreach($t in $tests){
 if(!$t.e){ "$($t.n) no exe"|Add-Content $res -Encoding UTF8; continue }
 $line=$t.n; $before=@(Get-Process|%{$_.Id})
 if($t.delta){ $m0=Mem (Get-Process explorer).Id }
 foreach($round in 'cold','warm'){
  $seen=[W]::All().Split(' '); $w=[Diagnostics.Stopwatch]::StartNew(); $ms='-'
  try{ if($t.a){ Start-Process $t.e -ArgumentList $t.a -WorkingDirectory C:\cand }else{ Start-Process $t.e } }catch{ $line+=" ERR $($_.Exception.Message)"; break }
  while($w.ElapsedMilliseconds -lt 12000){ $new=[W]::All().Split(' ')|? {$_}; if((Compare-Object @($seen|? {$_}) @($new)|? SideIndicator -eq '=>')){ $ms=$w.ElapsedMilliseconds; break }; Start-Sleep -Milliseconds 25 }
  Start-Sleep 7; $ids=@(Get-Process|? {$_.Id -notin $before -and $_.Name -notmatch 'svchost|dllhost|WmiPrvSE|backgroundTask|conhost|RuntimeBroker|smartscreen|MpCmd|SearchProtocol|SearchFilter|audiodg|consent|CompPkg|TrustedInstaller|TiWorker'}|%{$_.Id})
  $c0=(Get-Process -Id $ids -EA 0|measure CPU -Sum).Sum; Start-Sleep 3; $c1=(Get-Process -Id $ids -EA 0|measure CPU -Sum).Sum
  $mem= if($t.delta){ (Mem (Get-Process explorer).Id)-$m0 }else{ Mem $ids }
  $line+=" | $round start=${ms}ms mem=${mem}MB cpu=$([math]::Round(($c1-$c0)/3*50,1))% [$((Get-Process -Id $ids -EA 0|%{$_.Name}|sort -Unique) -join ',')]"
  if($only -and $round -eq 'warm'){
   function Load($s){ $a=(Get-Process -Id $ids -EA 0|measure CPU -Sum).Sum; Start-Sleep $s; [math]::Round(((Get-Process -Id $ids -EA 0|measure CPU -Sum).Sum-$a)/$s*50,1) }
   $line+=" | cpu% by 8 s: $((1..4|%{ Load 8 }) -join ' ')"
   $m=New-Object -ComObject Shell.Application; $m.MinimizeAll(); Start-Sleep 2; $line+=" minimized: $(Load 8)"; $m.UndoMinimizeALL(); Start-Sleep 2
   if(Test-Path C:\light-look\animations.ps1){ & C:\light-look\animations.ps1 -Off; Start-Sleep 2; $line+=" no animations: $(Load 8) $(Load 8)"; & C:\light-look\animations.ps1 }
  }
  if($round -eq 'cold'){ $b=New-Object Drawing.Bitmap 1920,1080; $g=[Drawing.Graphics]::FromImage($b); $g.CopyFromScreen(0,0,0,0,$b.Size); $b.Save("$o\$($t.n).png"); $g.Dispose(); $b.Dispose() }
  if($t.delta){ $sh=New-Object -ComObject Shell.Application; $sh.Windows()|%{ $_.Quit() } }else{ Get-Process -Id $ids -EA 0|Stop-Process -Force -EA 0 }; Start-Sleep 2 }
 $line|Add-Content $res -Encoding UTF8 }
'ok'|Set-Content C:\cand\done.txt

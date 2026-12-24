# README uchun haqiqiy Windows skrinshotlari. GitHub Actions (windows-2022) da ishlaydi.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Win {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern short VkKeyScanW(char c);
  [DllImport("user32.dll")] public static extern uint MapVirtualKeyW(uint code, uint type);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int hh, bool repaint);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string cls, string title);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint msg, IntPtr w, IntPtr l);
}
'@

$out = New-Item -ItemType Directory -Force shots

function Press([byte]$vk, [bool]$up) {
  [Win]::keybd_event($vk, [byte][Win]::MapVirtualKeyW($vk, 0), $(if ($up) { 2 } else { 0 }), [UIntPtr]::Zero)
}
function TypeChar([char]$c) {
  if ($c -eq "`n") { Press 13 $false; Press 13 $true; return }
  $code = [Win]::VkKeyScanW($c)
  $vk = [byte]($code -band 0xFF)
  $shift = ($code -band 0x100) -ne 0
  if ($shift) { Press 16 $false }
  Press $vk $false; Press $vk $true
  if ($shift) { Press 16 $true }
}
function Capture($name, $x, $y, $w, $h) {
  $bmp = New-Object System.Drawing.Bitmap $w, $h
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($x, $y, 0, 0, $bmp.Size)
  $bmp.Save("$out\$name.png")
  $g.Dispose(); $bmp.Dispose()
}

# Katta shrift va treydagi hamma belgilar ko'rinsin.
New-Item -Force 'HKCU:\Software\Microsoft\Notepad' | Out-Null
Set-ItemProperty 'HKCU:\Software\Microsoft\Notepad' lfFaceName 'Segoe UI'
Set-ItemProperty 'HKCU:\Software\Microsoft\Notepad' iPointSize 200 -Type DWord
Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer' EnableAutoTray 0 -Type DWord
Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' HideIcons 1 -Type DWord
# "Avtoyuklashga qo'shildi" kabi bildirishnomalar kadrni to'smasin.
$push = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\PushNotifications'
if (-not (Test-Path $push)) { New-Item $push | Out-Null }
Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\PushNotifications' ToastEnabled 0 -Type DWord
Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue
Start-Sleep 6
if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 6 }

(New-Object -ComObject Shell.Application).MinimizeAll()
Start-Sleep 2
Start-Process target\release\harfchi.exe
Start-Sleep 3

$np = Start-Process notepad -PassThru
Start-Sleep 3
$np.Refresh()
$hwnd = $np.MainWindowHandle
[Win]::MoveWindow($hwnd, 40, 40, 760, 380, $true) | Out-Null
[Win]::SetForegroundWindow($hwnd) | Out-Null
Start-Sleep 1

$frame = 0
foreach ($c in "Assalomu alaykum!`nShahar, choy, o'zbek, tog'.`nChiroyli yozuv: sh ch o' g'".ToCharArray()) {
  TypeChar $c
  Start-Sleep -Milliseconds 120
  Capture ('frame{0:d3}' -f $frame++) 47 40 746 373
}
Start-Sleep 1
Capture 'notepad' 47 40 746 373
Capture 'desktop' 0 0 ([System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Width) ([System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Height)

# Trey menyusini ochamiz (WM_APP+1, WM_RBUTTONUP).
$screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
[Win]::SetCursorPos($screen.Width - 180, $screen.Height - 42) | Out-Null
[Win]::PostMessageW([Win]::FindWindowW('HarfchiWindow', [NullString]::Value), 0x8001, [IntPtr]::Zero, [IntPtr]0x205) | Out-Null
Start-Sleep 2
Capture 'menu' ($screen.Width - 520) ($screen.Height - 260) 520 260

$p = Get-Process harfchi
"WorkingSet={0:N1}MB Private={1:N1}MB CPU={2:N2}s" -f ($p.WorkingSet64/1MB), ($p.PrivateMemorySize64/1MB), $p.CPU | Set-Content "$out\memory.txt"

Stop-Process -Name harfchi, notepad -Force -ErrorAction SilentlyContinue

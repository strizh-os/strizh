@echo off
powershell.exe -NoProfile -STA -ExecutionPolicy Bypass -File "%~dp0media\make-iso.ps1" "%~1"
pause

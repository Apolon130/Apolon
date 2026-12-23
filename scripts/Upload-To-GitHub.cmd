@echo off
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Upload-To-GitHub.ps1" %*
echo.
pause

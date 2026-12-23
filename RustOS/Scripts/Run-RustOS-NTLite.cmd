@echo off
rem Launcher for NTLite Post-Setup / SetupComplete. Forwards all arguments to the PowerShell script.
set "HERE=%~dp0"
set "PS1=%HERE%Invoke-RustOS-NTLite-PostSetup.ps1"
if not exist "%PS1%" set "PS1=C:\RustOS\Scripts\Invoke-RustOS-NTLite-PostSetup.ps1"
if not exist "C:\RustOS\Scripts" mkdir "C:\RustOS\Scripts" >nul 2>&1
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "%PS1%" %* >> "C:\RustOS\Scripts\ntlite-cmd.log" 2>&1
exit /b %ERRORLEVEL%

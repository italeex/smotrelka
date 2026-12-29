@echo off
setlocal
cd /d "%~dp0"
set "ROOT=%~dp0"
set "EXE=%ROOT%target\debug\aivision.exe"

if not exist "%EXE%" (
  echo Building aivision...
  cargo build --workspace
  if errorlevel 1 (
    echo Build failed.
    pause
    exit /b 1
  )
)

if not exist "%LOCALAPPDATA%\aivision\cache\mirage.cact" (
  "%EXE%" fetch-model
  if errorlevel 1 (
    echo Model download failed.
    pause
    exit /b 1
  )
)

set "IMG=%~1"
powershell -NoProfile -STA -Command "$ErrorActionPreference = 'Stop'; function Launch($a) { $p = New-Object System.Diagnostics.ProcessStartInfo; $p.FileName = $env:EXE; $p.Arguments = $a; $p.WorkingDirectory = $env:ROOT; $p.UseShellExecute = $false; $p.CreateNoWindow = $true; [System.Diagnostics.Process]::Start($p) | Out-Null }; try { Invoke-WebRequest -UseBasicParsing 'http://127.0.0.1:7070/health' -TimeoutSec 1 | Out-Null } catch { Launch 'serve --port 7070' }; $img = $env:IMG; if (-not $img) { Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; $d.Title = 'Select an image for aivision'; $d.Filter = 'Images|*.jpg;*.jpeg;*.png;*.bmp;*.gif;*.webp;*.tif;*.tiff|All files|*.*'; if ($d.ShowDialog() -ne 'OK') { exit 0 }; $img = $d.FileName }; $q = [char]34; Launch ('ui ' + $q + $img + $q)"
if errorlevel 1 pause
endlocal

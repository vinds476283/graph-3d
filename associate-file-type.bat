@echo off
rem 把 .vinds3d 文件关联到本程序（仅当前用户，无需管理员权限）
setlocal
set "EXE=%~dp0vinds-3d-graph.exe"
if not exist "%EXE%" (
    echo vinds-3d-graph.exe not found next to this script.
    pause
    exit /b 1
)
reg add "HKCU\Software\Classes\.vinds3d" /ve /d "vinds3d.File" /f >nul
reg add "HKCU\Software\Classes\vinds3d.File" /ve /d "vinds-3d-graph graph" /f >nul
reg add "HKCU\Software\Classes\vinds3d.File\DefaultIcon" /ve /d "\"%EXE%\",0" /f >nul
reg add "HKCU\Software\Classes\vinds3d.File\shell\open\command" /ve /d "\"%EXE%\" \"%%1\"" /f >nul
if errorlevel 1 (
    echo Failed to register the file association.
) else (
    echo Done. .vinds3d files now open with vinds-3d-graph.
)
pause

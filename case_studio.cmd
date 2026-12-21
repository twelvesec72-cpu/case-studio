@echo off
rem Double-click to open Case Studio in your browser. Close this window to stop it.
title Case Studio
cd /d "%~dp0"
where python >nul 2>nul
if %errorlevel%==0 (
    python case_studio.py %*
) else (
    py case_studio.py %*
)
if errorlevel 1 pause

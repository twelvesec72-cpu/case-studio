@echo off
rem Rebuilds dist\CaseStudio\ (standalone folder) and dist\CaseStudio.zip from
rem case_studio.py, case_studio.html and hinged_case.scad. Run it again after
rem changing any of the three. Opens the app for ~20 s as a self-test.
cd /d "%~dp0"
python build_standalone.py
pause

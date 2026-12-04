@echo off
rem Build the 32-bit dinput8.dll and its test into loader\build.
rem Needs Visual Studio's C++ tools; run from anywhere.
setlocal
for /f "usebackq delims=" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -property installationPath`) do set "VS=%%i"
call "%VS%\VC\Auxiliary\Build\vcvarsall.bat" x86 >nul || exit /b 1
cd /d "%~dp0"
if not exist build mkdir build
set FLAGS=/nologo /W4 /O2 /MT /D_CRT_SECURE_NO_WARNINGS /Fobuild\
cl %FLAGS% /LD proxy.c text.c points.c /Fe:build\dinput8.dll /link /DEF:dinput8.def /IMPLIB:build\dinput8.lib || exit /b 1
cl %FLAGS% test.c text.c points.c /Fe:build\test.exe || exit /b 1

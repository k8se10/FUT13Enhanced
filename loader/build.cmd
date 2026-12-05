@echo off
rem Build the 32-bit dinput8.dll and its test into loader\build.
rem Needs Visual Studio's C++ tools and rustup's cargo on PATH; run from
rem anywhere. The server is built first, as a 32-bit library the DLL links.
setlocal
pushd "%~dp0..\server\blaze"
cargo build --release --lib --target i686-pc-windows-msvc || exit /b 1
popd
for /f "usebackq delims=" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -property installationPath`) do set "VS=%%i"
call "%VS%\VC\Auxiliary\Build\vcvarsall.bat" x86 >nul || exit /b 1
cd /d "%~dp0"
if not exist build mkdir build
set FLAGS=/nologo /W4 /O2 /MT /D_CRT_SECURE_NO_WARNINGS /Fobuild\
set SERVER=..\server\blaze\target\i686-pc-windows-msvc\release\fut13server.lib
rem What the server library needs (cargo rustc ... -- --print native-static-libs).
set LIBS=user32.lib ws2_32.lib bcrypt.lib advapi32.lib ntdll.lib userenv.lib dbghelp.lib
cl %FLAGS% /LD proxy.c hook.c net.c text.c points.c icon.c /Fe:build\dinput8.dll /link %SERVER% %LIBS% /DEF:dinput8.def /IMPLIB:build\dinput8.lib || exit /b 1
cl %FLAGS% test.c hook.c text.c points.c icon.c /Fe:build\test.exe /link user32.lib ws2_32.lib psapi.lib || exit /b 1

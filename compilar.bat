@echo off
rem Compila o AstralisNexus.exe com o compilador que ja vem no Windows
setlocal enabledelayedexpansion
cd /d "%~dp0"
set FW=%WINDIR%\Microsoft.NET\Framework64\v4.0.30319
set RES=
for %%f in (res\*) do set RES=!RES! -res:%%f,%%~nxf
"%FW%\csc.exe" -nologo -codepage:65001 -target:winexe -platform:anycpu -optimize+ -win32icon:icone.ico -lib:"%FW%\WPF" -r:PresentationFramework.dll -r:PresentationCore.dll -r:WindowsBase.dll -r:System.Xaml.dll -r:System.Xml.dll -r:System.Xml.Linq.dll -r:System.IO.Compression.dll -r:UIAutomationProvider.dll -r:UIAutomationTypes.dll %RES% -out:AstralisNexus.exe src\Nucleo.cs src\Dados3D.cs src\Som.cs src\Atualizacao.cs src\App.cs
if errorlevel 1 (echo Nao compilou. & exit /b 1)
echo Pronto: AstralisNexus.exe

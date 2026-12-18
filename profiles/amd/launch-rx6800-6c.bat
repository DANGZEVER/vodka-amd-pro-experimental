@echo off
setlocal
set LARP_AMD_GLASS_PREPASS=0
set LARP_AUDIO_CORES=all
set LARP_AUDIO_MMCSS=0
set LARP_HDR_REFRESH=0
set LARP_ALIAS_DIRECT=1
set LARP_ASYNC_COMPUTE=0
if exist "vodka-launcher.exe" (
    start "" "vodka-launcher.exe"
) else if exist "vodka.exe" (
    start "" "vodka.exe"
) else (
    echo vodka-launcher.exe ou vodka.exe introuvable.
    pause
)
endlocal
# Enables or disables Windows Error Reporting LocalDumps for fifa13.exe, so a
# crash writes a full-memory .dmp to D:\FUT 13\dumps\crash (no debugger).
# Usage (elevated): wer_localdumps.ps1 -Action enable|disable
param([ValidateSet('enable','disable')][string]$Action = 'enable')
$key = 'HKLM:\SOFTWARE\Microsoft\Windows\Windows Error Reporting\LocalDumps\fifa13.exe'
if ($Action -eq 'enable') {
    New-Item -Path $key -Force | Out-Null
    New-Item -ItemType Directory -Force 'D:\FUT 13\dumps\crash' | Out-Null
    Set-ItemProperty -Path $key -Name DumpFolder -Value 'D:\FUT 13\dumps\crash' -Type ExpandString
    Set-ItemProperty -Path $key -Name DumpType -Value 2 -Type DWord   # 2 = full dump
    Set-ItemProperty -Path $key -Name DumpCount -Value 5 -Type DWord
} else {
    Remove-Item -Path $key -Force -ErrorAction SilentlyContinue
}
"wer localdumps: $Action done" | Out-File "$PSScriptRoot\wer_localdumps.last.txt"

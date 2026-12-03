# Adds or removes the FUT13 redirect block in the Windows hosts file.
# Usage (elevated):  hosts_redirect.ps1 -Action add|remove
param([ValidateSet('add','remove')][string]$Action = 'add')
$h = "$env:SystemRoot\System32\drivers\etc\hosts"
$lines = Get-Content $h
# Strip any existing FUT13 block first, so "add" never duplicates it.
$out = New-Object System.Collections.Generic.List[string]
$skip = $false
foreach ($l in $lines) {
    if ($l -like '# FUT13 BEGIN*') { $skip = $true; continue }
    if ($l -like '# FUT13 END*')   { $skip = $false; continue }
    if (-not $skip) { $out.Add($l) }
}
while ($out.Count -gt 0 -and $out[$out.Count-1].Trim() -eq '') { $out.RemoveAt($out.Count-1) }
if ($Action -eq 'add') {
    $out.Add('')
    $out.Add('# FUT13 BEGIN (D:\FUT 13 project - run tools\hosts_redirect.ps1 -Action remove to undo)')
    foreach ($n in 'gosredirector.ea.com','gosredirector.online.ea.com','gosca.ea.com','peach.online.ea.com') { $out.Add("127.0.0.1 $n") }
    $out.Add('# FUT13 END')
}
Set-Content -Path $h -Value $out -Encoding ascii
ipconfig /flushdns | Out-Null
"hosts: $Action done" | Out-File "$PSScriptRoot\hosts_redirect.last.txt"

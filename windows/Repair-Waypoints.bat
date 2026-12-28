@echo off
setlocal
echo Close Horizon before running this repair.
set "WP_SELF=%~f0"
set "WP_FOLDER=%~1"
powershell -NoProfile -Command "$s=[IO.File]::ReadAllText($env:WP_SELF); & ([scriptblock]::Create(($s -split ('#'+'REPAIR'+'#'))[-1]))"
pause
exit /b
#REPAIR#
Add-Type -AssemblyName System.IO.Compression.FileSystem
function Backup-OldWaypoint($file) {
  if (!(Test-Path -LiteralPath $file -PathType Leaf)) {return}
  try {
    $zip=[IO.Compression.ZipFile]::OpenRead($file)
    try {
      $entry=$zip.GetEntry('horizon-mod.toml')
      if (!$entry -or $entry.Length -gt 1048576) {return}
      $reader=New-Object IO.StreamReader($entry.Open())
      try {$manifest=$reader.ReadToEnd()} finally {$reader.Dispose()}
    } finally {$zip.Dispose()}
    if ($manifest -notmatch '(?m)^\s*id\s*=\s*["'']waypoints["'']' -or
        $manifest -notmatch '(?m)^\s*capabilities\s*=\s*\[\s*["'']game-read["'']') {return}
    $backup=$file+'.'+[guid]::NewGuid().ToString('N')+'.bak'
    [IO.File]::Move($file,$backup)
    Write-Host "Disabled obsolete Waypoints. Backup: $backup"
    $script:foundOld=$true
  } catch {Write-Warning "Could not check $file - $_"}
}

$root=Join-Path $env:APPDATA 'horizon'
if ($env:WP_FOLDER) {$root=$env:WP_FOLDER}
if (Test-Path -LiteralPath $root) {
  Get-ChildItem -LiteralPath $root -Filter waypoints.hmod -File -Recurse -ErrorAction SilentlyContinue |
    Where-Object {$_.Directory.Name -eq 'horizon-mods' -or $_.DirectoryName -eq $env:WP_FOLDER} |
    ForEach-Object {Backup-OldWaypoint $_.FullName}
}
if (!$foundOld) {Write-Host 'No obsolete copy found. Drag the affected horizon-mods folder onto this repair file to check a custom location.'}
else {Write-Host 'Restart Horizon. Keep Waypoints 3.0.0 enabled.'}

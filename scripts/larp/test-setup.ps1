# Installs the finished Setup, uses it, and uninstalls it, as a player does. Nothing of Amer may stay on the PC but the copy of the saves.
#
#   test-setup.ps1 -Setup dist\Amer-LARP-Setup.exe -Name 'Amer LARP' -Launcher Amer-LARP.exe -Id app.zuancrisp.amer-larp
param([string]$Setup, [string]$Name, [string]$Launcher, [string]$Id)
$ErrorActionPreference = 'Stop'
$title = '7952987A'
$key = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$Name"
$downloads = (New-Object -ComObject Shell.Application).NameSpace('shell:Downloads').Self.Path
$dir = Join-Path $env:RUNNER_TEMP "setup test\$Name"
$old = Join-Path $env:APPDATA $Id
$locals = @((Join-Path $env:LOCALAPPDATA $Id), (Join-Path $env:LOCALAPPDATA 'LarpLauncher'), (Join-Path $env:LOCALAPPDATA 'larp-more-better'))

function Fail($text) { Get-ChildItem $dir -Recurse -ErrorAction SilentlyContinue | Select-Object -First 40 -ExpandProperty FullName | Write-Host; throw $text }
function Put($path, $text) { New-Item -ItemType Directory -Force (Split-Path $path) | Out-Null; [IO.File]::WriteAllText($path, $text) }
# What is left in the folder is new to the uninstaller, which asks the player about it. That is a warning, unless it is the launcher or its data.
function Left($from) {
  if (-not (Test-Path $dir)) { return }
  $names = (Get-ChildItem $dir -Force | Select-Object -ExpandProperty Name) -join ', '
  foreach ($path in "$dir\$Launcher", "$dir\Uninstall.exe", "$dir\data", "$dir\mods", "$dir\cache", "$dir\logs") { if (Test-Path $path) { Fail "$from`: $path is still there" } }
  Write-Host "::warning::$from`: the uninstaller does not know $names yet (FOLDERS and FILES in amer/home.rs)"
  Remove-Item -Recurse -Force $dir
}
function Install {
  Start-Process (Resolve-Path $Setup) -ArgumentList '/S', "/D=$dir" -Wait
  if (-not (Test-Path "$dir\$Launcher") -or -not (Test-Path $key)) { Fail 'the setup did not install' }
}
function Uninstall($from) {
  Get-ChildItem $downloads -Filter "Amer Backup *" -Directory | Remove-Item -Recurse -Force
  Start-Process "$dir\Uninstall.exe" -ArgumentList '/S' -Wait
  foreach ($i in 1..90) { if (-not (Test-Path $key)) { break }; Start-Sleep 1 } # It goes on in a copy of itself.
  Start-Sleep 2
  if (Test-Path $key) { Fail "$from`: still in the list of installed programs" }
  Left $from
  foreach ($path in @($old) + $locals) { if (Test-Path $path) { Fail "$from`: $path is still there" } }
  foreach ($path in "$([Environment]::GetFolderPath('Desktop'))\$Name.lnk", "$([Environment]::GetFolderPath('Programs'))\$Name") { if (Test-Path $path) { Fail "$from`: $path is still there" } }
  $copy = Get-ChildItem $downloads -Filter 'Amer Backup *' -Directory
  if (@($copy).Count -ne 1 -or (Get-Content -Raw "$($copy.FullName)\$title\saves\user\SARC0001\0") -ne 'my save') { Fail "$from`: no copy of the saves in Downloads" }
  $copy | Remove-Item -Recurse -Force
  Write-Host "ok  $from"
}

foreach ($path in @($old) + $locals) { if (Test-Path $path) { Remove-Item -Recurse -Force $path } }

# A new installation keeps everything in its own folder.
Install
$p = Start-Process "$dir\$Launcher" -PassThru
Start-Sleep 25
$p.Refresh(); if ($p.HasExited) { Fail "the launcher closed by itself: $($p.ExitCode)" }
if (Test-Path "$old\launcher-config.json") { Fail "the settings are in $old, not beside the launcher" }
if (Test-Path "$old\data") { Fail "the data is in $old" }
foreach ($path in $locals) { if (Test-Path $path) { Fail "the launcher made $path" } }
Get-ChildItem $dir -Force | Select-Object -ExpandProperty Name | Write-Host
# While it runs, nothing is removed.
Start-Process "$dir\Uninstall.exe" -ArgumentList '/S' -Wait; Start-Sleep 5
if (-not (Test-Path "$dir\$Launcher") -or -not (Test-Path $key)) { Fail 'uninstalled a running launcher' }
Get-Process | Where-Object { $_.Path -like "$dir\*" } | Stop-Process -Force
Start-Sleep 4
Put "$dir\data\$title\saves\user\SARC0001\0" 'my save'
foreach ($name in 'cache\shaders\a.bin', 'mods\a.asi', 'plugins\b.asi', 'dlss\x.dll', 'logs\x.log') { Put "$dir\$name" 'x' }
Uninstall 'everything in one folder'

# One from before, with the shaders and the window's files in Local.
Install
Put "$dir\data\$title\saves\user\SARC0001\0" 'my save'
Put "$($locals[0])\EBWebView\x" 'x'
Put "$($locals[1])\steam\1\x" 'x'
Put "$($locals[2])\cache-v07\shaders\a.bin" 'x'
Uninstall 'shaders in Local'

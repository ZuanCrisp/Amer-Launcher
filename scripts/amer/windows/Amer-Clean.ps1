# Clean install Amer (dan Arak Bali lama): hapus launcher lama, addon, settings, shader cache, log dan save.
# Tidak pernah menghapus folder game. Tidak ada yang dihapus sebelum kamu mengetik HAPUS.
#   -LauncherDir  folder launcher, kalau bukan lokasi biasa       -Preview  hanya tampilkan daftar
param(
    [string[]]$LauncherDir = @('C:\Game\amer-win64', 'C:\Game\arak-bali-win64'),
    [switch]$Preview
)
$ErrorActionPreference = 'Stop'
$GameExe = 'game_scarlett_master.exe'
$LauncherExes = 'Amer.exe', 'Arak Bali.exe'
$Title = '7952987A'

function Say($text, $color = 'Gray') { Write-Host $text -ForegroundColor $color }
function Stop-Clean($text) { Say "`nBERHENTI: $text" 'Red'; Say 'Tidak ada yang dihapus setelah titik ini.' 'Yellow'; exit 1 }
function Test-Link($item) { return [bool]($item.Attributes -band [IO.FileAttributes]::ReparsePoint) }
function Get-Full($path) { return [IO.Path]::GetFullPath($path).TrimEnd('\', '/') }
function Test-Inside($child, $parent) {
    $sep = [IO.Path]::DirectorySeparatorChar
    return ((Get-Full $child) + $sep).StartsWith((Get-Full $parent) + $sep, [StringComparison]::OrdinalIgnoreCase)
}
# Isi folder tanpa pernah masuk ke link/junction.
function Get-Tree($path) {
    foreach ($item in @(Get-ChildItem -LiteralPath $path -Force -ErrorAction SilentlyContinue)) {
        $item
        if ($item.PSIsContainer -and -not (Test-Link $item)) { Get-Tree $item.FullName }
    }
}
function Get-Size($path) {
    $item = Get-Item -LiteralPath $path -Force
    if (-not $item.PSIsContainer) { return [double]$item.Length }
    $sum = 0.0
    foreach ($f in Get-Tree $path) { if (-not $f.PSIsContainer) { $sum += $f.Length } }
    return $sum
}
$script:Failed = @()
function Remove-Tree($path) {
    try {
        $item = Get-Item -LiteralPath $path -Force
        if ($item.PSIsContainer) {
            if (-not (Test-Link $item)) {
                foreach ($child in @(Get-ChildItem -LiteralPath $path -Force)) { Remove-Tree $child.FullName }
            }
            [IO.Directory]::Delete($path, $false)
        } else {
            if (-not (Test-Link $item)) { [IO.File]::SetAttributes($path, [IO.FileAttributes]::Normal) }
            [IO.File]::Delete($path)
        }
    } catch { $script:Failed += $path }
}

if (-not $env:APPDATA -or -not $env:LOCALAPPDATA) { Stop-Clean 'APPDATA tidak ditemukan. Jalankan di Windows biasa.' }
$App = Join-Path $env:APPDATA 'app.skuza.vodka'
$Setups = @('Amer', 'Arak Bali' | ForEach-Object { Join-Path $env:LOCALAPPDATA $_ })
function Test-Launcher($dir) {
    foreach ($n in $LauncherExes) { if (Test-Path -LiteralPath (Join-Path $dir $n) -PathType Leaf) { return $true } }
    return $false
}

# 1. Launcher harus tertutup.
$names = 'Arak Bali', 'Amer', 'vodka-launcher', 'vodka', 'game_scarlett_master', 'gta6_rpc', 'truekeys'
$running = @(Get-Process -Name $names -ErrorAction SilentlyContinue | ForEach-Object { $_.ProcessName } | Sort-Object -Unique)
if ($running.Count) { Stop-Clean "Tutup dulu: $($running -join ', '). Setelah itu jalankan lagi." }

# 2. Baca lokasi asli dari settings launcher.
$launchers = @(@($LauncherDir) + $Setups | Where-Object { Test-Launcher $_ })
$configs = @(@($App) + $launchers | ForEach-Object { Join-Path $_ 'launcher-config.json' } | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf })
$games = @(); $datas = @(Join-Path $App 'data'); $caches = @(Join-Path $App 'cache')
foreach ($dir in $launchers) { $datas += Join-Path $dir 'data'; $caches += Join-Path $dir 'cache' }
foreach ($file in $configs) {
    try { $paths = (Get-Content -LiteralPath $file -Raw -Encoding UTF8 | ConvertFrom-Json).paths }
    catch { Stop-Clean "Settings tidak terbaca: $file" }
    if ($paths.gameDir) { $games += $paths.gameDir }
    if ($paths.dataDir -and [IO.Path]::IsPathRooted($paths.dataDir)) { $datas += $paths.dataDir }
    if ($paths.cacheDir -and [IO.Path]::IsPathRooted($paths.cacheDir)) { $caches += $paths.cacheDir }
}
$datas = @($datas | Select-Object -Unique); $caches = @($caches | Select-Object -Unique)
foreach ($data in $datas) {
    $file = Join-Path (Join-Path $data 'arak-bali') 'truekeys.json'
    if (Test-Path -LiteralPath $file -PathType Leaf) {
        try { $games += (Get-Content -LiteralPath $file -Raw -Encoding UTF8 | ConvertFrom-Json).gameDir }
        catch { Stop-Clean "Catatan TrueKeys tidak terbaca: $file" }
    }
}
$games = @($games | Where-Object { $_ } | Select-Object -Unique)

# 3. Susun daftar.
$targets = @()
foreach ($dir in $launchers) { $targets += $dir }
$targets += $App
$targets += Join-Path $env:LOCALAPPDATA 'app.skuza.vodka'
# Folder data/cache pilihan sendiri: hanya isi buatan VODKA/launcher, bukan foldernya.
foreach ($d in $datas) { $targets += Join-Path $d $Title; $targets += Join-Path $d 'arak-bali' }
foreach ($c in $caches) { foreach ($n in 'shaders', 'pipelines', 'images', 'dstorage') { $targets += Join-Path $c $n } }
$desktop = [Environment]::GetFolderPath('Desktop')
if ($desktop) { foreach ($n in 'Amer.lnk', 'Amer (quick play).lnk', 'Arak Bali.lnk', 'Arak Bali (quick play).lnk') { $targets += Join-Path $desktop $n } }
foreach ($n in 'Amer', 'Arak Bali') { $targets += Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\$n" }
$targets = @($targets | Where-Object { Test-Path -LiteralPath $_ } | ForEach-Object { Get-Full $_ } | Select-Object -Unique)
$all = $targets
$targets = @($all | Where-Object { $t = $_; -not ($all | Where-Object { $_ -ne $t -and (Test-Inside $t $_) }) })

# 4. Pengaman: folder game tidak boleh ikut.
foreach ($t in $targets) {
    if ($t.Length -lt 8 -or (Get-Full ([IO.Path]::GetPathRoot($t))) -eq $t) { Stop-Clean "Path tidak wajar: $t" }
    foreach ($g in $games) { if (Test-Inside $g $t) { Stop-Clean "Folder game ada di dalam $t. Pindahkan game dulu." } }
    if ((Test-Path -LiteralPath $t -PathType Container) -and (Get-Tree $t | Where-Object { $_.Name -eq $GameExe } | Select-Object -First 1)) {
        Stop-Clean "File game ($GameExe) ada di dalam $t. Pindahkan game dulu."
    }
}
if (-not $launchers.Count) { Say "Catatan: Amer.exe / Arak Bali.exe tidak ada di $($LauncherDir -join ' atau '), jadi folder launcher tidak dihapus." 'Yellow'
    Say 'Kalau foldernya lain, jalankan lagi dengan -LauncherDir "path folder".' 'Yellow' }

$keys = @('Amer', 'Arak Bali' | ForEach-Object { "HKCU:\Software\$_"; "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$_" } | Where-Object { Test-Path -LiteralPath $_ })
if (-not $targets.Count -and -not $keys.Count) { Say "`nSudah bersih, tidak ada yang perlu dihapus." 'Green'; exit 0 }

Say "`nYANG AKAN DIHAPUS PERMANEN:" 'Cyan'
$total = 0.0
foreach ($t in $targets) { $size = Get-Size $t; $total += $size; Say ('  {0,10:N1} MB  {1}' -f ($size / 1MB), $t) 'White' }
foreach ($k in $keys) { Say "              reg  $k" 'White' }
Say ('  Total {0:N1} GB' -f ($total / 1GB)) 'White'
foreach ($g in $games) { Say "Folder game, TIDAK dihapus: $g" 'Green' }
Say 'Data ini dipakai bersama VODKA asli: settings, cache dan save VODKA ikut hilang.' 'Yellow'
if ($Preview) { Say "`nPreview saja, tidak ada yang dihapus." 'Green'; exit 0 }
if ((Read-Host "`nKetik HAPUS untuk lanjut") -cne 'HAPUS') { Say 'Dibatalkan. Tidak ada yang dihapus.' 'Green'; exit 0 }

# 5. Backup save ke Downloads: <backup>\7952987A\saves, susunan yang dikenali tombol Import.
$n = 0
foreach ($d in $datas) {
    $from = Join-Path $d $Title
    if (-not (Test-Path -LiteralPath $from -PathType Container)) { continue }
    $n++
    $backup = Join-Path (Join-Path $HOME 'Downloads') ('Amer Backup {0} ({1})' -f (Get-Date -Format 'yyyy-MM-dd HH-mm-ss'), $n)
    $to = Join-Path $backup $Title
    try {
        New-Item -ItemType Directory -Force -Path $backup | Out-Null
        Copy-Item -LiteralPath $from -Destination $to -Recurse -Force
        if ((Get-Size $from) -ne (Get-Size $to)) { throw 'ukuran salinan beda' }
    } catch { Stop-Clean "Save gagal disalin: $_" }
    $slots = @(Get-Tree $to | Where-Object { $_.PSIsContainer -and $_.Name -like 'SARC*' }).Count
    Say "Backup: $backup  ($slots save)" 'Green'
}

# 6. Cabut TrueKeys dari folder game selagi programnya masih ada.
foreach ($g in $games) {
    $used = @('truekeys.dll', 'truekeys.ini', 'amd_fidelityfx_loader_xbox_original.dll' | Where-Object { Test-Path -LiteralPath (Join-Path $g $_) })
    if (-not $used.Count) { continue }
    $exe = $launchers | ForEach-Object { Join-Path $_ 'trainer\truekeys\truekeys.exe' } | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    if (-not $exe) { Stop-Clean "TrueKeys masih terpasang di $g, tapi truekeys.exe tidak ditemukan." }
    Say "Mencabut TrueKeys dari $g ..."
    $ErrorActionPreference = 'Continue'
    & $exe --uninstall $g
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    if ($code -ne 0) { Stop-Clean "TrueKeys gagal dicabut (kode $code)." }
}

# 7. Hapus.
foreach ($t in $targets) { Say "Menghapus $t"; Remove-Tree $t }
foreach ($k in $keys) { try { Remove-Item -LiteralPath $k -Recurse -Force } catch { $script:Failed += $k } }

# 8. Opsional: cache shader driver.
$gpu = @('NVIDIA\DXCache', 'NVIDIA\GLCache', 'D3DSCache' | ForEach-Object { Join-Path $env:LOCALAPPDATA $_ } | Where-Object { Test-Path -LiteralPath $_ })
if ($gpu.Count) {
    Say "`nOpsional: cache shader driver NVIDIA/DirectX. Aman, tapi SEMUA game akan compile ulang." 'Yellow'
    if ((Read-Host 'Hapus juga? (y/N)') -eq 'y') {
        $keep = $script:Failed
        foreach ($c in $gpu) { foreach ($i in @(Get-ChildItem -LiteralPath $c -Force)) { Remove-Tree $i.FullName } }
        $script:Failed = $keep
        Say 'Cache driver dibersihkan. File yang sedang dipakai Windows dilewati.'
    }
}

if ($script:Failed.Count) {
    Say "`nBelum terhapus ($($script:Failed.Count)), biasanya karena sedang dipakai. Restart PC lalu jalankan lagi:" 'Yellow'
    $script:Failed | Select-Object -First 15 | ForEach-Object { Say "  $_" 'Yellow' }
    exit 1
}
Say "`nSelesai, sudah bersih. Untuk mengembalikan save: Amer > Saves > Pick folder > pilih folder backup di atas." 'Green'

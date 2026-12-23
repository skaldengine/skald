# Downloads the models, textures and sounds of the two demo games (about 3 GB) into cache/art.
# Needed only for the demos. A game made with "skald new" brings its own files.
# Usage: powershell -ExecutionPolicy Bypass -File scripts/demos/assets.ps1
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$base = "https://github.com/vibec-studios/skald/releases/download/v0.0.1"
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$tmp = Join-Path $root "cache\download"
New-Item -ItemType Directory -Force $tmp | Out-Null
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
Add-Type -AssemblyName System.IO.Compression.FileSystem

$sums = @{}
(Invoke-WebRequest -UseBasicParsing "$base/SHA256SUMS" -OutFile (Join-Path $tmp "SHA256SUMS"))
Get-Content (Join-Path $tmp "SHA256SUMS") | Where-Object { $_ } | ForEach-Object {
    $h, $n = $_ -split "\s+", 2
    $sums[$n] = $h
}
foreach ($name in "skald-assets-models.zip", "skald-assets-textures.zip") {
    $zip = Join-Path $tmp $name
    if (-not (Test-Path $zip) -or (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower() -ne $sums[$name]) {
        Write-Host "Downloading $name ..."
        # curl.exe is part of Windows and continues an interrupted download
        & curl.exe -fL --retry 5 -C - -o $zip "$base/$name"
        if ($LASTEXITCODE -ne 0) { throw "Download failed: $base/$name" }
        if ((Get-FileHash $zip -Algorithm SHA256).Hash.ToLower() -ne $sums[$name]) {
            Remove-Item $zip
            throw "Wrong checksum, nothing installed: $name. Run the script again."
        }
    }
    Write-Host "Unpacking $name ..."
    $z = [IO.Compression.ZipFile]::OpenRead($zip)
    try {
        $goal = [IO.Path]::GetFullPath($root).TrimEnd("\") + "\"
        foreach ($e in $z.Entries) {
            $to = [IO.Path]::GetFullPath((Join-Path $root $e.FullName))
            if (-not $to.StartsWith($goal + "cache\art\")) { throw "Unexpected path in ${name}: $($e.FullName)" }
            New-Item -ItemType Directory -Force (Split-Path $to) | Out-Null
            [IO.Compression.ZipFileExtensions]::ExtractToFile($e, $to, $true)
        }
    } finally { $z.Dispose() }
    Remove-Item $zip
}
Remove-Item -Recurse -Force $tmp
Write-Host "Done. The first start prepares the models, which takes a few minutes:"
Write-Host "  target\release\skald --game weltenflug play"

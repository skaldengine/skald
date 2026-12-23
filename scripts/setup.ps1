# Richtet eine frische Kopie ein (Windows): holt den Shader-Compiler slangc nach tools/slang.
# Mehr braucht es nicht: kein Vulkan SDK, nur Rust und die C++-Werkzeuge von Visual Studio.
# Aufruf: powershell -ExecutionPolicy Bypass -File scripts/setup.ps1
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"   # sonst laedt Windows PowerShell sehr langsam
$version = "2026.24.2"
$sums = @{   # aus der offiziellen Veroeffentlichung github.com/shader-slang/slang
    "x86_64"  = "fb138ece3d9d67ecd34006a19cd08e60e089e3bbe2fab6949f6ae7f09bada757"
    "aarch64" = "0f4e74481824491232c5c58b7c73a88893436747ff17436f89f7772686bea05c"
}
$root = Split-Path $PSScriptRoot -Parent
$goal = Join-Path $root "tools\slang"
$exe = Join-Path $goal "bin\slangc.exe"

function Get-SlangVersion {
    if (-not (Test-Path $exe)) { return "" }
    # slangc schreibt seine Version auf den Fehlerkanal
    return (cmd /c "`"$exe`" -v 2>&1" | Out-String).Trim().TrimStart("v")
}

if ((Get-SlangVersion) -eq $version) {
    Write-Host "slangc $version is already installed."
} else {
    $arch = if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") { "aarch64" } else { "x86_64" }
    $name = "slang-$version-windows-$arch.zip"
    $tmp = Join-Path $root ("tools\new-" + [guid]::NewGuid().ToString("N").Substring(0, 8))
    New-Item -ItemType Directory -Force $tmp | Out-Null
    try {
        Write-Host "Downloading $name (about 65 MB) ..."
        [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
        $zip = Join-Path $tmp $name
        $url = "https://github.com/shader-slang/slang/releases/download/v$version/$name"
        Invoke-WebRequest -UseBasicParsing $url -OutFile $zip
        $sum = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
        if ($sum -ne $sums[$arch]) {
            throw "Checksum mismatch, nothing was installed. Expected $($sums[$arch]), got $sum"
        }
        Expand-Archive $zip (Join-Path $tmp "slang")
        # .NET statt Remove-Item: folgt keiner Verknuepfung in fremde Ordner
        if (Test-Path $goal) { [IO.Directory]::Delete($goal, $true) }
        Move-Item (Join-Path $tmp "slang") $goal
    } finally {
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }
    if ((Get-SlangVersion) -ne $version) { throw "slangc does not start: $exe" }
    Write-Host "slangc $version is in tools/slang."
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "Rust is missing: https://rustup.rs (its installer also asks for the Visual Studio C++ tools)"
}
Write-Host ""
Write-Host "Next steps:"
Write-Host "  cargo build --release"
Write-Host "Then, in the folder where your games are to be, with target\release\skald.exe:"
Write-Host "  skald new mygame"
Write-Host "  cd mygame"
Write-Host "  skald play"

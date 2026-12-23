# Sagt, welche fremden Hochskalierer hier liegen, wo es die fehlenden gibt und unter welcher Lizenz (Windows).
# Laedt nichts herunter und stimmt keiner Lizenz zu: Beides muss ein Mensch tun.
# Aufruf: powershell -ExecutionPolicy Bypass -File scripts/upscalers.ps1
$root = Split-Path $PSScriptRoot -Parent
$goal = Join-Path $root "tools\upscalers"
$near = Join-Path $root "target\release"
$list = @(
    @{
        name    = "Intel XeSS 3.0.2 (quality.upscaler = xess), any graphics card"
        files   = @("libxess.dll")
        from    = "https://github.com/intel/xess/releases, the zip of the release, folder bin"
        licence = "Intel Simplified Software License: free, may be passed on unmodified together with its licence text"
        text    = "https://github.com/intel/xess/blob/main/LICENSE.txt"
    },
    @{
        name    = "NVIDIA DLSS with Streamline 2 (quality.upscaler = dlss), GeForce RTX only"
        files   = @("sl.interposer.dll", "sl.common.dll", "sl.dlss.dll", "nvngx_dlss.dll")
        from    = "https://github.com/NVIDIA-RTX/Streamline/releases, the SDK zip, folder bin\x64"
        licence = "NVIDIA RTX SDKs License: has conditions for passing the files on with a game, read it first"
        text    = "https://github.com/NVIDIA/DLSS/blob/main/LICENSE.txt"
    }
)
Write-Host "Skald's own upscaler and AMD FSR 3.1 are built in. These two are optional and never come with Skald:"
foreach ($u in $list) {
    Write-Host ""
    Write-Host $u.name
    $missing = @()
    foreach ($f in $u.files) {
        $both = @($near, $goal) | ForEach-Object { Join-Path $_ $f }
        $at = $both | Where-Object { Test-Path $_ } | Select-Object -First 1
        if (-not $at) { $missing += $f; continue }
        $sig = Get-AuthenticodeSignature $at
        $who = if ($sig.Status -eq "Valid") { "signed" } else { "NOT SIGNED, better not use it" }
        Write-Host "  found    $f $((Get-Item $at).VersionInfo.FileVersion), $who"
    }
    foreach ($f in $missing) { Write-Host "  missing  $f" }
    if ($missing) { Write-Host "  get it   $($u.from)" }
    Write-Host "  licence  $($u.licence)"
    Write-Host "           $($u.text)"
}
Write-Host ""
Write-Host "Put the files into $goal"
Write-Host "Then 'skald upscale --list' shows whether they work here."

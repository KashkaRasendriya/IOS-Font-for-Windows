$ErrorActionPreference = "Stop"
$env:RUSTFLAGS = "-Zunstable-options -Cpanic=immediate-abort -Z location-detail=none -Z fmt-debug=none -C link-arg=/OPT:REF -C link-arg=/OPT:ICF -C link-arg=/DEBUG:NONE -C link-arg=/MANIFEST:NO"
cargo +nightly build --release --target x86_64-pc-windows-msvc -Z build-std=std,panic_abort -Z build-std-features=optimize_for_size
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$src = "target\x86_64-pc-windows-msvc\release\kashka-ios-font.exe"
$dstDir = "target\release"
$dst = Join-Path $dstDir "kashka-ios-font.exe"
New-Item -ItemType Directory -Path $dstDir -Force | Out-Null

# Clean up any previously rotated locked copies if now unlocked
Get-ChildItem $dstDir -Filter "kashka-ios-font.old.*.exe" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue

# If destination exe is currently locked by a running process, Windows still allows renaming it
if (Test-Path $dst) {
    try {
        Copy-Item $src $dst -Force -ErrorAction Stop
    } catch {
        $rotated = Join-Path $dstDir ("kashka-ios-font.old." + [DateTimeOffset]::UtcNow.ToUnixTimeSeconds() + ".exe")
        Move-Item $dst $rotated -Force
        Copy-Item $src $dst -Force
    }
} else {
    Copy-Item $src $dst -Force
}

$srcHash = (Get-FileHash $src -Algorithm SHA256).Hash
$dstHash = (Get-FileHash $dst -Algorithm SHA256).Hash
if ($srcHash -ne $dstHash) {
    throw "Binary copy verification failed: $dst does not match $src"
}
Get-Item $dst | Select-Object Name, Length, LastWriteTime

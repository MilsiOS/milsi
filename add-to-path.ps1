# Adds milsi to the user PATH (Windows).
# Usage: .\add-to-path.ps1 (from the milsi project folder, after cargo build --release)

$ErrorActionPreference = "Stop"

$releaseDir = (Resolve-Path "target/release").Path
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")

if ($userPath -notlike "*$releaseDir*") {
    $newPath = if ($userPath) { "$userPath;$releaseDir" } else { $releaseDir }
    [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
    Write-Host "milsi added to the user PATH: $releaseDir" -ForegroundColor Green
    Write-Host "Restart the terminal to apply the change." -ForegroundColor Yellow
} else {
    Write-Host "milsi is already in the user PATH." -ForegroundColor Cyan
}

Write-Host ""
Write-Host "Check:"
& (Join-Path $releaseDir "milsi.exe") --version

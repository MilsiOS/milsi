# Добавляет milsi в PATH пользователя (Windows)
# Запуск: .\add-to-path.ps1 (из папки с проектом milsi)

$ErrorActionPreference = "Stop"

$releaseDir = (Resolve-Path "target/release").Path
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")

if ($userPath -notlike "*$releaseDir*") {
    $newPath = if ($userPath) { "$userPath;$releaseDir" } else { $releaseDir }
    [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
    Write-Host "milsi добавлен в PATH пользователя: $releaseDir" -ForegroundColor Green
    Write-Host "Перезапустите терминал, чтобы изменения вступили в силу." -ForegroundColor Yellow
} else {
    Write-Host "milsi уже есть в PATH пользователя." -ForegroundColor Cyan
}

Write-Host ""
Write-Host "Проверка:"
& (Join-Path $releaseDir "milsi.exe") --version

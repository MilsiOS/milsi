# Добавляет milsi в PATH пользователя (Windows)
# Запуск: .\add-to-path.ps1 (из папки с проектом milsi)

$ErrorActionPreference = "Stop"

$exePath = (Resolve-Path "target/release/milsi.exe").Path
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")

if ($userPath -notlike "*$exePath*") {
    $newPath = if ($userPath) { "$userPath;$exePath" } else { $exePath }
    [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
    Write-Host "milsi добавлен в PATH пользователя: $exePath" -ForegroundColor Green
    Write-Host "Перезапустите терминал, чтобы изменения вступили в силу." -ForegroundColor Yellow
} else {
    Write-Host "milsi уже есть в PATH пользователя." -ForegroundColor Cyan
}

Write-Host ""
Write-Host "Проверка:"
& $exePath --version

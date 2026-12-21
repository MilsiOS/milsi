#Requires -Version 5.1
<#
.SYNOPSIS
  Milsi installer for Windows.

.DESCRIPTION
  Downloads the Milsi binary, installs it in the Milsi home folder and adds
  that folder to the user PATH.

.EXAMPLE
  irm https://raw.githubusercontent.com/MilsiOS/milsi/main/install.ps1 | iex
#>

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$Repository = "MilsiOS/milsi"
$Edition = "2026"

if ($env:MILSI_BASE_URL) {
    $BaseUrl = $env:MILSI_BASE_URL.TrimEnd("/")
} else {
    $BaseUrl = "https://github.com/$Repository/releases"
}

if ($env:MILSI_HOME) {
    $MilsiHome = $env:MILSI_HOME
} else {
    $MilsiHome = Join-Path $HOME ".milsi"
}
$InstallDir = Join-Path $MilsiHome "bin"

$Version = if ($env:MILSI_VERSION) { $env:MILSI_VERSION } else { "latest" }
$ModifyPath = -not ($env:MILSI_NO_MODIFY_PATH -eq "1")
$DefaultHome = $MilsiHome

function Get-HostTriplet {
    $arch = $env:PROCESSOR_ARCHITECTURE
    if ($env:PROCESSOR_ARCHITEW6432) {
        $arch = $env:PROCESSOR_ARCHITEW6432
    }
    switch ($arch) {
        "AMD64" { return "x86_64-pc-windows-msvc" }
        "ARM64" { return "aarch64-pc-windows-msvc" }
        default { throw "Unsupported architecture: $arch" }
    }
}

function Get-DownloadUrl {
    param([string]$Triplet, [string]$Version)

    $asset = "milsi-$Triplet.exe"
    if ($Version -eq "latest") {
        return "$BaseUrl/latest/download/$asset"
    }
    $tag = if ($Version.StartsWith("v")) { $Version } else { "v$Version" }
    return "$BaseUrl/download/$tag/$asset"
}

function Show-Welcome {
    param([string]$Triplet)

    $pathState = if ($ModifyPath) { "yes" } else { "no" }

    Write-Host ""
    Write-Host "Welcome to Milsi!" -ForegroundColor Green
    Write-Host ""
    Write-Host "This will download and install the Milsi programming language"
    Write-Host "and its command-line tool."
    Write-Host ""
    Write-Host "Milsi files will be installed in the Milsi home folder, located at:"
    Write-Host ""
    Write-Host "  $MilsiHome"
    Write-Host ""
    Write-Host "This can be changed with the MILSI_HOME environment variable."
    Write-Host ""
    Write-Host "The milsi command will be added to the Milsi bin folder, located at:"
    Write-Host ""
    Write-Host "  $InstallDir"
    Write-Host ""
    if ($ModifyPath) {
        Write-Host "This folder will then be added to your PATH environment variable by"
        Write-Host "modifying the PATH registry key at HKEY_CURRENT_USER\Environment."
    } else {
        Write-Host "Your PATH environment variable will not be changed."
    }
    Write-Host ""
    Write-Host "You can uninstall at any time by removing the Milsi home folder."
    Write-Host ""
    Write-Host "Current installation options:"
    Write-Host ""
    Write-Host ("      default host triplet: " + $Triplet)
    Write-Host ("          default version: " + $Version)
    Write-Host ("                  edition: " + $Edition)
    Write-Host ("      modify PATH variable: " + $pathState)
    Write-Host ""
}

function Read-Choice {
    param([string]$Prompt)

    Write-Host "1) Proceed with standard installation (default - just press enter)"
    Write-Host "2) Customize installation"
    Write-Host "3) Cancel installation"
    Write-Host "> " -NoNewline
    return (Read-Host)
}

function Read-Answered {
    param([string]$Question, [string]$Default)

    Write-Host ("{0} [{1}]: " -f $Question, $Default) -NoNewline
    $answer = Read-Host
    if ([string]::IsNullOrWhiteSpace($answer)) {
        return $Default
    }
    return $answer.Trim()
}

function Read-Confirmed {
    param([string]$Question, [bool]$Default)

    $hint = if ($Default) { "Y/n" } else { "y/N" }
    $answer = Read-Answered -Question $Question -Default $hint
    if ($answer -eq $hint) {
        return $Default
    }
    return ($answer -match "^(y|yes|true)$")
}

function Invoke-Customize {
    Write-Host ""
    $script:MilsiHome = Read-Answered -Question "Milsi home folder" -Default $MilsiHome
    $script:InstallDir = Join-Path $MilsiHome "bin"
    $script:Version = Read-Answered -Question "Version (latest or an exact version)" -Default $Version
    $script:ModifyPath = Read-Confirmed -Question "Add $InstallDir to your user PATH?" -Default $ModifyPath
}

function Install-Milsi {
    param([string]$Triplet)

    $url = Get-DownloadUrl -Triplet $Triplet -Version $Version
    $temp = Join-Path $env:TEMP ("milsi-setup-" + $PID + ".exe")

    Write-Host ""
    Write-Host "info: syncing channel updates for 'milsi-$Version-$Triplet'"
    Write-Host "info: downloading $url"

    try {
        Invoke-WebRequest -Uri $url -OutFile $temp -UseBasicParsing
    } catch {
        throw "Download failed. Check your network connection and the version '$Version'. Details: $($_.Exception.Message)"
    }

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Write-Host "info: installing milsi to $InstallDir"

    $target = Join-Path $InstallDir "milsi.exe"
    if (Test-Path $target) {
        Remove-Item -Force -ErrorAction SilentlyContinue $target
    }
    Move-Item -Force -Path $temp -Destination $target

    if ($ModifyPath) {
        Write-Host "info: updating PATH variable"
        $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
        if (-not $userPath) {
            $userPath = ""
        }
        $entries = $userPath -split ";" | Where-Object { $_ -ne "" }
        if ($entries -notcontains $InstallDir) {
            $newPath = if ($userPath.TrimEnd(";")) { $userPath.TrimEnd(";") + ";" + $InstallDir } else { $InstallDir }
            [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
        }
        if (($env:Path -split ";") -notcontains $InstallDir) {
            $env:Path = $env:Path.TrimEnd(";") + ";" + $InstallDir
        }
    }

    Write-Host "info: default version set to $Version"
}

function Show-Done {
    param([string]$Triplet)

    $target = Join-Path $InstallDir "milsi.exe"
    $reported = & $target --version 2>$null
    if ($LASTEXITCODE -ne 0 -or -not $reported) {
        $reported = "milsi (version not reported)"
    }

    Write-Host ""
    Write-Host "  milsi installed" -ForegroundColor Green
    Write-Host ""
    Write-Host "  toolchain: $Triplet"
    Write-Host "  version: $reported"
    Write-Host "  location: $target"
    Write-Host "  edition: $Edition"
    Write-Host ""
    Write-Host "To get started, open a new terminal and run:"
    Write-Host ""
    Write-Host "  milsi --version"
    Write-Host "  milsi new hello"
    Write-Host "  cd hello"
    Write-Host "  milsi run"
    Write-Host ""
}

try {
    $triplet = Get-HostTriplet
} catch {
    Write-Host "error: $_" -ForegroundColor Red
    exit 1
}

if ($env:MILSI_YES -eq "1") {
    Install-Milsi -Triplet $triplet
    Show-Done -Triplet $triplet
    exit 0
}

Show-Welcome -Triplet $triplet
$choice = Read-Choice

switch ($choice) {
    "3" {
        Write-Host ""
        Write-Host "info: aborting installation"
        exit 0
    }
    "2" {
        Invoke-Customize
        Write-Host ""
        Write-Host "Current installation options:"
        Write-Host ""
        Write-Host ("      default host triplet: " + $triplet)
        Write-Host ("          default version: " + $Version)
        Write-Host ("                  edition: " + $Edition)
        Write-Host ("      modify PATH variable: " + $(if ($ModifyPath) { "yes" } else { "no" }))
        Write-Host ""
        $confirmation = Read-Answered -Question "1) Proceed with installation 2) Cancel installation" -Default "1"
        if ($confirmation -eq "2") {
            Write-Host ""
            Write-Host "info: aborting installation"
            exit 0
        }
    }
}

Install-Milsi -Triplet $triplet
Show-Done -Triplet $triplet

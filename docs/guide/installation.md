---
description: Install Milsi on Windows or Linux, update it, or remove it.
---

# Installation

Milsi is one executable file. The installer puts it in `.milsi/bin` in your home folder and adds that folder to your `PATH`.

## Install

### Windows

1. Download [milsi-setup-x86_64-pc-windows-msvc.exe](https://github.com/MilsiOS/milsi/releases/latest/download/milsi-setup-x86_64-pc-windows-msvc.exe).
2. Run it and press Enter to accept the standard installation.

The setup program also works without a network connection: if the download fails, it installs the copy inside itself.

To install from PowerShell instead, run:

```powershell
irm https://raw.githubusercontent.com/MilsiOS/milsi/main/install.ps1 | iex
```

### Linux

```bash
curl -fsSL https://raw.githubusercontent.com/MilsiOS/milsi/main/install.sh | bash
```

Press Enter to accept the standard installation.

## Check the installation

Close every open terminal, open a new one, and run:

```bash
milsi --version
```

If the command is not found, the terminal is older than the `PATH` change. Close it and open a new one. To keep a terminal that is already open, add the folder to `PATH` for this session only:

::: code-group

```powershell [PowerShell]
$env:Path = "$env:Path;$env:USERPROFILE\.milsi\bin"
```

```bat [cmd]
set PATH=%PATH%;%USERPROFILE%\.milsi\bin
```

```bash [Linux]
export PATH="$HOME/.milsi/bin:$PATH"
```

:::

## Supported systems

| System | Architecture | Program |
|--------|--------------|---------|
| Windows | x86_64 | `milsi-x86_64-pc-windows-msvc.exe` |
| Linux | x86_64 | `milsi-x86_64-unknown-linux-gnu` |
| Linux | arm64 | `milsi-aarch64-unknown-linux-gnu` |

All files are on the [latest release page](https://github.com/MilsiOS/milsi/releases/latest). There is no build for macOS yet.

## Install by hand

You can skip the installer. Download the program for your system, name it `milsi` (`milsi.exe` on Windows) and put it in any folder on your `PATH`. For example, on Linux:

```bash
curl -fsSL https://github.com/MilsiOS/milsi/releases/latest/download/milsi-x86_64-unknown-linux-gnu -o milsi
chmod +x milsi
sudo mv milsi /usr/local/bin/
```

## Update

Milsi can replace itself with the newest release:

```bash
milsi self-update --check
milsi self-update
```

The first command only checks for a new version. The second one downloads and installs it.

::: info Updating from 0.2.0 on Linux
Version 0.2.0 does not mark the new file as executable. If `milsi` does not start after this update, run `chmod +x ~/.milsi/bin/milsi` once. Later versions do not need this.
:::

## Remove

On Windows, run the setup program with one option:

```powershell
milsi-setup-x86_64-pc-windows-msvc.exe --uninstall
```

It removes only the files that belong to Milsi. Other files in the folder stay, and so does the `PATH` entry if the folder is still in use.

On Linux, delete the folder. Then remove the `# Milsi` block from your shell profile (`~/.bashrc`, `~/.zshrc` or `~/.profile`):

```bash
rm -rf ~/.milsi
```

The [installer options](../reference/installers) page covers other folders, exact versions and installs without questions.

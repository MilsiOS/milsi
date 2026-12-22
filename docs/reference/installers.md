---
description: Options of the setup program and environment variables of the install scripts.
---

# Installer options

You need this page for automatic installs, for other folders and for exact versions. For a normal install, see [Installation](../guide/installation).

## Setup program

`milsi-setup` shows a menu. With these options it can also work without questions:

| Option | Meaning |
|--------|---------|
| `-y`, `--yes` | Uses the default answers and asks nothing |
| `--dir <folder>` | Installs into another folder |
| `--milsi-version <version>` | Installs an exact version instead of the latest |
| `--no-modify-path` | Does not change `PATH` |
| `--offline` | Installs the copy inside the setup file and uses no network |
| `--uninstall` | Removes Milsi. Other files in the folder stay |

For example, a silent install into another folder:

```powershell
milsi-setup-x86_64-pc-windows-msvc.exe --yes --dir D:\tools\milsi
```

If you used `--dir`, use the same `--dir` with `--uninstall`.

The setup program also exists for Linux: `milsi-setup-x86_64-unknown-linux-gnu` and `milsi-setup-aarch64-unknown-linux-gnu`.

## Install scripts

`install.ps1` and `install.sh` read environment variables:

| Variable | Meaning |
|----------|---------|
| `MILSI_YES` | `1` accepts all defaults without a menu |
| `MILSI_HOME` | The Milsi folder. The program goes to `bin` inside it. Default: `.milsi` in your home folder |
| `MILSI_VERSION` | `latest` or an exact version |
| `MILSI_NO_MODIFY_PATH` | `1` leaves `PATH` as it is |
| `MILSI_BASE_URL` | Another download address instead of the GitHub releases |
| `MILSI_TARGET` | Linux only. Forces a build, for example `aarch64-unknown-linux-gnu` |
| `MILSI_PROFILE` | Linux only. The shell profile that gets the `PATH` line |

::: code-group

```bash [Linux]
curl -fsSL https://raw.githubusercontent.com/MilsiOS/milsi/main/install.sh | MILSI_YES=1 bash
```

```powershell [Windows]
$env:MILSI_YES = "1"
irm https://raw.githubusercontent.com/MilsiOS/milsi/main/install.ps1 | iex
```

:::

## Changes to your system

| System | Program | PATH |
|--------|---------|------|
| Windows | `%USERPROFILE%\.milsi\bin\milsi.exe` | The `PATH` variable of your user |
| Linux | `~/.milsi/bin/milsi` | One line in `~/.bashrc`, `~/.zshrc` or `~/.profile`, depending on your shell |

The installers do not need administrator rights.

# Milsi

**Milsi** is a small, fast scripting language with a Rust-like syntax. It ships as one standalone binary, so you do not need Rust, Cargo or any dependencies. Download `milsi`, put it on your `PATH`, and start writing `.mls` programs.

Read the documentation at [milsios.github.io/milsi](https://milsios.github.io/milsi/) in English or [in Russian](https://milsios.github.io/milsi/ru/). Its source is in the `docs` folder: run `npm ci` and `npm run dev` there to see your changes.

## What is Milsi?

Milsi is an interpreted language with dynamic typing. It supports:

- Variables (`let`, `let mut`) and scopes
- Functions with parameters, return values and recursion
- Conditions (`if`/`else if`/`else`) and loops (`while`)
- String formatting with `{}` and concatenation with `+`
- Integer and float arithmetic, boolean operators
- Code at the top level and code inside `fn main()`
- Clear errors with file, line and column
- Full Unicode support: Cyrillic, Chinese, Arabic, emoji and any other script in identifiers, strings and comments

## Unicode and internationalization

Milsi works with Unicode at every level:

- **Identifiers** accept any Unicode letter: `let имя = "Алексей"`, `fn 计算() {}`, `let نتيجة = 10`
- **String literals** are UTF-8 with `\u{XXXX}` escapes: `print("\u{1F600}")` prints 😀
- **Emoji and complex symbols** work, including flags, accented letters and symbols with variation selectors
- **Diagnostics** point to the correct column even for multi-byte identifiers
- **Console output** switches to the UTF-8 code page (CP_UTF8) on Windows

Example:

```mls
let greeting = "Hello, world! 🌍"
let my_name = "Alexander"
print(greeting + " My name is " + my_name)

let reaction = "🚀 + 💻 = ❤️"
print(reaction)
```

## Installation

### Windows (setup program)

Download `milsi-setup-x86_64-pc-windows-msvc.exe` from the releases page and run it. It is a small native installer with a menu. It installs `milsi` to `%USERPROFILE%\.milsi\bin` and adds that folder to your user `PATH`.

The setup program asks you to pick one of these:

```
1) Proceed with standard installation (default - just press enter)
2) Customize installation
3) Cancel installation
```

The setup program has these options:

| Flag | Meaning |
|------|---------|
| `-y`, `--yes` | Use the default answers and ask no questions |
| `--dir <DIR>` | Install into another folder |
| `--milsi-version <VERSION>` | Install an exact version instead of the latest |
| `--no-modify-path` | Keep the `PATH` variable unchanged |
| `--offline` | Install the copy inside the setup file and use no network |
| `--uninstall` | Remove `milsi`; other files in the install folder stay |

If the download fails, the setup program installs the copy inside the file. So one file is enough to install `milsi`, even without a network connection.

To remove `milsi` later:

```powershell
milsi-setup.exe --uninstall
```

The setup program removes only the files that belong to `milsi`. If the install folder holds other files, the folder and its `PATH` entry stay.

### Windows (PowerShell script)

You can also use the script, for example in automation:

```powershell
irm https://raw.githubusercontent.com/MilsiOS/milsi/main/install.ps1 | iex
```

With **winget**:

```powershell
winget install Milsi.Milsi
```

Or install by hand: create a folder such as `C:\Users\<name>\bin`, copy `milsi-x86_64-pc-windows-msvc.exe` from the releases page into it as `milsi.exe`, then add the folder to `PATH`.

### Linux (x86_64, arm64)

Run the installer. It installs `milsi` to `~/.milsi/bin` and adds that folder to your `~/.profile`:

```bash
curl -fsSL https://raw.githubusercontent.com/MilsiOS/milsi/main/install.sh | sh
```

Or install by hand:

```bash
curl -fsSL https://github.com/MilsiOS/milsi/releases/latest/download/milsi-x86_64-unknown-linux-gnu -o milsi
chmod +x milsi
sudo mv milsi /usr/local/bin/
```

For arm64, use the `milsi-aarch64-unknown-linux-gnu` asset.

### Installer options

The installer shows a menu:

```
1) Proceed with standard installation (default - just press enter)
2) Customize installation
3) Cancel installation
```

Option 2 lets you change the install folder, pick an exact version, and turn off the `PATH` change.

The installer also reads these environment variables:

| Variable | Meaning |
|----------|---------|
| `MILSI_HOME` | Milsi home folder (default: `~/.milsi`) |
| `MILSI_VERSION` | `latest` or an exact version such as `0.3.0` |
| `MILSI_NO_MODIFY_PATH` | Set to `1` to skip the `PATH` change |
| `MILSI_YES` | Set to `1` to accept all defaults without a menu |
| `MILSI_BASE_URL` | Download source (default: `https://github.com/MilsiOS/milsi/releases`) |
| `MILSI_TARGET` | Force a target triplet on Linux, for example `aarch64-unknown-linux-gnu` |
| `MILSI_PROFILE` | Shell profile file that gets the `PATH` line (default: `.bashrc`, `.zshrc` or `.profile`) |

### Check the installation

```bash
milsi --version
```

The output looks like this: `{name} {version} ({commit} {date})`, where the date has the form `dd.mm.yy`:

```
milsi 0.3.0 (3acc79c0c 22.12.26)
```

If the command is not found, the terminal is older than the `PATH` change. Close it and open a new one. To keep a terminal that is already open, add the folder to `PATH` for this session only.

PowerShell:

```powershell
$env:Path = "$env:Path;$env:USERPROFILE\.milsi\bin"
```

cmd:

```
set PATH=%PATH%;%USERPROFILE%\.milsi\bin
```

### Uninstall

Windows:

```powershell
milsi-setup.exe --uninstall
```

Linux:

```bash
rm -rf ~/.milsi
# also remove the "# Milsi" block from ~/.profile
```

## First steps

Create a new project:

```bash
milsi new hello
cd hello
milsi run
```

The output is:

```
Hello, Milsi!
```

A project has two files:

```
hello/
├── milsi.yaml
└── src/
    └── main.mls
```

`src/main.mls` is your program. `milsi.yaml` is the project configuration.

## CI/CD and publishing

The project is built with GitHub Actions:

- **CI** (`.github/workflows/ci.yml`) runs on every `push` and `pull_request`. It checks formatting (`cargo fmt`), linting (`cargo clippy -D warnings`) and tests (`cargo test`) on Ubuntu and Windows.
- **Release** (`.github/workflows/release.yml`) runs when you push a `v*` tag. It builds standalone binaries for Linux (x86_64, aarch64) and Windows (x86_64, aarch64), creates a GitHub Release, and publishes `latest.json` for self-update.

### Security

Releases are published with the built-in `secrets.GITHUB_TOKEN`. No personal access token is needed. Never store a token in the source code.

## Update (self-update)

The `milsi self-update` command asks the GitHub API for the newest version:

```bash
milsi self-update --check   # only check for a new version
milsi self-update           # download and install the new version
```

The tool requests `https://api.github.com/repos/MilsiOS/milsi/releases/latest`, finds the asset for your OS and architecture, downloads it and replaces the current executable. On Windows the file is replaced through a temporary rename, which handles file locks.

## Code examples

### A simple script (code outside functions)

```mls
let name = "World"
print("Hello, {}!", name)

let version = 2026
if version > 2025 {
    print("Modern edition")
} else {
    print("Old edition")
}
```

### Strings and numbers

```mls
let price = 100
let discount = 10
let total = price - discount

print("Price: {} {}", total, "USD")
print("Total: " + total)
```

### Functions and recursion

```mls
fn factorial(n) {
    if n <= 1 {
        return 1
    }
    return n * factorial(n - 1)
}

print("5! = {}", factorial(5))
```

### Loops

```mls
let mut counter = 0
while counter < 5 {
    counter += 1
    print("Step {}", counter)
}
```

### Reading input

`input()` reads one line from the keyboard. `input("text")` first shows a prompt:

```mls
let name = input("What is your name? ")
print("Hello, {}!", name)

let age = int(input("How old are you? "))
print("Next year you are {}", age + 1)
```

`input()` returns a string without the line break. At the end of the input it returns an empty string. Use `int()` or `float()` to turn the text into a number.

### Arrays and built-in functions

```mls
let numbers = [3, 8, 1, 6]
print("First: {}", numbers[0])
print("Last: {}", numbers[-1])
print("Length: {}", len(numbers))
print("Sum of two: {}", numbers[0] + numbers[1])

let more = push(numbers, 10)
print("After push: {}", more)
print("Max: {}", max(3, 8))
```

Built-in functions: `print`, `input`, `len`, `type`, `str`, `int`, `float`, `bool`, `abs`, `sqrt`, `min`, `max`, `push`, `first`, `last`, `contains`.

### Entry point (`fn main`)

```mls
fn main() {
    let name = "Milsi"
    print("Hello, {}!", name)
}
```

Top-level code runs first, then `fn main()` runs once.

## CLI commands

| Command | Description |
|---------|-------------|
| `milsi new <name>` | Create a new project |
| `milsi run` | Check and run the project |
| `milsi run <file.mls>` | Run one source file, without a project |
| `milsi run -q` | Run without status messages |
| `milsi check` | Check the project without running it |
| `milsi check <file.mls>` | Check one source file |
| `milsi build` | Build an artifact in `target/milsi/` |
| `milsi fmt` | Format `src/main.mls` |
| `milsi doc` | Generate HTML docs in `target/doc/` |
| `milsi clean` | Remove the `target/` folder |
| `milsi self-update` | Update to the newest version |
| `milsi-setup --uninstall` | Remove the setup installation |
| `milsi --version` | Show the version |
| `milsi --help` | Show the help |

## Supported platforms

| OS | Architectures |
|----|---------------|
| Linux | x86_64, arm64 |
| Windows | x86_64/amd64 |

Every release has these files:

| File | Content |
|------|---------|
| `milsi-x86_64-unknown-linux-gnu` | Linux x86_64 program |
| `milsi-aarch64-unknown-linux-gnu` | Linux arm64 program |
| `milsi-x86_64-pc-windows-msvc.exe` | Windows x86_64 program |
| `milsi-setup-x86_64-pc-windows-msvc.exe` | Windows setup program |
| `milsi-setup-x86_64-unknown-linux-gnu` | Linux setup program |
| `milsi-setup-aarch64-unknown-linux-gnu` | Linux arm64 setup program |

The binaries are statically linked and need no runtime libraries.

## Editor support

The **Zed** editor has a syntax highlighting extension in `editors/zed/`. Install it with `zed: install dev extension`.

## License

MIT

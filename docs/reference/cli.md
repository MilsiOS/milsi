---
description: Every command and option of the milsi program.
---

# Command line

The `milsi` program has a command for each task. Run `milsi --help` to see the list in your terminal.

| Command | What it does |
|---------|--------------|
| [`milsi new`](#milsi-new) | Creates a project |
| [`milsi run`](#milsi-run) | Checks and runs a program |
| [`milsi check`](#milsi-check) | Checks a program without running it |
| [`milsi fmt`](#milsi-fmt) | Fixes the indentation |
| [`milsi build`](#milsi-build) | Writes a checked copy of the source |
| [`milsi doc`](#milsi-doc) | Writes an HTML page with your functions |
| [`milsi clean`](#milsi-clean) | Deletes the `target` folder |
| [`milsi self-update`](#milsi-self-update) | Installs the newest version |
| `milsi --version`, `milsi -v` | Shows the version |

`run`, `check`, `fmt`, `build`, `doc` and `clean` work on the project in the current folder. You can also run them from a subfolder: Milsi looks for `milsi.yaml` in the folders above.

## milsi new

```bash
milsi new <path>
```

Creates a folder with `milsi.yaml`, `src/main.mls` and `.gitignore`. The last part of the path is the project name. It must start with a Latin letter or `_`, and it can have Latin letters, digits, `_` and `-`. The folder must not exist yet.

| Option | Meaning |
|--------|---------|
| `--edition <edition>` | The language edition. The only one so far is `2026` |

## milsi run

```bash
milsi run
milsi run script.mls
```

Checks the program and runs it. Without a file it runs `src/main.mls` of the project.

| Option | Meaning |
|--------|---------|
| `-q`, `--quiet` | Shows only the output of the program and errors |

Status lines and errors go to the error stream, so `milsi run > result.txt` saves only the output of the program.

## milsi check

```bash
milsi check
milsi check script.mls
```

Looks for mistakes without running the program. It does not find mistakes that depend on values, such as a division by zero.

## milsi fmt

```bash
milsi fmt
```

Sets the indentation of `src/main.mls` to four spaces per level and removes spaces at the end of lines. The rest of the text stays as it is.

## milsi build

```bash
milsi build
```

Checks the project and writes two files to `target/milsi/`: a copy of the source with the name and version of the project, and `manifest.yaml` with a description of it.

::: info Not an executable file
`milsi build` does not make an `.exe` file. To run the result, you still need `milsi`.
:::

## milsi doc

```bash
milsi doc
```

Writes `target/doc/index.html`, a page with the functions of your project and the built-in functions.

## milsi clean

```bash
milsi clean
```

Deletes the `target` folder with everything in it.

## milsi self-update

```bash
milsi self-update
```

Downloads the newest release from GitHub and replaces the current program.

| Option | Meaning |
|--------|---------|
| `--check` | Only says if there is a new version |

## Exit codes

| Code | Meaning |
|------|---------|
| `0` | Everything worked |
| `1` | There was an error in the program, the project or the files |
| `2` | The command or an option is wrong |

This lets you use Milsi in scripts and in automatic checks:

```bash
milsi check && echo "No mistakes"
```

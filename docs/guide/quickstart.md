---
description: Create, change and check your first Milsi project.
---

# Quickstart

Create a project, change it, and see how Milsi reports a mistake. You need Milsi [installed](./installation) first.

<div class="steps">

### Create a project

```bash
milsi new hello
cd hello
```

This makes a folder with three files:

```text
hello/
├── .gitignore
├── milsi.yaml
└── src/
    └── main.mls
```

Your program is in `src/main.mls`. The project settings are in [`milsi.yaml`](../reference/manifest).

### Run it

```bash
milsi run
```

After the status lines you see the output of the program:

```text
Hello, Milsi!
```

### Change the program

Open `src/main.mls` in an editor and replace the text with this:

<<< ../../examples/arrays.mls

```output
All numbers: [3, 8, 1, 6]
First element: 3
Last element: 6
Length: 4
Total: 18
After push: [3, 8, 1, 6, 10]
Contains 8: true
Max: 8
```

Run `milsi run` again to see the new output.

### Make a mistake

Change `numbers[0]` to `number[0]` in line 3 and check the project without running it:

```bash
milsi check
```

Milsi shows where the unknown name is and what you can do about it:

```text
error: undefined variable `number`
 --> src/main.mls:3:28
  |
3 | print("First element: {}", number[0])
  |                            ^^^^^^ variable not found
  |
 = help: declare it first with `let number = ...`
```

Put the `s` back to fix it.

### Format the code

```bash
milsi fmt
```

This fixes the indentation of `src/main.mls`.

</div>

## Run one file without a project

A small script does not need a project. Save it with the `.mls` extension and give the file to `milsi run`:

```bash
milsi run script.mls
```

Add `-q` to hide the status lines and see only the output of the program.

## Next steps

- [Programs](../language/programs) explains what runs first and why.
- [Command line](../reference/cli) lists every command.

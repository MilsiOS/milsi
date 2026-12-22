---
description: Use Milsi with syntax highlighting in the Zed editor.
---

# Editor support

Milsi has a syntax highlighting extension for the Zed editor. In other editors you can write Milsi as plain text.

## Zed

The extension is in the Milsi repository, so you install it from a local copy:

<div class="steps">

### Get the repository

```bash
git clone https://github.com/MilsiOS/milsi
```

### Install the extension

In Zed, open the command palette and run `zed: install dev extension`. Choose the folder `editors/zed` inside the repository.

### Open a file

Open any file with the `.mls` extension. Zed now colors keywords, strings, numbers, functions and comments.

</div>

## Other editors

There is no extension for other editors yet. Because the syntax is close to Rust, the Rust mode of your editor gives a usable result: set it as the language for `.mls` files.

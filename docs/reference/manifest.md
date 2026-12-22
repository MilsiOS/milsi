---
description: The fields of the project file milsi.yaml.
---

# milsi.yaml

This file describes a project. `milsi new` creates it, and every project command reads it.

```yaml
project:
  name: "hello"
  version: "0.1.0"
  edition: "2026"

dependencies: {}
```

## Fields

| Field | Required | Meaning |
|-------|----------|---------|
| `project.name` | Yes | Starts with a Latin letter or `_`. Can have Latin letters, digits, `_` and `-` |
| `project.version` | Yes | The version of your project, with three numbers: `1.4.0` |
| `project.edition` | Yes | The language edition. Only `"2026"` exists |
| `dependencies` | No | Reserved for later versions |

A version can have a suffix, for example `1.0.0-beta.1`.

::: info Dependencies do nothing yet
Milsi reads the `dependencies` section but does not download or load anything. Leave it as `{}`.
:::

## Project layout

```text
hello/
├── milsi.yaml        project settings
├── src/
│   └── main.mls      your program
└── target/           files from build and doc
```

The program is always `src/main.mls`. A project has one source file, because Milsi cannot import other files yet. You can delete `target` at any time with `milsi clean`.

## Mistakes in the file

Milsi shows the line with the problem, as it does for code:

```text
error: unsupported edition `2030`
 --> milsi.yaml:4:3
  |
4 |   edition: "2030"
  |   ^^^^^^^^^^^^^^^ invalid configuration value
  |
 = help: use one of the supported editions: 2026
```

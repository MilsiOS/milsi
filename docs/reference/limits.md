---
description: What Milsi cannot do yet, and the fixed limits of the language.
---

# Limits

Milsi is a young language. This page lists what it cannot do yet, so that you do not have to search for it.

## Not in the language yet

| Missing | What to do now |
|---------|----------------|
| `for` loops | Use [`while` with a counter](../language/control-flow#while) |
| `items[0] = value` | [Build a new array](../language/arrays#change-an-element) |
| `text[0]` | Work with the whole string, or keep the parts in an array |
| Maps and structures | Use arrays in a fixed order |
| Imports | Keep the program in one file |
| Files and network | Send data through [the standard input](../language/input#input-from-a-file) and output |
| Catching errors | Check the value first, for example `if divisor != 0` |
| Functions as values | Call functions by name |

The `std` folder in the repository and the `dependencies` section in `milsi.yaml` are prepared for later versions. They do nothing now.

## Fixed limits

| Limit | Value |
|-------|-------|
| Smallest integer | `-9223372036854775808` |
| Greatest integer | `9223372036854775807` |
| Nested function calls | 64 |
| Source files in a project | 1 |

To suggest a feature, [open an issue](https://github.com/MilsiOS/milsi/issues) on GitHub.

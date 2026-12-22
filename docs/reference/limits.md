---
description: What Milsi cannot do yet, and the fixed limits of the language.
---

# Limits

Milsi is a young language. This page lists what it cannot do yet, so that you do not have to search for it.

## Not in the language yet

| Missing | What to do now |
|---------|----------------|
| Network access | Download the data with another tool, save it with `write_file`, then read it with `read_file` |
| Named structures | Use a [map](../language/types#maps) with string keys |
| Separate namespaces | `use` puts every file into one set of names, so give functions different names |
| Closures | Pass the values that a function needs as [parameters](../language/functions#parameters) |
| A value from `while` or `for` | Write the result into a variable that you declared with `mut` |

The `std` folder in the repository and the `dependencies` section in `milsi.yaml` are prepared for later versions. They do nothing now.

## Fixed limits

| Limit | Value |
|-------|-------|
| Smallest integer | `-9223372036854775808` |
| Greatest integer | `9223372036854775807` |
| Nested function calls | 64 |
| Values from one `range` call | `1000000` |

To suggest a feature, [open an issue](https://github.com/MilsiOS/milsi/issues) on GitHub.

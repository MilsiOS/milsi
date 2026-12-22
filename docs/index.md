---
description: Milsi is a small scripting language with a Rust-like syntax that ships as one executable file.
---

# Introduction

Milsi is a small scripting language with a Rust-like syntax. The whole toolchain is one executable file.

<<< ../examples/hello.mls

```output
Welcome to Milsi
Edition 2026
```

## Why Milsi

- **One file to install.** The `milsi` program runs, checks and formats your code, creates projects and updates itself. It needs no runtime and no other tools.
- **A syntax you can read at once.** Variables, functions, `if` and `while` look like Rust, but there are no types to declare and nothing to compile by hand.
- **Mistakes are found early.** Milsi checks the whole file before it runs a single line, so a misspelled name never stops a program halfway.
- **Any script in your code.** Names, strings and comments can use Cyrillic, Chinese, Arabic, emoji and everything else in Unicode.

## Errors that point at the problem

Every message shows the file, the line, the exact place and a way to fix it:

```mls
let count = 0
count += 1
```

```output
error: cannot assign to immutable variable `count`
 --> main.mls:2:1
  |
2 | count += 1
  | ^^^^^ variable is not declared as `mut`
  |
 = help: declare it with `let mut count = ...` or shadow it with a new `let` binding
```

## A longer example

This program works with a list of numbers. It uses variables, a loop and built-in functions:

<<< ../examples/arrays.mls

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

## Where to go next

- [Install Milsi](./guide/installation) on Windows or Linux.
- [Write your first project](./guide/quickstart) in five steps.
- [Learn the language](./language/programs), one topic per page.
- [Look up a built-in function](./reference/built-ins).

::: info Milsi is young
Some things that you may expect are not there yet, such as `for` loops and imports. The [Limits](./reference/limits) page lists them.
:::

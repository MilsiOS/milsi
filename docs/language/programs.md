---
description: How a Milsi program is structured, what runs first, and how to write comments.
---

# Programs

A Milsi program is a text file with the `.mls` extension. It holds statements and functions, and it can pull in other files.

## Code at the top level

Statements outside functions run from top to bottom. A small script needs nothing else:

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

```output
Hello, World!
Modern edition
```

## The main function

If the file has a function named `main`, Milsi calls it for you:

<<< ../../examples/main.mls

```output
Hello Milsi
```

`main` runs once, after all the top-level code:

<<< ../../examples/showcase.mls

```output
Top-level variable: 2026
Milsi starts
Top-level runs first, then main runs once
Top-level counter: 0
```

`main` is optional. It cannot take parameters, and Milsi ignores the value that it returns.

## Statements and lines

You do not need semicolons. Use them only to put several statements on one line:

```mls
let width = 4; let height = 3
print(width * height)
```

```output
12
```

Spaces and line breaks do not change the meaning of the code. The one exception is [`return`](./functions#return-a-value): its value must start on the same line.

## Comments

Milsi ignores everything after `//` on a line, and everything between `/*` and `*/`:

```mls
// The price is in cents.
let price = 1999 /* no discount yet */
print(price)
```

```output
1999
```

## Blocks

Braces group statements. A variable that you declare inside a block exists only until the closing brace:

```mls
let level = "outside"
{
    let level = "inside"
    print(level)
}
print(level)
```

```output
inside
outside
```

## Several files

`use` puts the code of another file in place of that line. Write it on its own line, usually at the top:

```text
use "lib.mls"

greet("Milsi")
```

The path is relative to the file that has the `use` line. The example above needs a file `lib.mls` next to it:

```text
fn greet(name) {
    print("Hello, {}", name)
}
```

The result is one program. All files share one set of names, so two files cannot define the same function. A file can use another file, and Milsi stops with an error if two files use each other.

## Checks before the start

Milsi reads the whole file before it runs the first line. It reports unknown names, wrong argument counts and changes to immutable variables, and it lists all of them at once. In this program the first line is correct, but it does not run:

```mls
print("Start")
print(total)
print(factorial(5))
```

```output
error: undefined variable `total`
 --> main.mls:2:7
  |
2 | print(total)
  |       ^^^^^ variable not found
  |
 = help: declare it first with `let total = ...`
error: undefined function `factorial`
 --> main.mls:3:7
  |
3 | print(factorial(5))
  |       ^^^^^^^^^^^^ function not found
  |
 = help: declare it with `fn factorial(...) { ... }` or check the spelling
```

Mistakes that depend on values, such as a division by zero, are reported when the program reaches them. See [Error messages](../reference/errors).

---
description: How to read Milsi errors, with the most common ones and how to fix them.
---

# Error messages

A Milsi error tells you what is wrong, where it is, and what you can do.

```mls
let limit = 10
print(limt)
```

```output
error: undefined variable `limt`
 --> main.mls:2:7
  |
2 | print(limt)
  |       ^^^^ variable not found
  |
 = help: declare it first with `let limt = ...`
```

1. The first line says what is wrong.
2. `main.mls:2:7` is the place: the file, line 2, column 7.
3. The `^` marks show the exact part of the line.
4. The `help` line suggests a fix. Here the real fix is to correct the spelling.

## Before and during the run

Milsi finds errors at two moments:

- **Before the start:** broken syntax, unknown names, wrong argument counts, changes to immutable variables. The program does not run at all. `milsi check` finds these too.
- **During the run:** wrong types, division by zero, an index outside an array. Everything up to that point has already run.

```mls
print("Before")
print(10 / 0)
print("After")
```

```output
Before
error: division by zero
 --> main.mls:2:7
  |
2 | print(10 / 0)
  |       ^^^^^^ the right operand is zero
  |
 = help: check the divisor before dividing
```

## Handling an error during the run

`try` and `catch` stop an error from ending the program. The name after `catch` holds the message of the error:

```mls
try {
    print(10 / 0)
} catch problem {
    print("We got an error: {}", problem)
}
print("The program goes on")
```

```output
We got an error: division by zero (check the divisor before dividing)
The program goes on
```

Only mistakes that appear during the run can be caught. A misspelled name or a wrong argument count stops the program before it starts. See [Programs](../language/programs#checks-before-the-start).

## Common errors

### Invalid format string

The braces and the arguments of `print` do not match:

```mls
print("Total:", 5)
```

```output
error: invalid format string: format string uses 0 placeholders, but 1 argument was provided
 --> main.mls:1:1
  |
1 | print("Total:", 5)
  | ^^^^^^^^^^^^^^^^^^ cannot format printed text
  |
 = help: match every `{}` placeholder with exactly one argument
```

Write `print("Total: {}", 5)`.

### Cannot apply an operator

The types do not fit the operator. Often a number is still text, for example after `input`:

```mls
let price = "20"
print(price * 2)
```

```output
error: operator `*` cannot be applied to string and integer
 --> main.mls:2:7
  |
2 | print(price * 2)
  |       ^^^^^^^^^ invalid operands for `*`
  |
 = help: use arithmetic operators only with integers or floats
```

Convert it first: `int(price) * 2`.

### Cannot compare

`<`, `<=`, `>` and `>=` need two numbers or two strings:

```mls
print("5" > 3)
```

```output
error: cannot compare string and integer with `>`
 --> main.mls:1:7
  |
1 | print("5" > 3)
  |       ^^^^^^^ incompatible operand types
  |
 = help: compare two numbers or two strings
```

### Maximum call depth

A function calls itself too many times, often because it never stops:

```mls
fn repeat(n) {
    return repeat(n + 1)
}

repeat(0)
```

```output
error: maximum call depth of 64 exceeded
 --> main.mls:2:12
  |
2 |     return repeat(n + 1)
  |            ^^^^^^^^^^^^^ too many nested function calls
  |
 = help: check for infinite recursion or reduce the recursion depth
```

### Unterminated string

The closing quote is missing. A string must end on the same line:

```mls
print("Hello)
```

```output
error: unterminated string literal
 --> main.mls:1:7
  |
1 | print("Hello)
  |       ^^^^^^^ string starts here
  |
 = help: add a closing `"` before the end of the line
```

## Report a wrong message

If a message is wrong or does not help, [open an issue](https://github.com/MilsiOS/milsi/issues). Add the code and the full text of the error.

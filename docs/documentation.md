---
description: The whole Milsi language on one page, from the first program to maps, files and errors.
---

# Documentation

Milsi is a small interpreted language for general use, with a syntax that looks like Rust. The whole toolchain is one executable file: `milsi` runs, checks, formats and builds your code, and it can update itself.

This page teaches the language in one place. Every topic also has its own page in the sidebar, with more examples.

## Install and start

Install Milsi with the installer from [the releases page](https://github.com/MilsiOS/milsi/releases) or with `milsi self-update` if it is already there. Then:

```bash
milsi new hello
cd hello
milsi run
```

The program is `src/main.mls`. You can also run one file without a project: `milsi run script.mls`.

## Your first program

```mls
let name = "World"
print("Hello, {}!", name)
```

```output
Hello, World!
```

Code at the top level runs from top to bottom. If the file has a function `main`, Milsi calls it after the top-level code.

## Variables

`let` makes a variable that keeps its value. Add `mut` to change it later:

```mls
let city = "Tomsk"
let mut visits = 0
visits += 1
print("{}: {}", city, visits)
```

```output
Tomsk: 1
```

A second `let` with the same name makes a new variable. Every variable needs a value when it is declared.

## Values and types

| Type | Examples |
|------|----------|
| `integer` | `7`, `-120` |
| `float` | `3.14`, `2.0` |
| `boolean` | `true`, `false` |
| `string` | `"text"` |
| `array` | `[1, "two", true]` |
| `map` | `{"name": "Ada", "age": 36}` |
| `function` | `double` |
| `unit` | `()` |

`type(value)` gives the name of the type. `int`, `float`, `bool` and `str` convert between types.

## Text

Strings sit in double quotes. `print` replaces each `{}` with the next argument:

```mls
print("{} + {} = {}", 2, 3, 2 + 3)
```

```output
2 + 3 = 5
```

`len` counts characters and `contains` looks for a part. A position in brackets gives one character:

```mls
let word = "Milsi"
print(len(word))
print(word[0] + word[-1])
```

```output
5
Mi
```

## Arrays

An array is a list of values. Indexes start at `0`, and a negative index counts from the end:

```mls
let mut numbers = [3, 8, 1, 6]
numbers[1] = 10
numbers = push(numbers, 5)
print(numbers)
print(numbers[-1])
```

```output
[3, 10, 1, 6, 5]
5
```

`push` returns a new array. To change the same array, declare it with `mut` and write to an index.

## Maps

A map keeps values under string keys, in the order you write them:

```mls
let mut person = {"name": "Ada", "age": 36}
person["age"] += 1
person["city"] = "London"
print(person["name"])
print(person)
print(len(person))
print(has(person, "city"))
```

```output
Ada
{"name": "Ada", "age": 37, "city": "London"}
3
true
```

`keys(map)` gives the keys as an array. A key that is not in the map is an error, so test it with `has` first.

## Conditions

The condition of an `if` must be a boolean. Braces are required:

```mls
let temperature = 12
if temperature > 25 {
    print("Hot")
} else if temperature > 10 {
    print("Warm")
} else {
    print("Cold")
}
```

```output
Warm
```

## Loops

`for` goes through an array or a string. `range(start, end)` makes an array of numbers:

```mls
let mut total = 0
for number in range(1, 4) {
    total += number
}
print(total)

for letter in "abc" {
    print(letter)
}
```

```output
6
a
b
c
```

`while` repeats while its condition is `true`. `break` leaves the loop and `continue` starts the next round:

```mls
let mut left = 3
while left > 0 {
    print(left)
    left -= 1
}
```

```output
3
2
1
```

## Functions

```mls
fn area(width, height) {
    return width * height
}

fn greet(name) {
    print("Hello, {}!", name)
}

print(area(4, 5))
greet("Milsi")
```

```output
20
Hello, Milsi!
```

A function without `return` gives `()`. A call must have exactly as many arguments as the function has parameters. Calls can nest up to 64 levels.

A function name without `(` is a value, so you can keep it in a variable or pass it on:

```mls
fn double(value) {
    return value * 2
}

let twice = double
print(twice(21))
```

```output
42
```

## Several files

`use "lib.mls"` puts the code of another file in place of that line. The path is relative to the file with the line. All files share one set of names.

## Errors

Milsi reads the whole program before it runs. Unknown names, wrong argument counts and changes to immutable variables stop it at once, and every mistake is listed together:

```mls
let score = 10
score = 15
```

```output
error: cannot assign to immutable variable `score`
 --> main.mls:2:1
  |
2 | score = 15
  | ^^^^^ variable is not declared as `mut`
  |
 = help: declare it with `let mut score = ...` or shadow it with a new `let` binding
```

Mistakes that depend on values appear when the program reaches them. `try` and `catch` keep the program alive and give you the message:

```mls
try {
    print(10 / 0)
} catch problem {
    print("Error: {}", problem)
}
```

```output
Error: division by zero (check the divisor before dividing)
```

## Files

`read_file`, `write_file`, `append_file` and `exists` work with text files. A relative path starts in the folder where you run `milsi`.

```text
write_file("notes.txt", "first line\n")
append_file("notes.txt", "second line\n")
print(read_file("notes.txt"))
```

## Built-in functions

| Function | What it does |
|----------|--------------|
| `print(value, ...)` | Shows a line |
| `input(prompt)` | Reads one line from the keyboard |
| `len(value)` | Length of a string, an array or a map |
| `type(value)` | The name of the type |
| `str`, `int`, `float`, `bool` | Convert a value |
| `abs`, `sqrt`, `min`, `max` | Numbers |
| `push(array, value)` | A new array with the value at the end |
| `first`, `last` | Ends of an array |
| `contains(text, part)` | Search in a string or an array |
| `range(start, end, step)` | An array of numbers |
| `keys(map)`, `has(map, key)` | Keys of a map |
| `read_file`, `write_file`, `append_file`, `exists` | Files |

The [built-in functions reference](./reference/built-ins) explains every one.

## Command line

| Command | What it does |
|---------|--------------|
| `milsi new <path>` | Creates a project |
| `milsi run` | Checks and runs the program |
| `milsi check` | Checks without running |
| `milsi fmt` | Fixes the indentation |
| `milsi build` | Writes a checked copy of the source |
| `milsi doc` | Writes an HTML page with your functions |
| `milsi clean` | Deletes the `target` folder |
| `milsi self-update` | Installs the newest version |

## Where to go next

- [Installation](./guide/installation) and [Quickstart](./guide/quickstart).
- Every language topic, one page each, in the sidebar.
- [Error messages](./reference/errors) and [Limits](./reference/limits).

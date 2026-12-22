---
description: Ask the user for text and numbers with input.
---

# Reading input

`input` reads one line from the keyboard and returns it as a string.

```mls
let name = input("What is your name? ")
print("Hello, {}!", name)
```

A run looks like this:

```text
What is your name? Anna
Hello, Anna!
```

The text in the parentheses is a prompt. It is optional, and it must be a string.

## Read a number

`input` always returns a string. Convert it with `int` or `float`:

<<< ../../examples/input.mls

A run looks like this:

```text
What is your name? Anna
Hello, Anna!
Type a number: 21
Double of 21 is 42
Next number: 1
Next number: 2
Next number: 3
Sum: 6
```

If the line is not a number, `int` stops the program with an error. Milsi has no way to catch an error yet.

## Read until the user is done

This program adds numbers until it gets an empty line:

```mls
let mut total = 0
let mut line = input("Number: ")

while line != "" {
    total += int(line)
    line = input("Number: ")
}

print("Total: {}", total)
```

## Input from a file

When the input comes from a file, `input` returns one line after another. At the end it returns an empty string, so the loop above works here too:

```bash
milsi run -q sum.mls < numbers.txt
```

In PowerShell, use a pipe:

```powershell
Get-Content numbers.txt | milsi run -q sum.mls
```

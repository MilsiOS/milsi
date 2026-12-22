---
description: Write text, print values with placeholders, and use special characters.
---

# Strings and printing

A string is text between double quotes. `print` shows it on the screen.

```mls
print("Hello")
```

```output
Hello
```

## Placeholders

`print` replaces each `{}` with the next argument:

<<< ../../examples/formatting.mls

```output
Language: Milsi
Year: 2026
Pi: 3.14159
Stable: true
Escaped braces: {} around Milsi
Concatenation: Milsi 2026
```

The number of `{}` and the number of arguments must match. To print a brace itself, write it twice, as in <code v-pre>"{{}}"</code>.

::: tip Printing text that you did not write
The first string in `print` is always a template. If it comes from a variable or from `input`, it can have braces in it, and then the program stops with an error. Write `print("{}", text)` instead of `print(text)`.
:::

## Print one value

With one argument of another type, `print` shows the value as it is:

```mls
print(42)
print([1, 2, 3])
print(2 > 1)
```

```output
42
[1, 2, 3]
true
```

## Join strings

Use `+`. The other side can have any type:

```mls
let price = 100
let discount = 10
let total = price - discount

print("Price: {} {}", total, "USD")
print("Total: " + total)
```

```output
Price: 90 USD
Total: 90
```

## Special characters

| Write | To get |
|-------|--------|
| `\n` | A new line |
| `\t` | A tab |
| `\r` | A carriage return |
| `\"` | A double quote |
| `\'` | A single quote |
| `\\` | A backslash |
| `\0` | The zero character |
| `\{`, `\}` | A brace. In `print` you still have to double it |
| `\u{1F680}` | The character with this Unicode number |

```mls
print("Name:\tAnna\nSays:\t\"Hi\"")
print("\u{1F680}")
```

```output
Name:	Anna
Says:	"Hi"
🚀
```

A string must end on the line where it starts. For text with several lines, use `\n`.

## Length and search

`len` counts characters, not bytes. `contains` looks for a part of the text:

```mls
print(len("привет"))
print(contains("keyboard", "board"))
```

```output
6
true
```

Some emoji consist of several characters, so `len` can be greater than 1 for one picture.

## One character

Put the position in brackets. The first character has index `0`, and a negative index counts from the end:

```mls
let word = "Milsi"
print(word[0])
print(word[-1])
print(word[0] + word[1])
```

```output
M
i
Mi
```

The result is a string of one character, so you can join it with other strings.

A string does not change character by character. You cannot write `word[0] = "W"`. Build a new string instead:

```mls
let mut changed = ""
for letter in "Milsi" {
    if letter == "M" {
        changed += "W"
    } else {
        changed += letter
    }
}
print(changed)
```

```output
Wilsi
```

An index outside the text stops the program:

```mls
let word = "Milsi"
print(word[5])
```

```output
error: index 5 is out of bounds for a string of length 5
 --> main.mls:2:12
  |
2 | print(word[5])
  |            ^ index outside the string
  |
 = help: valid indexes are 0 to 4
```

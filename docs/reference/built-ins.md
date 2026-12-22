---
description: All 16 built-in functions of Milsi, with their arguments, results and examples.
---

# Built-in functions

These 16 functions are always available. You do not import anything, and you cannot replace them.

| Function | What it does |
|----------|--------------|
| [`print`](#print) | Shows text or a value |
| [`input`](#input) | Reads one line from the keyboard |
| [`len`](#len) | Counts characters or elements |
| [`type`](#type) | Names the type of a value |
| [`str`](#str) | Converts to a string |
| [`int`](#int) | Converts to an integer |
| [`float`](#float) | Converts to a float |
| [`bool`](#bool) | Converts to a boolean |
| [`abs`](#abs) | Removes the minus sign |
| [`sqrt`](#sqrt) | Square root |
| [`min`](#min) | The smaller of two numbers |
| [`max`](#max) | The greater of two numbers |
| [`push`](#push) | Adds an element to an array |
| [`first`](#first) | The first element of an array |
| [`last`](#last) | The last element of an array |
| [`contains`](#contains) | Looks for text or an element |

## Input and output

### print

`print(template, ...)` or `print(value)`

Shows one line. If the first argument is a string, each `{}` in it is replaced with the next argument. The number of `{}` must match the number of arguments. Write <code v-pre>{{</code> and <code v-pre>}}</code> for braces.

If the first argument is not a string, it must be the only one.

```mls
print("{} + {} = {}", 2, 3, 2 + 3)
print([1, 2])
```

```output
2 + 3 = 5
[1, 2]
```

### input

`input()` or `input(prompt)`

Shows the prompt, reads one line and returns it as a string without the line break. At the end of the input it returns an empty string. See [Reading input](../language/input).

```mls
let color = input("Color: ")
```

## Values and types

### len

`len(value)`

Returns the number of characters in a string or the number of elements in an array.

```mls
print(len("Milsi"))
print(len([10, 20, 30]))
```

```output
5
3
```

### type

`type(value)`

Returns the name of the type as a string: `integer`, `float`, `boolean`, `string`, `array` or `unit`.

```mls
print(type(2.5))
```

```output
float
```

### str

`str(value)`

Returns the text that `print` shows for this value.

```mls
print(len(str(12345)))
```

```output
5
```

### int

`int(value)`

Accepts a number, a boolean or a string. A float loses its fraction. `true` becomes `1` and `false` becomes `0`. A string must hold only a whole number, without spaces.

```mls
print(int("42"))
print(int(-3.9))
print(int(true))
```

```output
42
-3
1
```

### float

`float(value)`

Accepts a number, a boolean or a string. Use it when you need a division with a fraction.

```mls
print(float("2.5") * 2)
print(float(7) / 2)
```

```output
5
3.5
```

### bool

`bool(value)`

Accepts an integer, a boolean, or one of the strings `"true"` and `"false"`. The integer `0` becomes `false`, every other integer becomes `true`. Floats are not accepted.

```mls
print(bool(0))
print(bool("true"))
```

```output
false
true
```

## Numbers

### abs

`abs(number)`

Returns the number without its minus sign. The type stays the same.

```mls
print(abs(-4))
print(abs(-2.5))
```

```output
4
2.5
```

### sqrt

`sqrt(number)`

Returns the square root as a float. A negative number is an error.

```mls
print(sqrt(16))
print(sqrt(2))
```

```output
4
1.4142135623730951
```

### min

`min(a, b)`

Returns the smaller of two numbers. You can mix integers and floats.

```mls
print(min(3, 8))
print(min(1, 0.5))
```

```output
3
0.5
```

### max

`max(a, b)`

Returns the greater of two numbers.

```mls
print(max(3, 8))
```

```output
8
```

## Arrays and search

### push

`push(array, value)`

Returns a new array with the value at the end. The old array does not change.

```mls
let small = [1, 2]
let big = push(small, 3)
print("{} {}", small, big)
```

```output
[1, 2] [1, 2, 3]
```

### first

`first(array)`

Returns the first element, or `()` if the array is empty.

```mls
print(first([7, 8, 9]))
print(first([]))
```

```output
7
()
```

### last

`last(array)`

Returns the last element, or `()` if the array is empty.

```mls
print(last([7, 8, 9]))
```

```output
9
```

### contains

`contains(text, part)` or `contains(array, value)`

Returns `true` if the string has this part, or if the array has an equal element. Capital and small letters are different.

```mls
print(contains("keyboard", "key"))
print(contains("keyboard", "Key"))
print(contains([1, 2, 3], 2))
```

```output
true
false
true
```

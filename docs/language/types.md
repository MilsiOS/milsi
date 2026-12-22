---
description: The six kinds of values in Milsi and how to convert between them.
---

# Types

Every value has a type, but you never write it. Milsi finds the type when the program runs.

| Type | Examples | Notes |
|------|----------|-------|
| `integer` | `7`, `-120` | A whole number of 64 bits |
| `float` | `3.14`, `2.0` | A number with a fraction |
| `boolean` | `true`, `false` | The result of a comparison |
| `string` | `"text"` | Any Unicode text |
| `array` | `[1, "two", true]` | A list of any values |
| `unit` | `()` | "No value", for example from a function without `return` |

Use [`type`](../reference/built-ins#type) to see the type of a value:

```mls
print(type(7))
print(type(3.14))
print(type("text"))
print(type([1, 2]))
```

```output
integer
float
string
array
```

## Integers

An integer can be from `-9223372036854775808` to `9223372036854775807`. A result outside this range is an error, not a wrong number:

```mls
print(9223372036854775807 + 1)
```

```output
error: integer overflow in `+`
 --> main.mls:1:7
  |
1 | print(9223372036854775807 + 1)
  |       ^^^^^^^^^^^^^^^^^^^^^^^ value is outside the 64-bit integer range
  |
 = help: use floating-point values or smaller operands
```

## Floats

A float needs digits on both sides of the point: `0.5`, not `.5`. When a float has no fraction, Milsi prints it without the point:

```mls
print(0.5 + 0.25)
print(1.5 + 1.5)
print(type(1.5 + 1.5))
```

```output
0.75
3
float
```

## Booleans

Conditions must be `true` or `false`. Numbers and strings do not count as true or false, so write the comparison:

```mls
let items = 3
if items > 0 {
    print("There is something here")
}
```

```output
There is something here
```

## Convert between types

| Function | Accepts | Result |
|----------|---------|--------|
| [`int`](../reference/built-ins#int) | number, boolean, string | Cuts the fraction: `int(3.9)` is `3` |
| [`float`](../reference/built-ins#float) | number, boolean, string | `float("2.5")` is `2.5` |
| [`bool`](../reference/built-ins#bool) | integer, boolean, string | `0` is `false`, other integers are `true` |
| [`str`](../reference/built-ins#str) | any value | The text that `print` would show |

```mls
print(int("40") + 2)
print(int(3.9))
print(str(7) + "7")
print(bool("true"))
```

```output
42
3
77
true
```

If the text is not a number, the program stops with an error. Spaces count too: `int("4 ")` does not work.

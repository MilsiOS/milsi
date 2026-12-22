---
description: Arithmetic, comparison, logic and assignment operators, and the order in which they run.
---

# Operators

Milsi has the usual operators for numbers, comparisons and logic.

## Arithmetic

| Operator | Meaning | Example | Result |
|----------|---------|---------|--------|
| `+` | Add, or join text | `2 + 3` | `5` |
| `-` | Subtract, or negate | `2 - 3` | `-1` |
| `*` | Multiply | `2 * 3` | `6` |
| `/` | Divide | `7 / 2` | `3` |
| `%` | Remainder | `7 % 2` | `1` |

Two integers give an integer, and a division cuts the fraction. If one side is a float, the result is a float:

```mls
print(7 / 2)
print(-7 / 2)
print(7.0 / 2)
print(1 + 0.5)
```

```output
3
-3
3.5
1.5
```

The remainder has the sign of the left side: `-7 % 3` is `-1`. A division by zero is an error for integers and for floats.

## Join text

If one side of `+` is a string, Milsi turns the other side into text and joins them. The operator works from left to right:

```mls
print("Total: " + 5)
print(1 + 2 + " apples")
print("Sum: " + 1 + 2)
print("Sum: " + (1 + 2))
```

```output
Total: 5
3 apples
Sum: 12
Sum: 3
```

## Comparison

| Operator | Meaning |
|----------|---------|
| `==` | Equal |
| `!=` | Not equal |
| `<` | Less |
| `<=` | Less or equal |
| `>` | Greater |
| `>=` | Greater or equal |

You can check any two values with `==` and `!=`. Values of different types are not equal, but an integer and a float with the same value are. Arrays are equal if all their elements are equal.

The other four need two numbers or two strings. Strings are compared character by character, by Unicode number, so capital letters come before small ones:

```mls
print(1 == 1.0)
print("1" == 1)
print([1, 2] == [1, 2])
print("apple" < "banana")
print("Zebra" < "apple")
```

```output
true
false
true
true
true
```

## Logic

`&&` means "and", `||` means "or", `!` means "not". They work only with booleans.

`&&` and `||` skip the right side if the left side already gives the answer. This makes checks like the next one safe:

```mls
let numbers = []
if len(numbers) > 0 && numbers[0] > 10 {
    print("Starts with a big number")
} else {
    print("Empty, or starts with a small number")
}
```

```output
Empty, or starts with a small number
```

## Assignment

| Operator | Same as |
|----------|---------|
| `a = b` | |
| `a += b` | `a = a + b` |
| `a -= b` | `a = a - b` |
| `a *= b` | `a = a * b` |
| `a /= b` | `a = a / b` |
| `a %= b` | `a = a % b` |

The variable on the left must be declared with `let mut`. `+=` also joins text:

```mls
let mut line = "a"
line += "b"
line += 1
print(line)
```

```output
ab1
```

## Order

Operators higher in this list run first. Operators on one line run from left to right:

1. `a[0]`, `call()`
2. `-a`, `!a`
3. `*`, `/`, `%`
4. `+`, `-`
5. `<`, `<=`, `>`, `>=`
6. `==`, `!=`
7. `&&`
8. `||`
9. `=`, `+=`, `-=`, `*=`, `/=`, `%=`

Use parentheses to change the order: `(1 + 2) * 3` is `9`.

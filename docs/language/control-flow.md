---
description: Choose with if and else, and repeat with for and while.
---

# Control flow

Use `if` to choose what runs, `for` to go through values, and `while` to repeat while a condition holds.

## if and else

The condition has no parentheses, and the braces are required:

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

The condition must be a boolean. Milsi does not turn a number or a string into `true`:

```mls
let count = 3
if count {
    print("Not empty")
}
```

```output
error: condition must be a boolean, found integer
 --> main.mls:2:4
  |
2 | if count {
  |    ^^^^^ boolean condition expected
  |
 = help: use a comparison such as `value > 0`
```

`if` is a statement, not a value, so `let x = if ...` does not work.

## for

`for` repeats a block for each element of an array or each character of a string:

```mls
for number in [1, 2, 3] {
    print(number * 2)
}
```

```output
2
4
6
```

```mls
for letter in "Milsi" {
    print(letter)
}
```

```output
M
i
l
s
i
```

[`range`](../reference/built-ins#range) makes an array of numbers. The first number is included, the second is not:

```mls
for step in range(0, 5, 2) {
    print("Step {}", step)
}
```

```output
Step 0
Step 2
Step 4
```

The loop variable is new on each round and read-only. To keep a result, write it into a variable that you declared with `mut`:

```mls
let mut total = 0
for number in [1, 2, 3] {
    total += number
}
print(total)
```

```output
6
```

## while

`while` repeats a block as long as the condition is `true`:

```mls
let mut counter = 0
while counter < 5 {
    counter += 1
    print("Step {}", counter)
}
```

```output
Step 1
Step 2
Step 3
Step 4
Step 5
```

Use `while` when you do not know the number of rounds, for example when you read lines of input until one of them is empty.

## break and continue

`break` leaves the loop. `continue` skips the rest of the block and starts the next round:

<<< ../../examples/control_flow.mls

```output
1 is odd
2 is even
4 is even
5 is odd
6 is even
```

Both work in `for` and in `while`, and both act on the innermost loop.

::: tip Before you write continue
In a `while` loop, change the counter before `continue`, as in the example. Otherwise the loop repeats with the same value forever. To stop such a program, press `Ctrl+C`.
:::

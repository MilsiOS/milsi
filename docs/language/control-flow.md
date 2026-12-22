---
description: Choose with if and else, and repeat with while, break and continue.
---

# Control flow

Use `if` to choose what runs and `while` to repeat it.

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

Milsi has no `for` loop yet. Use `while` with a counter, as in this example.

## break and continue

`break` leaves the loop. `continue` skips the rest of the block and checks the condition again:

<<< ../../examples/control_flow.mls

```output
1 is odd
2 is even
4 is even
5 is odd
6 is even
```

Both act on the innermost loop.

::: tip Before you write continue
Change the counter before `continue`, as in the example. Otherwise the loop repeats with the same value forever. To stop such a program, press `Ctrl+C`.
:::

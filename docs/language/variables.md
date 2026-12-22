---
description: Declare variables with let and let mut, reuse names, and understand scopes.
---

# Variables

Declare a variable with `let`. It keeps its first value unless you add `mut`.

```mls
let city = "Tomsk"
let year = 2026
print("{}, {}", city, year)
```

```output
Tomsk, 2026
```

Every variable needs a value at once. There is no `let name` without `=`.

## Variables that change

Add `mut` if the value must change later:

```mls
let mut score = 10
score = 15
score += 5
print(score)
```

```output
20
```

Without `mut`, an assignment is an error. Milsi finds it before the program starts:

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

A mutable variable can also change its type. `score = "none"` is fine.

## Use a name again

A second `let` with the same name makes a new variable. The old one is no longer visible:

```mls
let answer = "42"
let answer = int(answer) + 1
print(answer)
```

```output
43
```

## Scopes

A variable is visible from its declaration to the end of the block that it is in. Code inside a block can read and change the variables around it:

```mls
let mut total = 0
{
    let bonus = 5
    total += bonus
}
print(total)
```

```output
5
```

## Variables and functions

A function can use the variables of the top level, also when they are declared below it. They must have a value when the call happens:

```mls
let mut visits = 0

fn visit() {
    visits += 1
}

visit()
visit()
print("Visits: {}", visits)
```

```output
Visits: 2
```

A function cannot see the variables of the function that called it. Pass them as [parameters](./functions#parameters).

## Names

A name starts with a letter or `_`. After that it can also have digits. Letters of any script work:

```mls
let имя = "Алексей"
let год = 2026
print("{} {}", имя, год)
```

```output
Алексей 2026
```

These words belong to the language and cannot be names: `fn`, `let`, `mut`, `if`, `else`, `while`, `for`, `in`, `try`, `catch`, `use`, `return`, `break`, `continue`, `true`, `false`.

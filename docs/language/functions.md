---
description: Write functions with parameters and return values, and use recursion.
---

# Functions

Declare a function with `fn`, a name, its parameters and a block.

```mls
fn factorial(n) {
    if n <= 1 {
        return 1
    }
    return n * factorial(n - 1)
}

print("5! = {}", factorial(5))
```

```output
5! = 120
```

You can call a function above the place where it is declared.

## Parameters

A call must have exactly as many arguments as the function has parameters. Milsi checks this before the program starts:

```mls
fn area(width, height) {
    return width * height
}

print(area(4))
```

```output
error: function `area` expects 2 arguments, but 1 was provided
 --> main.mls:5:7
  |
5 | print(area(4))
  |       ^^^^^^^ wrong number of arguments
  |
 = help: function signature: `area(width, height)`
```

Parameters are immutable. To change one, make a mutable copy:

```mls
fn countdown(start) {
    let mut left = start
    while left > 0 {
        print(left)
        left -= 1
    }
}

countdown(2)
```

```output
2
1
```

A function gets a copy of each argument. It cannot change the variable of the caller.

## Return a value

`return` ends the function and gives a value back. A function without `return` gives `()`:

```mls
fn sign(number) {
    if number < 0 {
        return "negative"
    }
    return "zero or positive"
}

fn hello() {
    print("Hello")
}

print(sign(-5))
print(hello())
```

```output
negative
Hello
()
```

The value must start on the same line as `return`. If the line ends after `return`, the function gives `()`:

```mls
fn broken() {
    return
    5
}

print(broken())
```

```output
()
```

To return several values, return an [array](./arrays).

## Recursion

A function can call itself, as `factorial` does at the top of this page. Calls can be nested up to 64 levels deep. A deeper call stops the program, so use `while` for long repetitions.

## Functions as values

A function name without `(` is a value. Keep it in a variable, give it to another function, or put it in an array:

```mls
fn double(value) {
    return value * 2
}

fn apply(function, value) {
    return function(value)
}

let twice = double
print(twice(5))
print(apply(double, 5))
print(apply(twice, 2))
```

```output
10
10
4
```

Built-in functions work the same way:

```mls
let show = print
show("Hello")
```

```output
Hello
```

A function value does not keep the variables around it. It runs with the values that you pass to it.

## Rules for names

- Two functions cannot have the same name.
- A [built-in function](../reference/built-ins) cannot be replaced.
- Functions can be declared only at the top level, not inside another function or a block.

---
description: Store lists of values, read and change elements by index, and go through an array.
---

# Arrays

An array is a list of values in square brackets. The values can have different types.

<<< ../../examples/arrays.mls

```output
All numbers: [3, 8, 1, 6]
First element: 3
Last element: 6
Length: 4
Total: 18
After push: [3, 8, 1, 6, 10]
Contains 8: true
Max: 8
```

## Read an element

The first element has the index `0`. A negative index counts from the end, so `numbers[-1]` is the last one.

An index outside the array is an error:

```mls
let numbers = [3, 8, 1, 6]
print(numbers[4])
```

```output
error: index 4 is out of bounds for an array of length 4
 --> main.mls:2:15
  |
2 | print(numbers[4])
  |               ^ index outside the array
  |
 = help: valid indexes are 0 to 3
```

[`first`](../reference/built-ins#first) and [`last`](../reference/built-ins#last) are safe for an empty array. They return `()`.

## Change an element

To change one element, the array must be mutable. Put the index on the left of `=`:

```mls
let mut numbers = [3, 8, 1, 6]
numbers[0] = 5
numbers[1] += 10
numbers[-1] = 9
print(numbers)
```

```output
[5, 18, 1, 9]
```

The rules are the same as for a variable. With `let` and no `mut`, Milsi stops before the program starts:

```mls
let numbers = [3, 8, 1, 6]
numbers[0] = 5
```

```output
error: cannot change an element of immutable variable `numbers`
 --> main.mls:2:1
  |
2 | numbers[0] = 5
  | ^^^^^^^ variable is not declared as `mut`
  |
 = help: declare it with `let mut numbers = ...`
```

The same syntax writes into a [map](./types#maps).

## Add an element

`push` does not change the array. It returns a new one with the value at the end. To add to the same variable, store the result in it:

```mls
let mut numbers = [3, 8, 1, 6]
numbers = push(numbers, 10)
print(numbers)
```

```output
[3, 8, 1, 6, 10]
```

## Go through an array

`for` gives you each element in order. You do not need an index:

```mls
let numbers = [3, 8, 1, 6]
for number in numbers {
    print("Number: {}", number)
}
```

```output
Number: 3
Number: 8
Number: 1
Number: 6
```

Use [`range`](../reference/built-ins#range) when you need the position too:

```mls
let names = ["Ada", "Grace"]
for index in range(0, len(names)) {
    print("{}: {}", index, names[index])
}
```

```output
0: Ada
1: Grace
```

## Arrays in arrays

Use one index after the other:

```mls
let grid = [[1, 2, 3], [4, 5, 6]]
print(grid[1][2])
```

```output
6
```

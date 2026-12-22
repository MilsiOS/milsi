---
description: Store lists of values, read elements by index, and add new ones.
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

Use `while` with an index that goes from `0` to `len(numbers)`:

```mls
let numbers = [3, 8, 1, 6]
let mut index = 0
while index < len(numbers) {
    print("{}: {}", index, numbers[index])
    index += 1
}
```

```output
0: 3
1: 8
2: 1
3: 6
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

## Change an element

You cannot write `numbers[0] = 5` yet. Build a new array instead:

```mls
fn with_value(items, position, value) {
    let mut result = []
    let mut index = 0
    while index < len(items) {
        if index == position {
            result = push(result, value)
        } else {
            result = push(result, items[index])
        }
        index += 1
    }
    return result
}

print(with_value([1, 2, 3], 0, 5))
```

```output
[5, 2, 3]
```

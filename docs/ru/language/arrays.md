---
description: Как хранить списки значений, читать элементы по индексу и добавлять новые.
---

# Массивы

Массив — это список значений в квадратных скобках. Значения могут быть разных типов.

<<< ../../../examples/arrays.mls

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

## Прочитать элемент {#read-an-element}

У первого элемента индекс `0`. Отрицательный индекс считает с конца, поэтому `numbers[-1]` — последний элемент.

Индекс за границами массива — это ошибка:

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

[`first`](../reference/built-ins#first) и [`last`](../reference/built-ins#last) безопасны и для пустого массива: они вернут `()`.

## Добавить элемент {#add-an-element}

`push` не меняет массив, а возвращает новый, с добавленным в конец значением. Чтобы дополнить ту же переменную, сохраните результат в неё:

```mls
let mut numbers = [3, 8, 1, 6]
numbers = push(numbers, 10)
print(numbers)
```

```output
[3, 8, 1, 6, 10]
```

## Пройти по массиву {#go-through-an-array}

Используйте `while` с индексом, который растёт от `0` до `len(numbers)`:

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

## Массивы в массивах {#arrays-in-arrays}

Пишите индексы один за другим:

```mls
let grid = [[1, 2, 3], [4, 5, 6]]
print(grid[1][2])
```

```output
6
```

## Изменить элемент {#change-an-element}

Написать `numbers[0] = 5` пока нельзя. Вместо этого соберите новый массив:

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

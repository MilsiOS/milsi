---
description: Как хранить списки значений, читать и менять элементы по индексу и перебирать массив.
---

# Массивы

Массив — это список значений в квадратных скобках. Значения могут быть разных типов.

```mls
let numbers = [3, 8, 1, 6]
print("Все числа: {}", numbers)
print("Первый элемент: {}", numbers[0])
print("Последний элемент: {}", numbers[-1])
print("Длина: {}", len(numbers))

let mut total = 0
let mut index = 0
while index < len(numbers) {
    total += numbers[index]
    index += 1
}
print("Сумма: {}", total)

let added = push(numbers, 10)
print("После push: {}", added)
print("Содержит 8: {}", contains(numbers, 8))
print("Максимум: {}", max(3, 8))
```

```output
Все числа: [3, 8, 1, 6]
Первый элемент: 3
Последний элемент: 6
Длина: 4
Сумма: 18
После push: [3, 8, 1, 6, 10]
Содержит 8: true
Максимум: 8
```

## Прочитать элемент {#read-an-element}

У первого элемента индекс `0`. Отрицательный индекс считает с конца, поэтому `numbers[-1]` — последний элемент.

Индекс за пределами массива — ошибка:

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

[`first`](../reference/built-ins#first) и [`last`](../reference/built-ins#last) безопасны для пустого массива: они возвращают `()`.

## Изменить элемент {#change-an-element}

Чтобы изменить один элемент, массив должен быть изменяемым. Индекс пишут слева от `=`:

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

Правила те же, что для переменной. С `let` без `mut` Milsi остановится до запуска программы:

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

Так же записывают значения в [словарь](./types#maps).

## Добавить элемент {#add-an-element}

`push` не меняет массив, а возвращает новый, со значением в конце. Чтобы добавить в тот же массив, сохраните результат в него:

```mls
let mut numbers = [3, 8, 1, 6]
numbers = push(numbers, 10)
print(numbers)
```

```output
[3, 8, 1, 6, 10]
```

## Перебрать массив {#go-through-an-array}

`for` даёт каждый элемент по порядку, индекс не нужен:

```mls
let numbers = [3, 8, 1, 6]
for number in numbers {
    print("Число: {}", number)
}
```

```output
Число: 3
Число: 8
Число: 1
Число: 6
```

Если нужна и позиция, возьмите [`range`](../reference/built-ins#range):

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

## Массивы внутри массивов {#arrays-in-arrays}

Индексы пишут один за другим:

```mls
let grid = [[1, 2, 3], [4, 5, 6]]
print(grid[1][2])
```

```output
6
```

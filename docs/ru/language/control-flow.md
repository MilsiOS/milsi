---
description: Как выбирать с помощью if и else и повторять с помощью for и while.
---

# Условия и циклы

`if` выбирает, что выполнить, `for` перебирает значения, а `while` повторяет, пока условие верно.

## if и else {#if-and-else}

Условие пишут без скобок, а фигурные скобки обязательны:

```mls
let temperature = 12

if temperature > 25 {
    print("Жарко")
} else if temperature > 10 {
    print("Тепло")
} else {
    print("Холодно")
}
```

```output
Тепло
```

Условие должно быть логическим. Milsi не превращает число или строку в `true`:

```mls
let count = 3
if count {
    print("Не пусто")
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

`if` — это инструкция, а не значение, поэтому `let x = if ...` не работает.

## for {#for}

`for` повторяет блок для каждого элемента массива или каждого символа строки:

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

[`range`](../reference/built-ins#range) создаёт массив чисел. Первое число входит в него, второе — уже нет:

```mls
for step in range(0, 5, 2) {
    print("Шаг {}", step)
}
```

```output
Шаг 0
Шаг 2
Шаг 4
```

Переменная цикла на каждом круге новая, и менять её нельзя. Чтобы сохранить результат, пишите его в переменную с `mut`:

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

## while {#while}

`while` повторяет блок, пока условие равно `true`:

```mls
let mut counter = 0
while counter < 5 {
    counter += 1
    print("Шаг {}", counter)
}
```

```output
Шаг 1
Шаг 2
Шаг 3
Шаг 4
Шаг 5
```

`while` нужен, когда число повторов заранее неизвестно, например при чтении строк ввода до пустой строки.

## break и continue {#break-and-continue}

`break` выходит из цикла. `continue` пропускает остаток блока и начинает новый круг:

```mls
let mut number = 0

while number < 8 {
    number += 1
    if number == 3 {
        continue
    }
    if number > 6 {
        break
    }
    if number % 2 == 0 {
        print("{} — чётное", number)
    } else {
        print("{} — нечётное", number)
    }
}
```

```output
1 — нечётное
2 — чётное
4 — чётное
5 — нечётное
6 — чётное
```

Обе инструкции работают и в `for`, и в `while`, и действуют на ближайший цикл.

::: tip Перед тем как писать continue
В цикле `while` меняйте счётчик до `continue`, как в примере. Иначе цикл будет повторяться с тем же значением бесконечно. Такую программу останавливают по `Ctrl+C`.
:::

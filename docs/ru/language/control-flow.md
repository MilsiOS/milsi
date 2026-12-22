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

Условие должно быть логическим. Milsi не превращает число или строку в `true`:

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
    print("Step {}", step)
}
```

```output
Step 0
Step 2
Step 4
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

`while` нужен, когда число повторов заранее неизвестно, например при чтении строк ввода до пустой строки.

## break и continue {#break-and-continue}

`break` выходит из цикла. `continue` пропускает остаток блока и начинает новый круг:

<<< ../../../examples/control_flow.mls

```output
1 is odd
2 is even
4 is even
5 is odd
6 is even
```

Обе инструкции работают и в `for`, и в `while`, и действуют на ближайший цикл.

::: tip Перед тем как писать continue
В цикле `while` меняйте счётчик до `continue`, как в примере. Иначе цикл будет повторяться с тем же значением бесконечно. Такую программу останавливают по `Ctrl+C`.
:::

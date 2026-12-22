---
description: Как выбирать действие с if и else и повторять код с while, break и continue.
---

# Условия и циклы

`if` выбирает, какой код выполнить, а `while` повторяет его.

## if и else {#if-and-else}

Круглые скобки вокруг условия не нужны, а фигурные обязательны:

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

Условие должно быть логическим значением. Milsi не превращает число или строку в `true`:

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

## while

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

Цикла `for` в Milsi пока нет. Используйте `while` со счётчиком, как в этом примере.

## break и continue {#break-and-continue}

`break` выходит из цикла. `continue` пропускает остаток блока и снова проверяет условие:

<<< ../../../examples/control_flow.mls

```output
1 is odd
2 is even
4 is even
5 is odd
6 is even
```

Оба действуют на самый внутренний цикл.

::: tip Прежде чем писать continue
Меняйте счётчик до `continue`, как в примере. Иначе цикл будет бесконечно повторяться с одним и тем же значением. Чтобы остановить такую программу, нажмите `Ctrl+C`.
:::

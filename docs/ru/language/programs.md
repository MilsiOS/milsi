---
description: Из чего состоит программа на Milsi, что запускается первым и как писать комментарии.
---

# Программы

Программа на Milsi — это текстовый файл с расширением `.mls`. В нём находятся инструкции и функции, и он может подключать другие файлы.

## Код на верхнем уровне {#code-at-the-top-level}

Инструкции вне функций выполняются сверху вниз. Небольшому скрипту больше ничего не нужно:

```mls
let name = "World"
print("Hello, {}!", name)

let version = 2026
if version > 2025 {
    print("Modern edition")
} else {
    print("Old edition")
}
```

```output
Hello, World!
Modern edition
```

## Функция main {#the-main-function}

Если в файле есть функция `main`, Milsi вызовет её сам:

<<< ../../../examples/main.mls

```output
Hello Milsi
```

`main` запускается один раз, после всего кода верхнего уровня:

<<< ../../../examples/showcase.mls

```output
Top-level variable: 2026
Milsi starts
Top-level runs first, then main runs once
Top-level counter: 0
```

Функция `main` необязательна. У неё не может быть параметров, а значение, которое она возвращает, Milsi не использует.

## Инструкции и строки {#statements-and-lines}

Точки с запятой не нужны. Они пригодятся, только если вы пишете несколько инструкций в одной строке:

```mls
let width = 4; let height = 3
print(width * height)
```

```output
12
```

Пробелы и переносы строк не меняют смысл кода. Есть одно исключение — [`return`](./functions#return-a-value): его значение должно начинаться в той же строке.

## Комментарии {#comments}

Milsi пропускает всё, что стоит в строке после `//`, и всё, что находится между `/*` и `*/`:

```mls
// The price is in cents.
let price = 1999 /* no discount yet */
print(price)
```

```output
1999
```

## Блоки {#blocks}

Фигурные скобки объединяют инструкции. Переменная, объявленная внутри блока, существует только до закрывающей скобки:

```mls
let level = "outside"
{
    let level = "inside"
    print(level)
}
print(level)
```

```output
inside
outside
```

## Несколько файлов {#several-files}

`use` ставит код другого файла на место этой строки. Пишите её отдельной строкой, обычно в начале:

```text
use "lib.mls"

greet("Milsi")
```

Путь считается от файла, в котором стоит `use`. Для примера выше нужен файл `lib.mls` рядом с ним:

```text
fn greet(name) {
    print("Hello, {}", name)
}
```

В результате получается одна программа. У всех файлов общий набор имён, поэтому две функции с одинаковым именем в разных файлах не сработают. Один файл может подключать другой, а если два файла подключают друг друга, Milsi остановится с ошибкой.

## Проверка до запуска {#checks-before-the-start}

Milsi читает весь файл до того, как выполнить первую строку. Он находит неизвестные имена, неверное число аргументов и попытки изменить неизменяемую переменную и показывает все такие ошибки сразу. В этой программе первая строка написана правильно, но и она не выполнится:

```mls
print("Start")
print(total)
print(factorial(5))
```

```output
error: undefined variable `total`
 --> main.mls:2:7
  |
2 | print(total)
  |       ^^^^^ variable not found
  |
 = help: declare it first with `let total = ...`
error: undefined function `factorial`
 --> main.mls:3:7
  |
3 | print(factorial(5))
  |       ^^^^^^^^^^^^ function not found
  |
 = help: declare it with `fn factorial(...) { ... }` or check the spelling
```

Об ошибках, которые зависят от значений, например о делении на ноль, Milsi сообщает, когда программа до них доходит. Подробнее — на странице [Сообщения об ошибках](../reference/errors).

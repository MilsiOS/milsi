---
description: Как читать ошибки Milsi, какие встречаются чаще всего и как их исправить.
---

# Сообщения об ошибках

Ошибка в Milsi говорит, что не так, где это место и что можно сделать. Сами сообщения Milsi пишет по-английски.

```mls
let limit = 10
print(limt)
```

```output
error: undefined variable `limt`
 --> main.mls:2:7
  |
2 | print(limt)
  |       ^^^^ variable not found
  |
 = help: declare it first with `let limt = ...`
```

1. Первая строка говорит, что не так.
2. `main.mls:2:7` — это место: файл, строка 2, столбец 7.
3. Знаки `^` показывают точную часть строки.
4. Строка `help` предлагает исправление. Здесь нужно просто исправить опечатку.

## До запуска и во время работы {#before-and-during-the-run}

Milsi находит ошибки в два момента:

- **До запуска:** ошибки в синтаксисе, неизвестные имена, неверное число аргументов, попытки изменить неизменяемую переменную. Программа вообще не начнёт работу. Такие ошибки находит и `milsi check`.
- **Во время работы:** неподходящие типы, деление на ноль, индекс за границами массива. Всё, что было до ошибки, уже выполнено.

```mls
print("Before")
print(10 / 0)
print("After")
```

```output
Before
error: division by zero
 --> main.mls:2:7
  |
2 | print(10 / 0)
  |       ^^^^^^ the right operand is zero
  |
 = help: check the divisor before dividing
```

## Обработка ошибки во время работы {#handling-an-error-during-the-run}

`try` и `catch` не дают ошибке остановить программу. Имя после `catch` получает сообщение об ошибке:

```mls
try {
    print(10 / 0)
} catch problem {
    print("We got an error: {}", problem)
}
print("The program goes on")
```

```output
We got an error: division by zero (check the divisor before dividing)
The program goes on
```

Перехватить можно только ошибки, которые появляются во время работы. Опечатка в имени или неверное число аргументов останавливают программу до запуска. Подробнее — на странице [Программы](../language/programs#checks-before-the-start).

## Частые ошибки {#common-errors}

### Неверный шаблон строки {#invalid-format-string}

Число фигурных скобок и аргументов `print` не совпадает:

```mls
print("Total:", 5)
```

```output
error: invalid format string: format string uses 0 placeholders, but 1 argument was provided
 --> main.mls:1:1
  |
1 | print("Total:", 5)
  | ^^^^^^^^^^^^^^^^^^ cannot format printed text
  |
 = help: match every `{}` placeholder with exactly one argument
```

Напишите `print("Total: {}", 5)`.

### Оператор не подходит к типам {#cannot-apply-an-operator}

Типы не подходят оператору. Часто число ещё остаётся текстом, например после `input`:

```mls
let price = "20"
print(price * 2)
```

```output
error: operator `*` cannot be applied to string and integer
 --> main.mls:2:7
  |
2 | print(price * 2)
  |       ^^^^^^^^^ invalid operands for `*`
  |
 = help: use arithmetic operators only with integers or floats
```

Сначала преобразуйте его: `int(price) * 2`.

### Значения нельзя сравнить {#cannot-compare}

Операторам `<`, `<=`, `>` и `>=` нужны два числа или две строки:

```mls
print("5" > 3)
```

```output
error: cannot compare string and integer with `>`
 --> main.mls:1:7
  |
1 | print("5" > 3)
  |       ^^^^^^^ incompatible operand types
  |
 = help: compare two numbers or two strings
```

### Слишком глубокие вызовы {#maximum-call-depth}

Функция вызывает сама себя слишком много раз, часто потому, что никогда не останавливается:

```mls
fn repeat(n) {
    return repeat(n + 1)
}

repeat(0)
```

```output
error: maximum call depth of 64 exceeded
 --> main.mls:2:12
  |
2 |     return repeat(n + 1)
  |            ^^^^^^^^^^^^^ too many nested function calls
  |
 = help: check for infinite recursion or reduce the recursion depth
```

### Незакрытая строка {#unterminated-string}

Нет закрывающей кавычки. Она должна стоять в той же строке кода:

```mls
print("Hello)
```

```output
error: unterminated string literal
 --> main.mls:1:7
  |
1 | print("Hello)
  |       ^^^^^^^ string starts here
  |
 = help: add a closing `"` before the end of the line
```

## Сообщить о непонятной ошибке {#report-a-wrong-message}

Если сообщение неверное или не помогает, [создайте issue](https://github.com/MilsiOS/milsi/issues). Приложите код и полный текст ошибки.

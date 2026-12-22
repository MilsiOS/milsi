---
description: Как писать функции с параметрами и возвращаемым значением и использовать рекурсию.
---

# Функции

Чтобы объявить функцию, напишите `fn`, имя, параметры и блок кода.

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

Функцию можно вызвать и выше того места, где она объявлена.

## Параметры {#parameters}

Аргументов в вызове должно быть ровно столько, сколько параметров у функции. Milsi проверяет это до запуска программы:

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

Параметры нельзя изменять. Если нужно изменить значение, сделайте изменяемую копию:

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

Функция получает копию каждого аргумента. Изменить переменную там, откуда её вызвали, она не может.

## Вернуть значение {#return-a-value}

`return` завершает функцию и возвращает значение. Функция без `return` возвращает `()`:

```mls
fn sign(number) {
    if number < 0 {
        return "отрицательное"
    }
    return "ноль или положительное"
}

fn hello() {
    print("Привет")
}

print(sign(-5))
print(hello())
```

```output
отрицательное
Привет
()
```

Значение должно начинаться в той же строке, что и `return`. Если после `return` строка закончилась, функция вернёт `()`:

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

Чтобы вернуть несколько значений, верните [массив](./arrays).

## Рекурсия {#recursion}

Функция может вызывать сама себя, как `factorial` в начале этой страницы. Глубина вложенных вызовов — до 64. Более глубокий вызов остановит программу, поэтому для долгих повторений используйте `while`.

## Функции как значения {#functions-as-values}

Имя функции без `(` — это значение. Его можно сохранить в переменную, передать другой функции или положить в массив:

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

Встроенные функции работают так же:

```mls
let show = print
show("Привет")
```

```output
Привет
```

Функция не запоминает переменные вокруг себя: она работает с теми значениями, которые ей передали.

## Правила для имён {#rules-for-names}

- У двух функций не может быть одинакового имени.
- [Встроенную функцию](../reference/built-ins) нельзя заменить своей.
- Функции объявляют только на верхнем уровне, а не внутри другой функции или блока.

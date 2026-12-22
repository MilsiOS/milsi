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
        return "negative"
    }
    return "zero or positive"
}

fn hello() {
    print("Hello")
}

print(sign(-5))
print(hello())
```

```output
negative
Hello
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

## Правила для имён {#rules-for-names}

- У двух функций не может быть одинакового имени.
- [Встроенную функцию](../reference/built-ins) нельзя заменить своей.
- Функции объявляют только на верхнем уровне, а не внутри другой функции или блока.

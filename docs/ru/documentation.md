---
description: "Весь язык Milsi на одной странице: от первой программы до словарей, файлов и ошибок"
---

# Документация

Milsi — небольшой интерпретируемый язык общего назначения с синтаксисом, похожим на Rust. Весь инструментарий помещается в один исполняемый файл: `milsi` запускает, проверяет, форматирует и собирает ваш код, а ещё может обновить сам себя.

На этой странице весь язык собран в одном месте. Каждая тема также имеет свою страницу в боковой панели с большим количеством примеров.

## Установка и запуск

Установите Milsi с [страницы релизов](https://github.com/MilsiOS/milsi/releases) или с помощью `milsi self-update`, если он уже установлен. Затем:

```bash
milsi new hello
cd hello
milsi run
```

Программа находится в `src/main.mls`. Можно также запустить один файл без проекта: `milsi run script.mls`.

## Ваша первая программа

```mls
let name = "World"
print("Hello, {}!", name)
```

```output
Hello, World!
```

Код на верхнем уровне выполняется сверху вниз. Если в файле есть функция `main`, Milsi вызывает её после кода верхнего уровня.

## Переменные

`let` создаёт переменную, которая сохраняет своё значение. Добавьте `mut`, чтобы изменять её позже:

```mls
let city = "Tomsk"
let mut visits = 0
visits += 1
print("{}: {}", city, visits)
```

```output
Tomsk: 1
```

Второй `let` с тем же именем создаёт новую переменную. У каждой переменной должно быть значение при объявлении.

## Значения и типы

| Тип | Примеры |
|-----|---------|
| `integer` | `7`, `-120` |
| `float` | `3.14`, `2.0` |
| `boolean` | `true`, `false` |
| `string` | `"text"` |
| `array` | `[1, "two", true]` |
| `map` | `{"name": "Ada", "age": 36}` |
| `function` | `double` |
| `unit` | `()` |

`type(value)` возвращает название типа. `int`, `float`, `bool` и `str` преобразуют значения между типами.

## Текст

Строки заключаются в двойные кавычки. `print` заменяет каждые `{}` на следующий аргумент:

```mls
print("{} + {} = {}", 2, 3, 2 + 3)
```

```output
2 + 3 = 5
```

`len` считает символы, а `contains` ищет часть текста. Позиция в квадратных скобках даёт один символ:

```mls
let word = "Milsi"
print(len(word))
print(word[0] + word[-1])
```

```output
5
Mi
```

## Массивы

Массив — это список значений. Индексы начинаются с `0`, а отрицательный индекс считает с конца:

```mls
let mut numbers = [3, 8, 1, 6]
numbers[1] = 10
numbers = push(numbers, 5)
print(numbers)
print(numbers[-1])
```

```output
[3, 10, 1, 6, 5]
5
```

`push` возвращает новый массив. Чтобы изменить тот же массив, объявите его с `mut` и записывайте по индексу.

## Словари

Словарь хранит значения по строковым ключам, в том порядке, в котором вы их написали:

```mls
let mut person = {"name": "Ada", "age": 36}
person["age"] += 1
person["city"] = "London"
print(person["name"])
print(person)
print(len(person))
print(has(person, "city"))
```

```output
Ada
{"name": "Ada", "age": 37, "city": "London"}
3
true
```

`keys(map)` возвращает ключи в виде массива. Ключа, которого нет в словаре, не существует, поэтому проверяйте его через `has` сначала.

## Условия

Условие `if` должно быть логическим значением. Фигурные скобки обязательны:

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

## Циклы

`for` проходит по массиву или строке. `range(start, end)` создаёт массив чисел:

```mls
let mut total = 0
for number in range(1, 4) {
    total += number
}
print(total)

for letter in "abc" {
    print(letter)
}
```

```output
6
a
b
c
```

`while` повторяет, пока условие равно `true`. `break` выходит из цикла, а `continue` начинает следующий виток:

```mls
let mut left = 3
while left > 0 {
    print(left)
    left -= 1
}
```

```output
3
2
1
```

## Функции

```mls
fn area(width, height) {
    return width * height
}

fn greet(name) {
    print("Hello, {}!", name)
}

print(area(4, 5))
greet("Milsi")
```

```output
20
Hello, Milsi!
```

Функция без `return` возвращает `()`. Вызов должен содержать ровно столько аргументов, сколько параметров у функции. Вызовы могут быть вложены до 64 уровней.

Имя функции без `(` — это значение, поэтому его можно сохранить в переменную или передать дальше:

```mls
fn double(value) {
    return value * 2
}

let twice = double
print(twice(21))
```

```output
42
```

## Несколько файлов

`use "lib.mls"` вставляет код другого файла вместо этой строки. Путь задаётся относительно файла с этой строкой. Все файлы используют один общий набор имён.

## Ошибки

Milsi читает всю программу перед запуском. Неизвестные имена, неверное число аргументов и изменения неизменяемых переменных останавливают её сразу, и каждая ошибка перечисляется вместе:

```mls
let score = 10
score = 15
```

```output
error: cannot assign to immutable variable `score`
 --> main.mls:2:1
  |
2 | score = 15
  | ^^^^^ variable is not declared as `mut`
  |
 = help: declare it with `let mut score = ...` or shadow it with a new `let` binding
```

Ошибки, которые зависят от значений, возникают, когда программа до них доходит. `try` и `catch` держат программу в работе и выдают сообщение:

```mls
try {
    print(10 / 0)
} catch problem {
    print("Error: {}", problem)
}
```

```output
Error: division by zero (check the divisor before dividing)
```

## Файлы

`read_file`, `write_file`, `append_file` и `exists` работают с текстовыми файлами. Относительный путь считается от папки, где вы запустили `milsi`.

```text
write_file("notes.txt", "first line\n")
append_file("notes.txt", "second line\n")
print(read_file("notes.txt"))
```

## Встроенные функции

| Функция | Что делает |
|---------|------------|
| `print(value, ...)` | Показывает строку |
| `input(prompt)` | Читает одну строку с клавиатуры |
| `len(value)` | Длина строки, массива или словаря |
| `type(value)` | Название типа |
| `str`, `int`, `float`, `bool` | Преобразование значения |
| `abs`, `sqrt`, `min`, `max` | Числа |
| `push(array, value)` | Новый массив со значением в конце |
| `first`, `last` | Конец массива |
| `contains(text, part)` | Поиск в строке или массиве |
| `range(start, end, step)` | Массив чисел |
| `keys(map)`, `has(map, key)` | Ключи словаря |
| `read_file`, `write_file`, `append_file`, `exists` | Файлы |

[Справочник по встроенным функциям](./reference/built-ins) объясняет каждую.

## Командная строка

| Команда | Что делает |
|---------|------------|
| `milsi new <path>` | Создаёт проект |
| `milsi run` | Проверяет и запускает программу |
| `milsi check` | Проверяет без запуска |
| `milsi fmt` | Исправляет отступы |
| `milsi build` | Записывает проверенную копию исходного кода |
| `milsi doc` | Пишет HTML-страницу с вашими функциями |
| `milsi clean` | Удаляет папку `target` |
| `milsi self-update` | Устанавливает новейшую версию |

## Куда дальше

- [Установка](./guide/installation) и [Быстрый старт](./guide/quickstart).
- Каждая тема языка по одной странице в боковой панели.
- [Сообщения об ошибках](./reference/errors) и [Лимиты](./reference/limits).

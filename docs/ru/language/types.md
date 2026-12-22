---
description: Виды значений в Milsi и способы преобразовать одно в другое.
---

# Типы

У каждого значения есть тип, но указывать его не нужно. Milsi определяет тип во время работы программы.

| Тип | Примеры | Что это |
|-----|---------|---------|
| `integer` | `7`, `-120` | Целое число, 64 бита |
| `float` | `3.14`, `2.0` | Дробное число |
| `boolean` | `true`, `false` | Логическое значение, результат сравнения |
| `string` | `"text"` | Строка: любой текст в Unicode |
| `array` | `[1, "two", true]` | Массив: список любых значений |
| `map` | `{"name": "Ada", "age": 36}` | Словарь: значения по строковым ключам |
| `function` | `double` | Имя функции как значение |
| `unit` | `()` | «Нет значения», например результат функции без `return` |

Тип значения показывает функция [`type`](../reference/built-ins#type):

```mls
print(type(7))
print(type(3.14))
print(type("text"))
print(type([1, 2]))
print(type({"name": "Ada"}))
print(type(print))
```

```output
integer
float
string
array
map
function
```

## Целые числа {#integers}

Целое число может быть от `-9223372036854775808` до `9223372036854775807`. Если результат выходит за эти границы, вы получите ошибку, а не неверное число:

```mls
print(9223372036854775807 + 1)
```

```output
error: integer overflow in `+`
 --> main.mls:1:7
  |
1 | print(9223372036854775807 + 1)
  |       ^^^^^^^^^^^^^^^^^^^^^^^ value is outside the 64-bit integer range
  |
 = help: use floating-point values or smaller operands
```

## Дробные числа {#floats}

В дробном числе нужны цифры по обе стороны точки: `0.5`, а не `.5`. Если дробная часть равна нулю, Milsi печатает число без точки:

```mls
print(0.5 + 0.25)
print(1.5 + 1.5)
print(type(1.5 + 1.5))
```

```output
0.75
3
float
```

## Логические значения {#booleans}

Условие должно быть равно `true` или `false`. Числа и строки условием быть не могут, поэтому пишите сравнение:

```mls
let items = 3
if items > 0 {
    print("There is something here")
}
```

```output
There is something here
```

## Словари {#maps}

Словарь хранит значения по строковым ключам. Его пишут в фигурных скобках, с двоеточиями и запятыми:

```mls
let mut person = {"name": "Ada", "age": 36}
print(person["name"])
person["age"] = 37
person["city"] = "London"
print(person)
```

```output
Ada
{"name": "Ada", "age": 37, "city": "London"}
```

Ключи идут в том порядке, в котором их записали. Если ключа нет, это ошибка, поэтому сначала проверьте его через [`has`](../reference/built-ins#has). [`keys`](../reference/built-ins#keys) возвращает все ключи массивом, а `len` считает записи.

```mls
let person = {"name": "Ada", "age": 36}
print(len(person))
print(keys(person))
print(has(person, "age"))
```

```output
2
[name, age]
true
```

## Преобразование типов {#convert-between-types}

| Функция | Что принимает | Результат |
|---------|---------------|-----------|
| [`int`](../reference/built-ins#int) | число, логическое значение, строку | Отбрасывает дробную часть: `int(3.9)` — это `3` |
| [`float`](../reference/built-ins#float) | число, логическое значение, строку | `float("2.5")` — это `2.5` |
| [`bool`](../reference/built-ins#bool) | целое число, логическое значение, строку | `0` — это `false`, другие целые числа — `true` |
| [`str`](../reference/built-ins#str) | любое значение | Текст, который показал бы `print` |

```mls
print(int("40") + 2)
print(int(3.9))
print(str(7) + "7")
print(bool("true"))
```

```output
42
3
77
true
```

Если в тексте не число, программа остановится с ошибкой. Пробелы тоже мешают: `int("4 ")` не сработает.

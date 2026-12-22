---
description: Как писать текст, выводить значения через шаблон и использовать специальные символы.
---

# Строки и вывод

Строка — это текст в двойных кавычках. `print` показывает её на экране.

```mls
print("Hello")
```

```output
Hello
```

## Подстановка значений {#placeholders}

`print` заменяет каждые `{}` следующим аргументом:

<<< ../../../examples/formatting.mls

```output
Language: Milsi
Year: 2026
Pi: 3.14159
Stable: true
Escaped braces: {} around Milsi
Concatenation: Milsi 2026
```

Число `{}` и число аргументов должны совпадать. Чтобы напечатать саму скобку, напишите её дважды: <code v-pre>"{{}}"</code>.

::: tip Если текст пришёл извне
Первая строка в `print` — всегда шаблон. Если она пришла из переменной или из `input`, в ней могут оказаться фигурные скобки, и тогда программа остановится с ошибкой. Пишите `print("{}", text)` вместо `print(text)`.
:::

## Вывести одно значение {#print-one-value}

Если аргумент один и это не строка, `print` показывает его как есть:

```mls
print(42)
print([1, 2, 3])
print(2 > 1)
```

```output
42
[1, 2, 3]
true
```

## Соединить строки {#join-strings}

Используйте `+`. С другой стороны может быть значение любого типа:

```mls
let price = 100
let discount = 10
let total = price - discount

print("Price: {} {}", total, "USD")
print("Total: " + total)
```

```output
Price: 90 USD
Total: 90
```

## Специальные символы {#special-characters}

| Что написать | Что получится |
|--------------|---------------|
| `\n` | Новая строка |
| `\t` | Табуляция |
| `\r` | Возврат каретки |
| `\"` | Двойная кавычка |
| `\'` | Одинарная кавычка |
| `\\` | Обратная косая черта |
| `\0` | Нулевой символ |
| `\{`, `\}` | Фигурная скобка. В `print` её всё равно нужно удвоить |
| `\u{1F680}` | Символ с этим номером в Unicode |

```mls
print("Name:\tAnna\nSays:\t\"Hi\"")
print("\u{1F680}")
```

```output
Name:	Anna
Says:	"Hi"
🚀
```

Строка должна закончиться там же, где началась, то есть без переноса. Если нужен текст в несколько строк, используйте `\n`.

## Длина и поиск {#length-and-search}

`len` считает символы, а не байты. `contains` ищет часть текста:

```mls
print(len("привет"))
print(contains("keyboard", "board"))
```

```output
6
true
```

Некоторые эмодзи состоят из нескольких символов, поэтому для одной картинки `len` может вернуть больше 1.

## Один символ {#one-character}

Позицию пишут в квадратных скобках. У первого символа индекс `0`, а отрицательный индекс считает с конца:

```mls
let word = "Milsi"
print(word[0])
print(word[-1])
print(word[0] + word[1])
```

```output
M
i
Mi
```

Результат — строка из одного символа, поэтому её можно соединять с другими строками.

Символ в строке не меняют по одному: `word[0] = "W"` не сработает. Соберите новую строку:

```mls
let mut changed = ""
for letter in "Milsi" {
    if letter == "M" {
        changed += "W"
    } else {
        changed += letter
    }
}
print(changed)
```

```output
Wilsi
```

Индекс за пределами текста останавливает программу:

```mls
let word = "Milsi"
print(word[5])
```

```output
error: index 5 is out of bounds for a string of length 5
 --> main.mls:2:12
  |
2 | print(word[5])
  |            ^ index outside the string
  |
 = help: valid indexes are 0 to 4
```


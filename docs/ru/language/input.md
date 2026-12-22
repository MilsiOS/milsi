---
description: Как запросить у пользователя текст и числа с помощью input.
---

# Чтение ввода

`input` читает одну строку с клавиатуры и возвращает её как текст.

```mls
let name = input("What is your name? ")
print("Hello, {}!", name)
```

Вот как выглядит запуск:

```text
What is your name? Anna
Hello, Anna!
```

Текст в скобках — это подсказка для пользователя. Она необязательна и должна быть строкой.

## Прочитать число {#read-a-number}

`input` всегда возвращает текст. Преобразуйте его с помощью `int` или `float`:

<<< ../../../examples/input.mls

Вот как выглядит запуск:

```text
What is your name? Anna
Hello, Anna!
Type a number: 21
Double of 21 is 42
Next number: 1
Next number: 2
Next number: 3
Sum: 6
```

Если введено не число, `int` остановит программу с ошибкой. Перехватить ошибку в Milsi пока нельзя.

## Читать, пока есть ввод {#read-until-the-user-is-done}

Эта программа складывает числа, пока не получит пустую строку:

```mls
let mut total = 0
let mut line = input("Number: ")

while line != "" {
    total += int(line)
    line = input("Number: ")
}

print("Total: {}", total)
```

## Ввод из файла {#input-from-a-file}

Если ввод приходит из файла, `input` возвращает его строки одну за другой. В конце он возвращает пустую строку, поэтому цикл из примера выше работает и здесь:

```bash
milsi run -q sum.mls < numbers.txt
```

В PowerShell используйте конвейер:

```powershell
Get-Content numbers.txt | milsi run -q sum.mls
```

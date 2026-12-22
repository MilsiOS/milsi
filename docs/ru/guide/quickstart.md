---
description: Как создать, изменить и проверить первый проект на Milsi.
---

# Быстрый старт

Создайте проект, измените его и посмотрите, как Milsi сообщает об ошибке. Сначала [установите Milsi](./installation).

<div class="steps">

### Создайте проект {#create-a-project}

```bash
milsi new hello
cd hello
```

Появится папка с тремя файлами:

```text
hello/
├── .gitignore
├── milsi.yaml
└── src/
    └── main.mls
```

Программа находится в `src/main.mls`, а настройки проекта — в [`milsi.yaml`](../reference/manifest).

### Запустите его {#run-it}

```bash
milsi run
```

После служебных строк вы увидите вывод программы:

```text
Привет, Milsi!
```

### Измените программу {#change-the-program}

Откройте `src/main.mls` в редакторе и замените текст на этот:

```mls
let numbers = [3, 8, 1, 6]
print("Все числа: {}", numbers)
print("Первый элемент: {}", numbers[0])
print("Последний элемент: {}", numbers[-1])
print("Длина: {}", len(numbers))

let mut total = 0
let mut index = 0
while index < len(numbers) {
    total += numbers[index]
    index += 1
}
print("Сумма: {}", total)

let added = push(numbers, 10)
print("После push: {}", added)
print("Содержит 8: {}", contains(numbers, 8))
print("Максимум: {}", max(3, 8))
```

```output
Все числа: [3, 8, 1, 6]
Первый элемент: 3
Последний элемент: 6
Длина: 4
Сумма: 18
После push: [3, 8, 1, 6, 10]
Содержит 8: true
Максимум: 8
```

Снова выполните `milsi run`, чтобы увидеть новый вывод.

### Сделайте ошибку {#make-a-mistake}

В третьей строке замените `numbers[0]` на `number[0]` и проверьте проект, не запуская его:

```bash
milsi check
```

Milsi покажет, где находится неизвестное имя и что с ним можно сделать:

```text
error: undefined variable `number`
 --> src/main.mls:3:28
  |
3 | print("Первый элемент: {}", number[0])
  |                            ^^^^^^ variable not found
  |
 = help: declare it first with `let number = ...`
```

Верните букву `s`, и ошибка исчезнет.

### Отформатируйте код {#format-the-code}

```bash
milsi fmt
```

Эта команда выравнивает отступы в `src/main.mls`.

</div>

## Запустить один файл без проекта {#run-one-file-without-a-project}

Небольшой программе проект не нужен. Сохраните её с расширением `.mls` и передайте файл команде `milsi run`:

```bash
milsi run script.mls
```

Добавьте `-q`, чтобы скрыть служебные строки и видеть только вывод программы.

## Что дальше {#next-steps}

- [Программы](../language/programs): что запускается первым и почему.
- [Командная строка](../reference/cli): все команды.

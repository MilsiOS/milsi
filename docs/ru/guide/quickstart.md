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
Hello, Milsi!
```

### Измените программу {#change-the-program}

Откройте `src/main.mls` в редакторе и замените текст на этот:

<<< ../../../examples/arrays.mls

```output
All numbers: [3, 8, 1, 6]
First element: 3
Last element: 6
Length: 4
Total: 18
After push: [3, 8, 1, 6, 10]
Contains 8: true
Max: 8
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
3 | print("First element: {}", number[0])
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

Небольшому скрипту проект не нужен. Сохраните его с расширением `.mls` и передайте файл команде `milsi run`:

```bash
milsi run script.mls
```

Добавьте `-q`, чтобы скрыть служебные строки и видеть только вывод программы.

## Что дальше {#next-steps}

- [Программы](../language/programs): что запускается первым и почему.
- [Командная строка](../reference/cli): все команды.

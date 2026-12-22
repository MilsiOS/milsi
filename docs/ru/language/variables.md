---
description: Как объявлять переменные с let и let mut, повторно использовать имена и где видны переменные.
---

# Переменные

Переменную объявляют с помощью `let`. Без слова `mut` её значение нельзя изменить.

```mls
let city = "Томск"
let year = 2026
print("{}, {}", city, year)
```

```output
Томск, 2026
```

Переменной сразу нужно значение. Написать `let name` без `=` нельзя.

## Изменяемые переменные {#variables-that-change}

Добавьте `mut`, если значение должно меняться:

```mls
let mut score = 10
score = 15
score += 5
print(score)
```

```output
20
```

Без `mut` присваивание — это ошибка. Milsi находит её до запуска программы:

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

У изменяемой переменной может измениться и тип: `score = "нет"` — правильный код.

## То же имя ещё раз {#use-a-name-again}

Второй `let` с тем же именем создаёт новую переменную. Старая больше не видна:

```mls
let answer = "42"
let answer = int(answer) + 1
print(answer)
```

```output
43
```

## Область видимости {#scopes}

Переменная видна от места объявления до конца своего блока. Код внутри блока может читать и менять переменные, объявленные снаружи:

```mls
let mut total = 0
{
    let bonus = 5
    total += bonus
}
print(total)
```

```output
5
```

## Переменные и функции {#variables-and-functions}

Функция может использовать переменные верхнего уровня, даже если они объявлены ниже неё. К моменту вызова у них уже должно быть значение:

```mls
let mut visits = 0

fn visit() {
    visits += 1
}

visit()
visit()
print("Посещений: {}", visits)
```

```output
Посещений: 2
```

Функция не видит переменные той функции, которая её вызвала. Передавайте их через [параметры](./functions#parameters).

## Имена {#names}

Имя начинается с буквы или `_`. Дальше в нём могут быть и цифры. Подходят буквы любой письменности:

```mls
let имя = "Алексей"
let год = 2026
print("{} {}", имя, год)
```

```output
Алексей 2026
```

Эти слова принадлежат языку и не могут быть именами: `fn`, `let`, `mut`, `if`, `else`, `while`, `for`, `in`, `try`, `catch`, `use`, `return`, `break`, `continue`, `true`, `false`.

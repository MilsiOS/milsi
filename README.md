# Milsi

**Milsi** — простой, мощный скриптовый язык программирования с синтаксисом в духе Rust. Распространяется как один автономный бинарный файл — никакой установки Rust, Cargo или зависимостей не требуется. Просто скачайте `milsi`, положите его в PATH и начните писать программы на `.mls` файлах.

## Что такое Milsi?

Milsi — это интерпретируемый язык с динамической типизацией, поддерживающий:

- Переменные (`let`, `let mut`) и области видимости
- Функции с параметрами, возвращаемыми значениями и рекурсией
- Условия (`if`/`else if`/`else`) и циклы (`while`)
- Строки с форматированием через `{}` и конкатенацией через `+`
- Целочисленную и дробную арифметику, логические операторы
- Выполнение кода как на верхнем уровне, так и через `fn main()`
- Понятные ошибки с указанием файла, строки и столбца
- Полная поддержка Unicode: кириллица, китайский, арабский, эмодзи и любые другие языки в идентификаторах, строках и комментариях

## Юникод и интернационализация

Milsi работает с Unicode на всех уровнях:

- **Идентификаторы** — любые Unicode-буквы: `let имя = "Алексей"`, `fn 计算() {}`, `let نتيجة = 10`
- **Строковые литералы** — UTF-8 с экранированием `\u{XXXX}`: `print("\u{1F600}")` выводит 😀
- **Эмодзи и сложные символы** — флаги, буквы с диакритикой, символы с вариантами отображения
- **Диагностика** — ошибки указывают на правильный столбец даже для многобайтовых идентификаторов
- **Вывод в консоль** — на Windows автоматически переключается в кодовую страницу UTF-8 (CP_UTF8)

Пример:

```mls
let приветствие = "Привет, мир! 🌍"
let имя = "Александр"
print(приветствие + " Меня зовут " + имя)

let реакция = "🚀 + 💻 = ❤️"
print(реакция)
```

## Установка

### Linux (x86_64, arm64)

Скачайте бинарник и установите его в `/usr/local/bin`:

```bash
curl -fsSL https://github.com/milsi-lang/milsi/releases/latest/download/milsi-x86_64-unknown-linux-gnu -o milsi
chmod +x milsi
sudo mv milsi /usr/local/bin/
```

Для arm64:

```bash
curl -fsSL https://github.com/milsi-lang/milsi/releases/latest/download/milsi-aarch64-unknown-linux-gnu -o milsi
chmod +x milsi
sudo mv milsi /usr/local/bin/
```

Или одной командой (установщик):

```bash
curl -fsSL https://install.milsi-lang.com | sh
```

### Windows (x86_64/amd64, arm64)

Через **winget**:

```powershell
winget install Milsi.Milsi
```

Или вручную: скачайте `milsi-x86_64-pc-windows-msvc.exe` с страницы релизов и скопируйте в любую папку из вашего PATH (например, `C:\Windows\System32` или `C:\Users\<имя>\bin`).

После копирования перезапустите терминал, чтобы PATH обновился.

### Проверка установки

```bash
milsi --version
```

Должно вывести что-то вроде:

```
milsi 0.1.1
```

Если команда не найдена, перезапустите терминал или добавьте папку с `milsi.exe` в PATH вручную.

## Первые шаги

Создайте новый проект:

```bash
milsi new hello
cd hello
milsi run
```

Вы увидите:

```
Hello, Milsi!
```

Проект состоит из двух файлов:

```
hello/
├── milsi.yaml
└── src/
    └── main.mls
```

`src/main.mls` — ваша программа. `milsi.yaml` — конфигурация проекта.

## CI/CD и публикация

Проект собирается через GitHub Actions:

- **CI** (`.github/workflows/ci.yml`) — запускается на каждый `push` и `pull_request`. Проверяет форматирование (`cargo fmt`), линтинг (`cargo clippy -D warnings`) и тесты (`cargo test`) на Ubuntu и Windows.
- **Release** (`.github/workflows/release.yml`) — запускается при создании тега `v*`. Собирает статические бинарники для Linux (x86_64, aarch64) и Windows (x86_64, aarch64), создаёт GitHub Release и публикует `latest.json` для自我обновления.

### Безопасность

Для публикации релизов требуется GitHub Personal Access Token (`GH_PAT`). Добавьте его в `Settings → Secrets and variables → Actions` вашего репозитория. Никогда не храните токен в исходном коде.

```bash
export GITHUB_TOKEN="ghp_..."
# или для Windows PowerShell:
# $env:GITHUB_TOKEN = "ghp_..."
```

## Обновление (self-update)

Команда `milsi self-update` проверяет последнюю версию через GitHub API:

```bash
milsi self-update --check   # проверить наличие обновлений
milsi self-update           # скачать и установить новую версию
```

Инструмент запрашивает `https://api.github.com/repos/MilsiOS/milsi/releases/latest`, находит ассет для вашей ОС и архитектуры, скачивает его и заменяет текущий исполняемый файл. На Windows файл заменяется безопасно через временное переименование (обработка блокировок файлов).

## Примеры кода

### Простой скрипт (код вне функций)

```mls
let name = "Мир"
print("Привет, {}!", name)

let version = 2026
if version > 2025 {
    print("Современная редакция")
} else {
    print("Устаревшая редакция")
}
```

### Работа со строками и числами

```mls
let price = 100
let discount = 10
let total = price - discount

print("Цена: {} {}", total, "руб")
print("Итог: " + total)
```

### Функции и рекурсия

```mls
fn factorial(n) {
    if n <= 1 {
        return 1
    }
    return n * factorial(n - 1)
}

print("5! = {}", factorial(5))
```

### Циклы

```mls
let mut counter = 0
while counter < 5 {
    counter += 1
    print("Шаг {}", counter)
}
```

### Основная точка входа (fn main)

```mls
fn main() {
    let name = "Milsi"
    print("Hello, {}!", name)
}
```

Код на верхнем уровне выполняется primero, затем вызывается `fn main()` один раз.

## Команды CLI

| Команда | Описание |
|---------|----------|
| `milsi new <имя>` | Создать новый проект |
| `milsi run` | Проверить и запустить проект |
| `milsi run -q` | Запустить без служебных сообщений |
| `milsi check` | Проверить проект без выполнения |
| `milsi build` | Создать артефакт сборки в `target/milsi/` |
| `milsi self-update` | Обновить до последней версии |
| `milsi --version` | Показать версию |
| `milsi --help` | Показать справку |

## Поддержка платформ

| ОС | Архитектуры |
|----|-------------|
| Linux | x86_64, arm64 |
| Windows | x86_64/amd64, arm64 |

Бинарники статически слинкованы и не требуют установленных библиотек времени выполнения.

## Поддержка редакторов

Для редактора **Zed** доступно расширение с подсветкой синтаксиса (`editors/zed/`). Установите его через `zed: install dev extension`.

## Лицензия

MIT

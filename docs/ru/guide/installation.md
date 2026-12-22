---
description: Как установить Milsi на Windows или Linux, обновить его и удалить.
---

# Установка

Milsi — это один исполняемый файл. Установщик кладёт его в папку `.milsi/bin` в вашей домашней папке и добавляет её в `PATH`.

## Установить {#install}

### Windows

1. Скачайте [milsi-setup-x86_64-pc-windows-msvc.exe](https://github.com/MilsiOS/milsi/releases/latest/download/milsi-setup-x86_64-pc-windows-msvc.exe).
2. Запустите файл и нажмите Enter, чтобы выбрать обычную установку.

Установщик работает и без интернета: если скачать программу не удалось, он ставит копию, которая лежит внутри него.

Чтобы установить Milsi через PowerShell, выполните:

```powershell
irm https://raw.githubusercontent.com/MilsiOS/milsi/main/install.ps1 | iex
```

### Linux

```bash
curl -fsSL https://raw.githubusercontent.com/MilsiOS/milsi/main/install.sh | bash
```

Нажмите Enter, чтобы выбрать обычную установку.

## Проверить установку {#check-the-installation}

Закройте все открытые терминалы, откройте новый и выполните:

```bash
milsi --version
```

Если команда не найдена, терминал был открыт до изменения `PATH`. Закройте его и откройте новый. Если закрывать терминал не хочется, добавьте папку в `PATH` только для текущего сеанса:

::: code-group

```powershell [PowerShell]
$env:Path = "$env:Path;$env:USERPROFILE\.milsi\bin"
```

```bat [cmd]
set PATH=%PATH%;%USERPROFILE%\.milsi\bin
```

```bash [Linux]
export PATH="$HOME/.milsi/bin:$PATH"
```

:::

## Поддерживаемые системы {#supported-systems}

| Система | Архитектура | Программа |
|---------|-------------|-----------|
| Windows | x86_64 | `milsi-x86_64-pc-windows-msvc.exe` |
| Linux | x86_64 | `milsi-x86_64-unknown-linux-gnu` |
| Linux | arm64 | `milsi-aarch64-unknown-linux-gnu` |

Все файлы лежат на [странице последнего релиза](https://github.com/MilsiOS/milsi/releases/latest). Сборки для macOS пока нет.

## Установить вручную {#install-by-hand}

Можно обойтись без установщика. Скачайте программу для своей системы, назовите её `milsi` (на Windows — `milsi.exe`) и положите в любую папку из `PATH`. Например, на Linux:

```bash
curl -fsSL https://github.com/MilsiOS/milsi/releases/latest/download/milsi-x86_64-unknown-linux-gnu -o milsi
chmod +x milsi
sudo mv milsi /usr/local/bin/
```

## Обновить {#update}

Milsi умеет заменять себя новой версией:

```bash
milsi self-update --check
milsi self-update
```

Первая команда только проверяет, есть ли новая версия. Вторая скачивает и устанавливает её.

::: info Обновление с 0.2.0 на Linux
Версия 0.2.0 не делала новый файл исполняемым. Если после обновления `milsi` не запускается, один раз выполните `chmod +x ~/.milsi/bin/milsi`. В следующих версиях это не нужно.
:::

## Удалить {#remove}

На Windows запустите установщик с одним параметром:

```powershell
milsi-setup-x86_64-pc-windows-msvc.exe --uninstall
```

Он удаляет только файлы Milsi. Другие файлы в папке останутся. Запись в `PATH` тоже останется, если папка ещё используется.

На Linux удалите папку, а затем уберите блок `# Milsi` из файла настроек оболочки (`~/.bashrc`, `~/.zshrc` или `~/.profile`):

```bash
rm -rf ~/.milsi
```

Как выбрать другую папку, точную версию или установку без вопросов, написано на странице [Параметры установщика](../reference/installers).

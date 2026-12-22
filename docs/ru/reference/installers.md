---
description: Параметры программы установки и переменные окружения установочных скриптов.
---

# Параметры установщика

Эта страница нужна для автоматической установки, другой папки или точной версии. Обычная установка описана на странице [Установка](../guide/installation).

## Программа установки {#setup-program}

`milsi-setup` показывает меню. С этими параметрами она может работать и без вопросов:

| Параметр | Значение |
|----------|----------|
| `-y`, `--yes` | Выбирает ответы по умолчанию и ничего не спрашивает |
| `--dir <folder>` | Устанавливает в другую папку |
| `--milsi-version <version>` | Устанавливает точную версию вместо последней |
| `--no-modify-path` | Не меняет `PATH` |
| `--offline` | Устанавливает копию из самого установщика, без интернета |
| `--uninstall` | Удаляет Milsi. Другие файлы в папке остаются |

Например, установка без вопросов в другую папку:

```powershell
milsi-setup-x86_64-pc-windows-msvc.exe --yes --dir D:\tools\milsi
```

Если вы указывали `--dir` при установке, укажите ту же папку и вместе с `--uninstall`.

Программа установки есть и для Linux: `milsi-setup-x86_64-unknown-linux-gnu` и `milsi-setup-aarch64-unknown-linux-gnu`.

## Установочные скрипты {#install-scripts}

`install.ps1` и `install.sh` читают переменные окружения:

| Переменная | Значение |
|------------|----------|
| `MILSI_YES` | `1` — принять всё по умолчанию, без меню |
| `MILSI_HOME` | Папка Milsi. Программа попадёт в `bin` внутри неё. По умолчанию — `.milsi` в домашней папке |
| `MILSI_VERSION` | `latest` или точная версия |
| `MILSI_NO_MODIFY_PATH` | `1` — не менять `PATH` |
| `MILSI_BASE_URL` | Другой адрес для скачивания вместо релизов на GitHub |
| `MILSI_TARGET` | Только Linux. Выбирает сборку вручную, например `aarch64-unknown-linux-gnu` |
| `MILSI_PROFILE` | Только Linux. Файл настроек оболочки, в который добавится строка с `PATH` |

::: code-group

```bash [Linux]
curl -fsSL https://raw.githubusercontent.com/MilsiOS/milsi/main/install.sh | MILSI_YES=1 bash
```

```powershell [Windows]
$env:MILSI_YES = "1"
irm https://raw.githubusercontent.com/MilsiOS/milsi/main/install.ps1 | iex
```

:::

## Что меняется в системе {#changes-to-your-system}

| Система | Программа | PATH |
|---------|-----------|------|
| Windows | `%USERPROFILE%\.milsi\bin\milsi.exe` | Переменная `PATH` вашего пользователя |
| Linux | `~/.milsi/bin/milsi` | Одна строка в `~/.bashrc`, `~/.zshrc` или `~/.profile`, в зависимости от оболочки |

Права администратора установщикам не нужны.

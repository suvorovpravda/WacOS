# WacOS — русский перевод

> **État courant / Current status / Текущее состояние.** [FR / EN / RU](STATUS.md)
> Source unique actualisée / Single current source / Единый актуальный источник.

[English, оригинал автора](README.md) · [Français](README.fr.md) · Русский

<p align="center"><img src="docs/logo-256.png" alt="Логотип WacOS" width="128" height="128"></p>

**macOS поверх Windows 11: строка меню, Dock, Finder, Spotlight, Пункт управления и Liquid Glass на нативном Rust.**

[Звёзды](https://github.com/renzyxreal/WacOS/stargazers) · [Загрузки](https://github.com/renzyxreal/WacOS/releases) · [Форки](https://github.com/renzyxreal/WacOS/forks) · [Последняя сборка](https://github.com/renzyxreal/WacOS/releases/latest) · [Официальный GitLab](https://gitlab.com/renzyx/WacOS) · [Discord WacOS](https://discord.gg/bDVydgSKPv) · [Поддержать renzyx](https://buymeacoffee.com/renzyx).

Справочный перевод проекта его автора. Заявления исходного проекта не все проверены Ardoise. Этот персональный форк предназначен для некоммерческого участия в WacOS по направлениям VOX и LIMEN; распространение исключено.

![Пять тем WacOS](docs/screenshots/themes.png)

System 1, Leopard, Sequoia, Tahoe и Golden Gate. Выбор в System Settings > Appearance > Theme.

## О проекте

WacOS меняет внешний вид рабочего стола Windows 11: строка меню, Dock, Finder, Spotlight, Пункт управления, Liquid Glass и набор Mac-приложений. Работает поверх Windows; по заявлению автора, приложения, игры и драйверы остаются доступны. [Исходное демонстрационное видео](https://github.com/user-attachments/assets/02e58b90-9ccb-4b63-852a-8c0ebd2c3375).

## Возможности, заявленные автором

- Темы macOS 27 Golden Gate, macOS Tahoe, macOS Sequoia, Mac OS X Leopard и System 1 1984 года. Смена темы не меняет обои.
- **Liquid Glass** с преломлением фона в реальном времени.
- Dock, Spotlight, Пункт управления, Центр уведомлений, Mission Control, Launchpad и необязательная динамическая панель.
- Заголовки окон, уведомления и диалоги Открыть/Сохранить в стиле Mac вместо Windows, в том числе в других приложениях.
- Встроенные приложения: Finder, системные настройки, заметки, календарь, музыка, фото, просмотр, терминал, погода, карты и другие.
- Siri с ИИ: выбранный сервис с вашим ключом или модель на ПК.
- Нативный Rust, без Electron и WebView; автор заявляет около 1% одного ядра в простое.

**Новое в build 72 (историческая заметка автора):** тема System 1, пружинные анимации, динамические обои, Photo Booth, диалоги Mac и символы SF. Safari анонсирован для последующей сборки.

## Установка

1. Скачайте `WacOS-build-<N>.zip` из [официального релиза](https://github.com/renzyxreal/WacOS/releases/latest) и распакуйте.
2. Запустите `WacOSSetup.exe`, выберите весь WacOS, только приложения или только заголовки окон.
3. Выберите тему в System Settings > Appearance > Theme.

Для возврата к Windows автор рекомендует удалить WacOS через Settings > Apps > Installed apps > WacOS или снова открыть программу установки. Документированные сочетания: `Ctrl+Alt+Shift+F12` для выхода; `Ctrl+Alt+Shift+F11` для аварийного возврата Explorer. Поведение зависит от версии и подлежит проверке.

## Безопасность

По словам автора, исходный код доступен полностью, телеметрии и аккаунта нет, установка осуществляется для пользователя без сервисов, драйверов и административных прав. Код заголовков не загружается в игры с античитом. Автор считает антивирусные предупреждения, связанные с оболочкой и клавиатурными перехватами, эвристическими; это **не доказательство безопасности** и не основание отключать защиту. Необходимо проверять официальные файлы и настройки.

## Участие и поддержка

PR приветствуются. [Руководство](CONTRIBUTING.md#ru) включает условия сборки; присоединяйтесь к [Discord](https://discord.gg/bDVydgSKPv). [История звёзд](https://www.star-history.com/?repos=renzyxreal%2FWacOS&type=date&legend=top-left).

WacOS бесплатен; автор развивает его в свободное время. [Поддержка renzyx](https://buymeacoffee.com/renzyx), отметка звездой или распространение ссылки на официальный репозиторий помогают проекту.

## Лицензия

**WacOS — source-available, а не open source.** Copyright (c) 2026 renzyxx, все права защищены. Применяется оригинальная [LICENSE](LICENSE).

- Разрешено читать код, собирать и запускать WacOS на собственных ПК в личных целях и отправлять PR.
- Без письменного разрешения запрещено переносить код или его части в другой проект, распространять WacOS (зеркала, переупаковки, модифицированные сборки) или использовать его коммерчески.
- Для повторного использования или портирования сначала откройте issue и получите разрешение.

Иконки, шрифты, звуки, обои Apple и сторонние наборы иконок и курсоров, включённые в сборку, не подпадают под лицензию WacOS. Они принадлежат правообладателям и предназначены лишь для личного применения.

**Экспериментальный экран блокировки Mac (`tools\authux`):** основан на [AuthUX](https://github.com/world-windows-federation/AuthUX) World Windows Federation и участников (wiktorwiktor12, Amrsatrio, rounk-ctrl, AM_Erizur, aubymori, CatmanFan, LuisYeah1234-hub, Isabella Lulamoon, __haeppy), который основан на декомпиляции [ConsoleLogon](https://github.com/world-windows-federation/ConsoleLogon). Это отдельная программа под GPL-3.0, не лицензия WacOS; изменённые исходники прилагаются к выпускам, куда она включена. Благодарность всем участникам.

Apple, macOS, Finder и связанные имена и иконки принадлежат Apple Inc. Это личный некоммерческий проект, не связанный с Apple. Включённые ресурсы предназначены только для личного использования.

Перевод исходного английского README (blob `f696685f1f4e0f9972c07297359a585df6bc985f`). Оригинальный текст и лицензия имеют приоритет.

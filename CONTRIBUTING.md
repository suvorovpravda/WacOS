# Contributing to WacOS

Thanks for wanting to help! Before you open a pull request, please read this.

**Join the Discord:** [discord.gg/bDVydgSKPv](https://discord.gg/bDVydgSKPv). That is where we talk about what is being worked on, test builds and answer questions about the code before you start a PR.

## Who is listed as a contributor

The contributors list is for people who really build WacOS. You show up as a contributor once you have
**at least 10 merged commits with meaningful changes**: new features, real bug fixes, performance work.

Changes that don't count toward the 10:

- typo fixes, single strings, README or documentation tweaks;
- formatting, renames or comment-only changes;
- generated or bulk changes without real work behind them.

Until you reach 10 meaningful commits, your pull request may be rewritten and merged as a commit of mine, without
co-author credit. Contributors who fall below this bar may be removed from the history.

## Pull requests

- One topic per pull request, with a short description of what changed and how you tested it.
- New options start **off by default** unless they fix a bug.
- WacOS is Rust only since build-63: send changes to the code in `rust-teste/`. The old
  C++ code in `src/` is frozen and pull requests to it are closed.
- Build it with `rust-teste\build-rust.ps1 -Unica` (needs [Rust](https://rustup.rs) with the MSVC toolchain plus
  `rustup target add i686-pc-windows-msvc`, and Visual Studio 2022 Build Tools with the Windows SDK) and test it on your PC before opening the pull request.
- Don't add third-party code, icons, fonts or sounds without saying where they come from and under which license.
- By sending a pull request you agree that it is released under the WacOS license (see [LICENSE](LICENSE)).

## Bugs

Open an issue with your WacOS build (System Settings > General > About), your Windows version, your graphics card and
`%LOCALAPPDATA%\Programs\WacOS\bin\shell.log`. Issues without any information may be closed.


---

**Traductions informatives du guide original de renzyxreal/WacOS ; l'anglais ci-dessus et LICENSE restent les références. / Informative translations; the upstream English text above and LICENSE remain the references. / Справочные переводы; оригинальный английский текст выше и LICENSE остаются основными документами.**

<a id="fr"></a>
## Contribuer à WacOS — français

Merci de vouloir aider ! Avant d'ouvrir une PR, lisez ce guide. Rejoignez le [Discord WacOS](https://discord.gg/bDVydgSKPv) pour suivre les travaux, tester les builds et poser les questions sur le code avant une PR.

### Qui figure parmi les contributeurs

L'auteur réserve la liste aux personnes qui développent réellement WacOS : au moins 10 commits fusionnés apportant des changements significatifs (fonctionnalités, véritables corrections ou performances). Ne comptent pas les corrections de coquilles, chaînes isolées, retouches de README/documentation, formatage, renommage, commentaires seuls, modifications générées ou en masse sans travail réel. Avant d'atteindre ces dix commits, une PR peut être réécrite et fusionnée par l'auteur sans mention de co-auteur. Les contributeurs en dessous du seuil peuvent être retirés de l'historique.

### Pull requests

- Un sujet par PR, courte description des changements et des essais.
- Nouvelles options désactivées par défaut sauf correction de bug.
- Depuis build-63, WacOS est uniquement Rust : modifier `rust-teste/`. L'ancien C++ dans `src/` est gelé et les PR correspondantes sont fermées.
- Compiler avec la commande exacte indiquée dans le texte original, avec Rust MSVC, la cible i686 indiquée et Visual Studio 2022 Build Tools avec Windows SDK ; tester sur un PC avant d'ouvrir une PR.
- Indiquer la provenance et la licence de tout code, icône, police ou son tiers ajouté.
- Une PR est soumise aux conditions de la [licence WacOS](LICENSE).

### Bugs

Dans un issue, préciser la build WacOS (Réglages système > Général > À propos), la version Windows, la carte graphique et le journal indiqué dans le texte original. Les tickets sans informations peuvent être fermés. Ne publiez pas de données confidentielles dans les journaux.

<a id="ru"></a>
## Участие в WacOS — русский

Спасибо за желание помочь! Прочитайте руководство перед созданием PR. Присоединяйтесь к [Discord WacOS](https://discord.gg/bDVydgSKPv), где обсуждаются текущие работы, испытания сборок и вопросы кода до открытия PR.

### Кто включается в список участников

Автор включает в список тех, кто действительно разрабатывает WacOS: не менее 10 объединённых коммитов с существенными изменениями (функции, реальные исправления, производительность). Не учитываются исправления опечаток, отдельных строк, README и документации, форматирование, переименования, изменения только комментариев, сгенерированные или массовые изменения без реальной работы. До десяти таких коммитов PR может быть переписана и объединена автором без указания соавтора. Участники, не соответствующие порогу, могут быть исключены из истории.

### Pull requests

- Одна тема на PR, краткое описание изменений и проведённых испытаний.
- Новые параметры по умолчанию выключены, кроме исправления ошибки.
- Начиная с build-63 WacOS написан только на Rust: изменения вносятся в `rust-teste/`. Старый код C++ в `src/` заморожен, соответствующие PR закрываются.
- Выполните точную команду сборки из оригинального текста с Rust MSVC, указанной целью i686 и Visual Studio 2022 Build Tools с Windows SDK; испытайте на ПК перед открытием PR.
- Для стороннего кода, иконок, шрифтов и звуков указывайте происхождение и лицензию.
- Отправляя PR, вы принимаете условия [лицензии WacOS](LICENSE).

### Ошибки

В issue укажите сборку WacOS (System Settings > General > About), версию Windows, видеокарту и файл журнала, указанный в оригинальном тексте. Issue без сведений может быть закрыт. Не публикуйте конфиденциальные данные в журналах.

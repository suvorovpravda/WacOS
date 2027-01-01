# LIMEN-02 · Cartes de Mon PC / My PC cards / Карточки «Мой ПК»

**Candidat local / Local candidate / Локальный кандидат** · `suvorovpravda/WacOS` · `feat/limen-02-cards`

**Base vérifiée / Verified base / Проверенная база** · `feat/limen-integrated-01` · `f77fb5df3178fb8e3a33a6f11c5382ae60197c12`

## Français

**Réglages Système → Dynamic Island → Cartes de Mon PC**. Avec l’îlot activé, ouvrez la ligne sous « Taille à l’ouverture ». Choisissez la position de chaque carte ou « Masquer ». Deux aperçus schématiques présentent la même disposition adaptée à chaque taille. Par exemple, placez Réseau en premier et masquez Mémoire. L’onglet Système en taille normale ou compacte affiche Réseau puis CPU. Mon PC en taille moyenne ou grande affiche aussi le GPU à droite.

- **Appliquer** enregistre uniquement une disposition modifiée. **Annuler** ou quitter la page abandonne le brouillon. **Par défaut** restaure l’aperçu initial, puis **Appliquer** confirme. La lecture d’une configuration absente, invalide ou dupliquée conserve l’ordre d’origine sans migration.
- Le GPU reste propre aux deux panneaux. Au moins une carte CPU, Mémoire ou Réseau reste visible. Une page Mon PC déjà masquée reste masquée. Les disques et le pied de panneau restent indépendants de la rangée de cartes. Masquer une carte change l’affichage, les compteurs existants restent en place.
- Mon PC reste en lecture seule. La première mesure différentielle, une lecture impossible ou un compteur absent donnent « — ». Un zéro mesuré reste visible. La courbe repart après une interruption. Le compteur réseau compare les interfaces Ethernet et Wi-Fi communes aux deux lectures. Le panneau ne relit plus la batterie après avoir vérifié sa disponibilité.
- [#1483](https://github.com/renzyxreal/WacOS/pull/1483) a été examinée séparément. Ses emplacements de veille et sa rotation d’informations s’accompagnent de modifications de la barre de menus, des raccourcis d’alimentation et d’Alt+Tab. Aucun bloc repris. Aucun changement de la voix, des connexions IA, d’iSla, du survol ou des identifiants historiques.

**Résultat.** Les 10 tests portables sont passés, dont les 7 tests autonomes du modèle et des mesures. Le parcours de référence échoue sur la ligne absente. Le même parcours passe pour les quatre tailles avec l’adaptateur local. Le contrôle croisé Windows x64 est passé avec 21 avertissements sur du code inchangé. Aucune application Windows liée ou lancée, aucune CI relancée. L’adaptateur exécute les fonctions Rust de la page, les commandes, la sérialisation en mémoire et la préparation du dessin des cartes. Les capteurs, la navigation et la surface de dessin sont simulés. Le mode photo charge la même disposition, sa sortie n’a pas été vérifiée.

**Recette Windows encore nécessaire**

1. Depuis les réglages réels, répéter l’exemple en FR, EN et RU. Vérifier la recherche, la navigation clavier, le clic, le retour arrière, les menus et le blocage du dernier masquage. Contrôler Annuler, Appliquer, le rechargement du Shell, le fichier sur disque après redémarrage et le retour par défaut.
2. Tester les quatre tailles, les styles encoche, îlot et notifications seules, le survol activé et désactivé, la page masquée puis réaffichée, deux écrans à 100/150/200 % et les animations réduites. Vérifier le cadrage, les libellés, les courbes et l’absence de zone cliquable sur les cartes.
3. Vérifier l’ouverture à froid, le repos réel, le réseau déconnecté puis rétabli, un GPU sans NVML, des compteurs PDH manquants, un disque amovible et une machine sans batterie. Comparer les valeurs aux compteurs Windows, puis mesurer fluidité et consommation. Les données d’exemple du mode photo ne valident pas les capteurs.

## English

**System Settings → Dynamic Island → My PC cards**. Enable the island and open the row below “Size when open”. Pick a position for each card or choose Hide. Two schematic previews show the same arrangement at each size. For example, put Network first and hide Memory. The System tab in normal and compact sizes shows Network then CPU. My PC in medium and large sizes adds GPU on the right.

- **Apply** saves only a changed layout. **Cancel** or leaving the page discards the draft. **Default** restores the original preview, then **Apply** confirms. Missing, invalid or duplicate entries fall back to the original order without migration.
- GPU remains exclusive to the two panels. At least one of CPU, Memory or Network stays visible. A hidden My PC page stays hidden. Disks and the footer remain separate. Hiding a card affects presentation only, with the original counters still in use.
- My PC is read-only. The first differential reading, a failed read or an absent counter shows “—”. A measured zero stays visible. Graphs restart after a gap. Network rates compare Ethernet and Wi-Fi adapters present in both samples. The panel uses one validated battery reading.
- [#1483](https://github.com/renzyxreal/WacOS/pull/1483) was reviewed separately. Its idle slots and rotation also involve menu bar changes, power shortcuts and Alt+Tab. No hunks were imported. Voice, AI connections, iSla, hover behavior and existing identifiers are unchanged.

**Result.** All 10 portable tests passed, including the 7 standalone layout and measurement tests. The baseline workflow fails on the missing row. The same workflow passes in all four sizes with the local adapter. The Windows x64 cross-check passed with 21 warnings in unchanged code. No Windows application was linked or launched, and no CI was run. The adapter runs the Rust page functions, actions, in-memory serialization and card drawing logic with substitute sensors, navigation and drawing surface. Photo mode reads the same layout. Its output remains unverified.

**Windows graphical checks still needed**

1. Repeat the example in real Settings in FR, EN and RU. Check search, keyboard navigation, clicks, Back, menus and the last-card guard. Verify Cancel, Apply, Shell reload, persistence on disk after restart and restoring defaults.
2. Cover all four sizes, notch, pill and notifications-only styles, hover on and off, hiding and restoring the page, two displays at 100/150/200% DPI and reduced motion. Check clipping, labels, graphs and that cards have no click actions.
3. Check cold start, genuine idle, network loss and recovery, GPU without NVML, missing PDH counters, removable storage and no battery. Compare against Windows counters and measure smoothness and resource use. Photo fixtures cannot validate hardware readings.

## Русский

**Системные настройки → Динамический остров → Карточки «Мой ПК»**. Включите остров и откройте строку под пунктом «Размер при открытии». Выберите позицию каждой карточки или пункт «Скрыть». Два схематических предпросмотра показывают расположение для разных размеров. Например, поставьте «Сеть» на первое место и скройте «Память». В обычном и компактном режимах на вкладке «Система» будут «Сеть» и CPU. На средней и большой панелях «Мой ПК» справа добавится GPU.

- **Применить** сохраняет только изменённый порядок и видимость. **Отменить** или выход со страницы сбрасывает черновик. **По умолчанию** возвращает исходный вид в предпросмотре, затем нажмите **Применить**. Если ключа нет, значение неверно или содержит повторы, используется исходный порядок без миграции.
- GPU доступен только на двух панелях. Хотя бы одна из карточек CPU, «Память» или «Сеть» остаётся видимой. Скрытая страница «Мой ПК» не включается автоматически. Диски и нижняя строка независимы от карточек. Скрытие меняет только отображение, сбор данных остаётся прежним.
- «Мой ПК» доступен только для чтения. При первом замере по разности счётчиков, ошибке чтения или отсутствии данных выводится «—». Измеренный ноль остаётся видимым. После разрыва график начинается заново. Скорость сети рассчитывается по адаптерам Ethernet и Wi-Fi, присутствующим в обоих замерах. Панель использует одно проверенное показание батареи.
- [#1483](https://github.com/renzyxreal/WacOS/pull/1483) рассмотрена отдельно. Помимо элементов и смены данных в режиме ожидания, она затрагивает строку меню, сочетания клавиш управления питанием и Alt+Tab. Код не переносился. Голос, подключения ИИ, iSla, поведение при наведении и существующие идентификаторы сохранены.

**Результат.** Пройдены все 10 переносимых тестов, включая 7 автономных тестов раскладки и измерений. На исходной версии сценарий останавливается из-за отсутствия строки. На кандидате он проходит для всех четырёх размеров с локальным адаптером. Перекрёстная проверка Windows x64 прошла с 21 предупреждением в неизменённых блоках. Компоновка и запуск приложений Windows не выполнялись, CI не запускалась. Адаптер выполняет функции страницы на Rust, команды, сериализацию в памяти и подготовку отрисовки карточек. Навигация, датчики и поверхность рисования имитируются. Режим снимка читает ту же настройку, изображение не проверялось.

**Что ещё проверить в Windows**

1. Повторить пример в настоящих настройках на FR, EN и RU. Проверить поиск, клавиатуру, мышь, возврат, меню и запрет скрытия последней карточки. Проверить отмену, применение, обновление Shell, сохранение на диск после перезапуска и возврат к исходному виду.
2. Проверить все четыре размера, вырез, капсулу и показ только при уведомлениях, открытие при наведении и без него, скрытие и возврат страницы, два дисплея при 100/150/200 % и сокращённую анимацию. Проверить границы, подписи, графики и отсутствие действий по щелчку на карточках.
3. Проверить первый запуск, реальный простой, отключение и восстановление сети, GPU без NVML, недоступные счётчики PDH, съёмный диск и отсутствие батареи. Сравнить значения со счётчиками Windows, измерить плавность и расход ресурсов. Пример в режиме снимка не проверяет датчики.

## Références / References / Источники

- [LIMEN-01](https://github.com/suvorovpravda/WacOS/blob/f77fb5df3178fb8e3a33a6f11c5382ae60197c12/LIMEN-INTEGRATED-01.md) · Siri `45cc8f0` · [#1523 BlushTTV](https://github.com/renzyxreal/WacOS/pull/1523) · [#1480 Eternity070628](https://github.com/renzyxreal/WacOS/pull/1480) · [#1627 Badalemo](https://github.com/renzyxreal/WacOS/pull/1627)
- [#1483 santhoshg-io](https://github.com/renzyxreal/WacOS/pull/1483) · `3866912da9eeadaf6220d0094bb453ff6f62b0e6` · 18 fichiers / files / файлов · +3035 −210 · revue seule / review only / только анализ
- [CONTRIBUTING.md](https://github.com/suvorovpravda/WacOS/blob/f77fb5df3178fb8e3a33a6f11c5382ae60197c12/CONTRIBUTING.md) · [WacOS Source-Available License](https://github.com/suvorovpravda/WacOS/blob/f77fb5df3178fb8e3a33a6f11c5382ae60197c12/LICENSE) · © 2026 renzyxx · [THIRD-PARTY-NOTICES.md](https://github.com/suvorovpravda/WacOS/blob/f77fb5df3178fb8e3a33a6f11c5382ae60197c12/THIRD-PARTY-NOTICES.md) · usage personnel non commercial, sans redistribution / personal non-commercial use, no redistribution / личное некоммерческое использование без распространения

## Fichiers du diff / Patch files / Файлы патча

| Fichier / File / Файл | FR | EN | RU |
|---|---|---|---|
| `rust-teste/apps/ajustes/src/paginas2.rs` | Sous-page et aperçu | Subpage and preview | Страница и предпросмотр |
| `rust-teste/comum/src/ilha_pc.rs` | Ordre, colonnes et tests | Order, columns and tests | Порядок, колонки и тесты |
| `rust-teste/comum/src/lib.rs` | Module partagé | Shared module | Общий модуль |
| `rust-teste/comum/idioma/idioma_fr.inc` | Français | French | Французский |
| `rust-teste/comum/idioma/idioma_en.inc` | Anglais | English | Английский |
| `rust-teste/comum/idioma/idioma_ru.inc` | Russe | Russian | Русский |
| `rust-teste/shell/src/ilha.rs` | Chargement, petites tailles, test des valeurs | Reload, smaller views, value test | Загрузка, малые режимы, тест значений |
| `rust-teste/shell/src/ilha_medidas.rs` | Mesures et tests | Samples and tests | Измерения и тесты |
| `rust-teste/shell/src/ilha_painel.rs` | Panneaux, GPU et disques | Panels, GPU and disks | Панели, GPU и диски |
| `LIMEN-02.md` | Rapport | Report | Отчёт |

**Clé unique / Single key / Единственный ключ** · `ilha_pc_cartoes` · défaut / default / по умолчанию `cpu,mem,gpu,net` · exemple / example / пример `net,cpu,gpu`

**Inchangés / Unchanged / Без изменений** · `ilha_tamanho`, `ilha_estilo`, `ilha_passar` (200 ms), `ilha_ocultas` (`Meu PC`), `ilha_cc_ocultos`, `TAB_STATS`, `SECOES`.

## Preuves / Evidence / Проверки

Linux x86_64 · rustc / Cargo 1.101.0 · `rust-teste/` · hors dépôt / external test files / вне репозитория `LIMEN-02-check.py`, `LIMEN-02-tests.log`.

| Commande / Command / Команда | Résultat / Result / Итог |
|---|---|
| `python3 LIMEN-02-check.py --base` | 101 · `Missing Settings row: Cartões do Meu PC` · attendu / expected / ожидаемо |
| `rustc --edition=2021 --test comum/src/ilha_pc.rs -o layout && ./layout` | 3/3 · 63 dispositions / layouts / раскладки |
| `rustc --edition=2021 --test shell/src/ilha_medidas.rs -o medidas && ./medidas` | 4/4 · CPU, RAM, GPU, PDH, Ethernet, Wi-Fi |
| `python3 LIMEN-02-check.py` | 10/10 = 3 + 4 + 1 valeurs / values / значения + 1 parcours / workflow / сценарий + 1 FR/EN/RU |
| `cargo check --offline --locked --target x86_64-pc-windows-msvc -p wacos-comum -p wacos-ajustes -p wacos-shell --all-targets -j 1` | 0 · Settings 5, Shell 16 avertissements / warnings / предупреждений |
| `git diff --check` | 0 |

Le diff appliqué puis inversé dans un index temporaire restitue exactement l’arbre Git initial. / Applying and reversing the patch in a temporary index restores the exact original Git tree. / Применение и отмена патча во временном индексе точно восстанавливают исходное дерево Git.

**Retour au code d’origine / Source rollback / Откат исходников** · à la racine sur le candidat intact / from the repository root on the unchanged candidate / из корня репозитория на неизменённом кандидате

```sh
git apply --reverse --check LIMEN-02.patch
git apply --reverse LIMEN-02.patch
```

La version antérieure ignore la nouvelle clé. / The earlier version ignores the new key. / Предыдущая версия игнорирует новый ключ.

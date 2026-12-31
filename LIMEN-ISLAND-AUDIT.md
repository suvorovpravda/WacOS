# LIMEN — Dynamic Island research / Recherche sur l’îlot / Исследование динамической панели

[Français](#fr) · [English](#en) · [Русский](#ru)

> Personal, non-commercial WacOS contribution research only. Upstream: [renzyxreal/WacOS](https://github.com/renzyxreal/WacOS). The original licence and copyright remain unchanged. No derivative distribution.

<a id="fr"></a>
## Français

**LIMEN** étudie l'îlot natif de WacOS dans son ensemble. **VOX** reste le chantier vocal distinct. WacOS est l'unique référence technique ; iSla n'est pas une dépendance de LIMEN. Les travaux sur ce fork visent exclusivement des contributions amont. Le projet reste non commercial et aucun code WacOS ne sera copié vers un projet distinct sans permission écrite.

### Inventaire build-74
- [Îlot](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/shell/src/ilha.rs) : modes encoche, pilule et activité ; agrandissement au survol, tailles, échelle, moniteurs, verre. Onglets média, minuteur, presse-papiers/transfert, estante de fichiers, statistiques ; IA et Claude facultatifs.
- [Réglages](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/apps/ajustes/src/paginas2.rs) : activation au survol, notification, volume, pochette, confidentialité, mascotte. [Voix](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/shell/src/voz.rs) : écoute du nom, dictée, voix, interruption, liaison Siri. [Transcription](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/shell/src/voz_ouvir.rs) : la sélection Whisper peut encore basculer vers Groq si configuré ; étudier un mode local strict, distinct de la contribution graphique.
- Le code de l'îlot est identique entre build-74 et main à cette vérification (blob d8c09685a97430f0770514eb5ee26afd64d4b0e5). Présence du code ≠ recette fonctionnelle. Le labo a vérifié WacOS par compte standard, pas chaque fonction de l'îlot.

### Triage, éviter les doublons
| Défaut signalé | Travail existant |
|---|---|
| Animation lente [#1399](https://github.com/renzyxreal/WacOS/issues/1399) | PR [#1523](https://github.com/renzyxreal/WacOS/pull/1523) ouverte |
| Pochette incorrecte [#1431](https://github.com/renzyxreal/WacOS/issues/1431) | PR [#1480](https://github.com/renzyxreal/WacOS/pull/1480) ouverte |
| Disparition au retour bureau [#1579](https://github.com/renzyxreal/WacOS/issues/1579) | PR [#1627](https://github.com/renzyxreal/WacOS/pull/1627) ouverte |
| Améliorations de la présentation oisive | PR [#1483](https://github.com/renzyxreal/WacOS/pull/1483) ouverte |
| Barre de menus au-dessus de l'îlot, emojis monochromes | PR [#1232](https://github.com/renzyxreal/WacOS/pull/1232), [#1245](https://github.com/renzyxreal/WacOS/pull/1245) fusionnées ; vérifier les régressions |

Prochaine recette : états et focus, survol/clic/clavier, plein écran et Afficher le bureau, DPI/moniteurs multiples, événements simultanés et expiration, notifs média/minuteur/presse-papiers/fichiers, vie privée et authentification. Mesurer la fluidité réellement, sans déduire une performance d'une annonce. Tester uniquement sur poste de laboratoire, avec retour propriétaire et aucune intervention sur l'ordinateur principal. Aucune PR ouverte par ce document.

<a id="en"></a>
## English

**LIMEN** studies the entire native WacOS Dynamic Island. **VOX** remains the separate voice project. WacOS is the sole technical reference; iSla is not a LIMEN dependency. This fork is for upstream contributions only, non-commercial. No WacOS code may be reused in a separate project without written permission.

### Build-74 inventory
- [Island](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/shell/src/ilha.rs): notch, pill, activity-only modes; hover expansion, sizes, scaling, displays, glass. Tabs for media, timer, clipboard/transfer, file shelf, system statistics, optional AI and Claude.
- [Settings](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/apps/ajustes/src/paginas2.rs): hover, notifications, volume, cover artwork, privacy, mascot. [Voice](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/shell/src/voz.rs): wake name, speech recognition, output, interruption and Siri handoff. [Transcription](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/shell/src/voz_ouvir.rs): selecting Whisper can still fall back to configured Groq; investigate a strict local mode separately from graphics work.
- Island source matches build-74 and main at check (blob d8c09685a97430f0770514eb5ee26afd64d4b0e5). Source presence is not runtime qualification. Standard-account WacOS startup was observed in a lab; individual island functions have not been independently qualified.

### Existing work — avoid duplicates
| Reported issue | Existing work |
|---|---|
| Slow animation [#1399](https://github.com/renzyxreal/WacOS/issues/1399) | Open PR [#1523](https://github.com/renzyxreal/WacOS/pull/1523) |
| Incorrect artwork [#1431](https://github.com/renzyxreal/WacOS/issues/1431) | Open PR [#1480](https://github.com/renzyxreal/WacOS/pull/1480) |
| Show Desktop hides island [#1579](https://github.com/renzyxreal/WacOS/issues/1579) | Open PR [#1627](https://github.com/renzyxreal/WacOS/pull/1627) |
| Idle appearance enhancements | Open PR [#1483](https://github.com/renzyxreal/WacOS/pull/1483) |
| Menu bar above island, monochrome emoji | Merged PRs [#1232](https://github.com/renzyxreal/WacOS/pull/1232), [#1245](https://github.com/renzyxreal/WacOS/pull/1245); regression tests needed |

Next qualification: state transitions and focus, hover/click/keyboard, fullscreen and Show Desktop, multiple displays and DPI, simultaneous activities and expiry, media/timer/clipboard/file integration, privacy and authorization. Measure actual responsiveness. Test only in a lab with documented owner recovery, without changing the host. This document does not open a PR.

<a id="ru"></a>
## Русский

**LIMEN** исследует всю встроенную динамическую панель WacOS. **VOX** остаётся отдельным голосовым проектом. WacOS — единственная техническая основа; iSla не является зависимостью LIMEN. Форк предназначен только для некоммерческих предложений в исходный проект. Повторное использование кода WacOS в другом проекте требует письменного разрешения.

### Возможности build-74
- [Панель](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/shell/src/ilha.rs): вырез, компактная капсула, отображение при активности; раскрытие при наведении, размеры, масштабирование, мониторы, стекло. Вкладки медиа, таймер, буфер обмена, полка файлов, системные показатели; необязательные ИИ и Claude.
- [Настройки](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/apps/ajustes/src/paginas2.rs): наведение, уведомления, громкость, обложки, приватность, маскот. [Голос](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/shell/src/voz.rs): имя активации, распознавание, озвучивание, прерывание и передача в Siri. [Транскрипция](https://github.com/renzyxreal/WacOS/blob/build-74/rust-teste/shell/src/voz_ouvir.rs): выбор Whisper всё ещё допускает переход к настроенному Groq; строгий локальный режим следует исследовать отдельно от графики.
- Исходник панели идентичен в build-74 и main на момент проверки (blob d8c09685a97430f0770514eb5ee26afd64d4b0e5). Наличие кода не доказывает работоспособность. В лаборатории проверен запуск WacOS из обычной учётной записи, но не функции панели по отдельности.

### Известные задачи — без дублирования
| Проблема | Существующая работа |
|---|---|
| Медленная анимация [#1399](https://github.com/renzyxreal/WacOS/issues/1399) | Открытый PR [#1523](https://github.com/renzyxreal/WacOS/pull/1523) |
| Неверная обложка [#1431](https://github.com/renzyxreal/WacOS/issues/1431) | Открытый PR [#1480](https://github.com/renzyxreal/WacOS/pull/1480) |
| Исчезновение панели при показе рабочего стола [#1579](https://github.com/renzyxreal/WacOS/issues/1579) | Открытый PR [#1627](https://github.com/renzyxreal/WacOS/pull/1627) |
| Внешний вид в режиме ожидания | Открытый PR [#1483](https://github.com/renzyxreal/WacOS/pull/1483) |
| Меню перекрывает панель, монохромные эмодзи | Объединённые PR [#1232](https://github.com/renzyxreal/WacOS/pull/1232), [#1245](https://github.com/renzyxreal/WacOS/pull/1245); нужны регрессионные тесты |

Далее: испытания состояний и фокуса, наведения/клика/клавиатуры, полноэкранного режима, показа рабочего стола, нескольких мониторов и DPI, одновременных событий и их завершения, медиа, таймера, буфера обмена, файлов, приватности и разрешений. Измерять реальную отзывчивость. Испытания только в лаборатории с документированным восстановлением владельцем, без изменения основной системы. Этот документ не создаёт PR.

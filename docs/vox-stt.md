# VOX · Whisper · FR / EN / RU

## Français

**Activer.** Dans Réglages → Dynamic Island → Assistant vocal → Comprendre la parole, choisissez **Whisper (local uniquement)**. Le sélecteur apparaît quand l’assistant vocal est activé. La sélection seule ne télécharge rien. Pour quitter ce mode, choisissez explicitement une autre option. Le réglage initial reste `auto`. Le choix Whisper historique permet toujours un repli vers Groq si le service est configuré, ou vers Windows si aucun moteur n’est disponible au départ.

**Portée.** Seul Whisper sur ce PC reçoit l’audio de transcription (STT), via le serveur existant sur `127.0.0.1`. Si le moteur ou le modèle manque, la dictée refuse de démarrer avant la capture. Si Whisper échoue pendant la transcription, le message d’erreur remplace le résultat. L’interruption vocale suit la même règle. La détection du nom, si activée, se met en pause en l’absence de Whisper ou après dix minutes d’inactivité. Une dictée manuelle, par exemple Win+J, peut la relancer.

Le modèle de langage (LLM, `siri_provedor`) peut recevoir le texte reconnu et la synthèse vocale (TTS, `ilha_ia_motor`) peut recevoir le texte de la réponse. Vérifiez séparément ces réglages. Le mode agent et les confirmations restent inchangés.

**Contrat pour LIMEN.** Lire et écrire uniquement `ilha_ia_ouvir=whisper_local` pour activer ce choix, avec la constante `comum::whisper::SOMENTE_LOCAL`. Conserver `ilha_whisper_modelo` et les autres fournisseurs. Afficher l’état avec `comum::whisper::pronto` sur le modèle choisi. Ce contrôle vérifie les fichiers. Le démarrage peut encore échouer. Présenter `voz::Tipo::Erro` comme une erreur, sans en faire une demande. L’îlot actuel ne propose pas encore ce choix. Sélectionner une autre source dans l’îlot remplace le réglage. Utiliser un Shell compatible, car un ancien Shell traite les valeurs inconnues comme `auto`. La modification prend effet une fois chargée par le Shell et ne rappelle aucune requête déjà envoyée.

## English

**Enable.** In Settings → Dynamic Island → Voice assistant → Understand speech, choose **Whisper (local only)**. The selector appears when the voice assistant is enabled. Selecting this mode downloads nothing. Choose another option explicitly to leave it. The default remains `auto`. The original Whisper option still allows fallback to configured Groq, or to Windows when no engine is available at the start.

**Scope.** Only Whisper on this PC receives audio for speech-to-text (STT), using the existing server on `127.0.0.1`. If the engine or model is missing, dictation stops before capture. A transcription failure returns an error instead of a result. Voice interruption follows the same rule. If enabled, wake word detection pauses when Whisper is unavailable or after ten idle minutes. Manual dictation, for example Win+J, can resume it.

The language model (LLM, `siri_provedor`) may receive the transcript and text-to-speech (TTS, `ilha_ia_motor`) may receive the reply. Check those settings separately. Agent mode and confirmations are unchanged.

**LIMEN contract.** To activate this option, read and write only `ilha_ia_ouvir=whisper_local`, using `comum::whisper::SOMENTE_LOCAL`. Preserve `ilha_whisper_modelo` and all other providers. Show readiness with `comum::whisper::pronto` on the selected model. It checks files. Startup can still fail. Display `voz::Tipo::Erro` as an error and never submit it as a request. The current island does not yet list this option. Choosing another source there replaces the setting. Use a compatible Shell because older versions interpret unknown values as `auto`. The change takes effect when the Shell loads it and cannot recall requests already sent.

## Русский

**Включение.** В разделе «Настройки → Динамический остров → Голосовой ассистент → Распознавание речи» выберите **Whisper (только локально)**. Список доступен при включённом голосовом ассистенте. Сам выбор ничего не загружает. Для выхода из режима явно выберите другой вариант. По умолчанию остаётся `auto`. Прежний вариант Whisper по-прежнему допускает переход к настроенному Groq, а если в начале нет доступных движков, к Windows.

**Область действия.** Для распознавания речи (STT) аудио получает только Whisper на этом компьютере через существующий сервер на `127.0.0.1`. Если движок или модель отсутствует, диктовка прекращается до начала записи. При сбое распознавания вместо результата выводится ошибка. То же правило действует при голосовом прерывании. Если включено распознавание имени, оно приостанавливается при недоступности Whisper или после десяти минут бездействия. Его можно возобновить ручным запуском диктовки, например через Win+J.

Языковая модель (LLM, `siri_provedor`) может получить распознанный текст, а синтезатор речи (TTS, `ilha_ia_motor`) — текст ответа. Проверьте эти параметры отдельно. Режим агента и подтверждения действий сохранены.

**Контракт для LIMEN.** Для включения режима используйте только параметр `ilha_ia_ouvir=whisper_local` и константу `comum::whisper::SOMENTE_LOCAL`. Сохраните `ilha_whisper_modelo` и остальных поставщиков. Для отображения готовности вызовите `comum::whisper::pronto` с выбранной моделью. Функция проверяет наличие файлов. При запуске возможна ошибка. Показывайте `voz::Tipo::Erro` как ошибку и не передавайте её как запрос. В самом острове нового пункта пока нет. Выбор там другого источника заменит настройку. Используйте совместимую версию Shell, так как прежние версии считают неизвестное значение режимом `auto`. Изменение вступает в силу после загрузки настроек Shell и не отзывает ранее отправленные запросы.

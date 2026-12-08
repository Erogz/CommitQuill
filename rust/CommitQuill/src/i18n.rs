//! Interface translations.
//!
//! English is the key. Turkish lives inline at the call sites because it was
//! the first translation and every string already carries it. Every other
//! language is a table keyed by the English text, so adding a language is one
//! entry here and one row in the settings menu.

static GERMAN: &[(&str, &str)] = &[
    (" is not running", " läuft nicht"),
    ("50 char subject, 72 char body", "Betreff 50 Zeichen, Text 72 Zeichen"),
    ("50/72 rule", "50/72-Regel"),
    (
        "Any project folder, with or without git. CommitQuill remembers it.",
        "Jeder Projektordner, mit oder ohne git. CommitQuill merkt ihn sich.",
    ),
    ("App language", "App-Sprache"),
    ("Ask GitHub Releases once at startup.", "Fragt beim Start einmal GitHub Releases."),
    ("Auto", "Automatisch"),
    ("Back", "Zurück"),
    ("CHANGES", "ÄNDERUNGEN"),
    ("COMMIT MESSAGE", "COMMIT-NACHRICHT"),
    ("Change folder", "Ordner ändern"),
    ("Check again", "Erneut prüfen"),
    ("Check for updates", "Nach Updates suchen"),
    ("Checking Ollama...", "Ollama wird geprüft..."),
    ("Choose a project folder", "Projektordner wählen"),
    ("Choose a project folder first.", "Wähle zuerst einen Projektordner."),
    ("Choose a project folder to start.", "Wähle einen Projektordner zum Starten."),
    ("Choose local model", "Lokales Modell wählen"),
    ("Choose model", "Modell wählen"),
    ("Choose project folder", "Projektordner wählen"),
    ("Commit language", "Commit-Sprache"),
    (
        "CommitQuill reads your git diff and drafts a Conventional Commits message with a local model.",
        "CommitQuill liest dein git diff und schreibt daraus eine Conventional-Commits-Nachricht mit einem lokalen Modell.",
    ),
    (
        "CommitQuill writes messages with a local model server. Start one you already have, or install one below, then check again.",
        "CommitQuill schreibt Nachrichten mit einem lokalen Modellserver. Starte einen vorhandenen oder installiere unten einen und prüfe dann erneut.",
    ),
    ("Contacting local model", "Lokales Modell wird kontaktiert"),
    ("Copied to clipboard.", "In die Zwischenablage kopiert."),
    ("Copy", "Kopieren"),
    ("Copy command", "Befehl kopieren"),
    (
        "Could not copy. Select the message and press Ctrl+C.",
        "Kopieren fehlgeschlagen. Markiere die Nachricht und drücke Strg+C.",
    ),
    ("Could not start Ollama.", "Ollama konnte nicht gestartet werden."),
    (
        "Ctrl+Alt+G is taken by another app. Open the panel from the app menu or tray.",
        "Strg+Alt+G ist von einer anderen App belegt. Öffne das Fenster über das App-Menü oder das Tray.",
    ),
    (
        "Ctrl+Alt+G opens this panel anywhere. Closing the window hides it. If a tray icon is present, exit from its menu.",
        "Strg+Alt+G öffnet dieses Fenster überall. Schließen blendet es aus. Beende die App über das Menü des Tray-Symbols.",
    ),
    ("Detailed", "Detailliert"),
    ("Detailed message", "Detaillierte Nachricht"),
    ("Download", "Herunterladen"),
    ("Edit the message if needed, then copy it.", "Bearbeite die Nachricht bei Bedarf und kopiere sie dann."),
    ("Emoji in detailed messages", "Emoji in detaillierten Nachrichten"),
    ("English", "Englisch"),
    ("General", "Allgemein"),
    ("Generate", "Erzeugen"),
    ("Generate, review, copy", "Erzeugen, prüfen, kopieren"),
    ("Generating...", "Wird erzeugt..."),
    ("HOW IT WORKS", "SO FUNKTIONIERT ES"),
    ("Hide window", "Fenster ausblenden"),
    (
        "Global shortcut unavailable. Start CommitQuill from the app menu.",
        "Globaler Shortcut nicht verfügbar. Starte CommitQuill über das App-Menü.",
    ),
    ("LOCAL MODEL SERVERS", "LOKALE MODELLSERVER"),
    ("LOCAL MODELS", "LOKALE MODELLE"),
    ("Language of buttons and labels.", "Sprache von Schaltflächen und Beschriftungen."),
    ("Language of generated messages.", "Sprache der erzeugten Nachrichten."),
    (
        "Language, messages, model server, and updates.",
        "Sprache, Nachrichten, Modellserver und Updates.",
    ),
    ("Loading...", "Wird geladen..."),
    ("MESSAGE STYLE", "NACHRICHTENSTIL"),
    ("Maximize", "Maximieren"),
    ("Message ready", "Nachricht bereit"),
    ("Message style", "Nachrichtenstil"),
    ("Minimize", "Minimieren"),
    ("Model server", "Modellserver"),
    ("Model server unavailable", "Modellserver nicht erreichbar"),
    ("No changes in this repository.", "Keine Änderungen in diesem Repository."),
    (
        "No changes to generate from. Edit a tracked file or stage something first.",
        "Keine Änderungen zum Erzeugen. Ändere eine verfolgte Datei oder stage etwas.",
    ),
    ("No commits yet.", "Noch keine Commits."),
    ("No files in this folder.", "Keine Dateien in diesem Ordner."),
    ("No limit, richer body, emojis", "Kein Limit, ausführlicher Text, Emojis"),
    ("No local model server", "Kein lokaler Modellserver"),
    ("No local model server is running.", "Es läuft kein lokaler Modellserver."),
    ("No models in this server", "Keine Modelle auf diesem Server"),
    ("No models installed", "Keine Modelle installiert"),
    ("No project folder", "Kein Projektordner"),
    ("No tracked changes to generate from.", "Keine verfolgten Änderungen zum Erzeugen."),
    ("Nothing to copy.", "Nichts zu kopieren."),
    ("Off", "Aus"),
    (
        "Ollama, LM Studio, Jan, KoboldCpp or llama.cpp. Your diff never leaves this PC.",
        "Ollama, LM Studio, Jan, KoboldCpp oder llama.cpp. Dein Diff verlässt diesen PC nie.",
    ),
    ("On", "An"),
    ("Open it with a model loaded", "Mit geladenem Modell öffnen"),
    ("Pick a local model", "Lokales Modell wählen"),
    ("Preparing prompt", "Prompt wird vorbereitet"),
    ("Press Ctrl+Alt+G any time to open CommitQuill.", "Drücke jederzeit Strg+Alt+G, um CommitQuill zu öffnen."),
    ("Pull command copied.", "Pull-Befehl kopiert."),
    ("RECENT COMMITS", "LETZTE COMMITS"),
    ("Reading changes", "Änderungen werden gelesen"),
    ("Ready", "Bereit"),
    ("Refresh changes", "Änderungen aktualisieren"),
    ("Refresh models", "Modelle aktualisieren"),
    ("Refreshing...", "Wird aktualisiert..."),
    ("Restore", "Wiederherstellen"),
    ("Retrying message", "Nachricht wird erneut erzeugt"),
    ("Run llama-server with a model", "llama-server mit einem Modell starten"),
    ("Run: ollama pull qwen2.5-coder:7b", "Ausführen: ollama pull qwen2.5-coder:7b"),
    ("Set up a local server", "Lokalen Server einrichten"),
    ("Settings", "Einstellungen"),
    ("Settings are saved automatically.", "Einstellungen werden automatisch gespeichert."),
    (
        "Start here. Nothing is generated until you pick a folder.",
        "Hier starten. Erst mit einem Ordner wird etwas erzeugt.",
    ),
    ("Start Ollama", "Ollama starten"),
    ("Start the local API server", "Lokalen API-Server starten"),
    ("Start the local server", "Lokalen Server starten"),
    (
        "Start the server, or install the one you already use, then check again.",
        "Starte den Server oder installiere den, den du schon nutzt, und prüfe dann erneut.",
    ),
    (
        "Start the subject and every bullet with an emoji.",
        "Beginnt Betreff und jeden Punkt mit einem Emoji.",
    ),
    ("Starting Ollama...", "Ollama wird gestartet..."),
    ("That folder is not inside a git repository.", "Dieser Ordner liegt in keinem git-Repository."),
    (
        "The server is running, but it has no models. Load a model there, then check again.",
        "Der Server läuft, hat aber keine Modelle. Lade dort ein Modell und prüfe dann erneut.",
    ),
    ("Translating message", "Nachricht wird übersetzt"),
    ("Turn changes into commit messages", "Änderungen werden zu Commit-Nachrichten"),
    ("Update available", "Update verfügbar"),
    ("Validating message", "Nachricht wird geprüft"),
    ("Where CommitQuill sends the prompt.", "Wohin CommitQuill den Prompt sendet."),
    (
        "Write a commit message, or generate one from the diff.",
        "Schreibe eine Commit-Nachricht oder erzeuge eine aus dem Diff.",
    ),
    ("Write the message myself", "Nachricht selbst schreiben"),
    ("chars", "Zeichen"),
    ("no commits", "keine Commits"),
    ("no git", "kein git"),
    (
        "The model returned an empty message.",
        "Das Modell hat eine leere Nachricht zurückgegeben.",
    ),
    (
        "The first line is not a valid Conventional Commit subject.",
        "Die erste Zeile ist kein gültiger Conventional-Commits-Betreff.",
    ),
    ("The description is empty.", "Die Beschreibung ist leer."),
    ("The scope is not closed.", "Der Bereich ist nicht geschlossen."),
    (
        "The diff changes code, so 'docs' is not the right type.",
        "Der Diff ändert Code, daher ist 'docs' nicht der richtige Typ.",
    ),
    ("The subject is longer than 50 characters.", "Der Betreff ist länger als 50 Zeichen."),
    ("The message contains code fences.", "Die Nachricht enthält Codeblöcke."),
    ("This is not a folder.", "Das ist kein Ordner."),
    ("Ollama is not running. Start it with: ollama serve", "Ollama läuft nicht. Starte es mit: ollama serve"),
    (
        "LM Studio is not running. Start the local server in LM Studio.",
        "LM Studio läuft nicht. Starte den lokalen Server in LM Studio.",
    ),
    (
        "Jan is not running. Start the local API server in Jan.",
        "Jan läuft nicht. Starte den lokalen API-Server in Jan.",
    ),
    (
        "KoboldCpp is not running. Open KoboldCpp with a model loaded.",
        "KoboldCpp läuft nicht. Öffne KoboldCpp mit geladenem Modell.",
    ),
    (
        "llama.cpp is not running. Start llama-server with a model loaded.",
        "llama.cpp läuft nicht. Starte llama-server mit geladenem Modell.",
    ),
];

static SPANISH: &[(&str, &str)] = &[
    (" is not running", " no está en ejecución"),
    ("50 char subject, 72 char body", "Asunto 50, cuerpo 72"),
    ("50/72 rule", "Regla 50/72"),
    (
        "Any project folder, with or without git. CommitQuill remembers it.",
        "Cualquier carpeta de proyecto, con o sin git. CommitQuill la recuerda.",
    ),
    ("App language", "Idioma de la app"),
    ("Ask GitHub Releases once at startup.", "Consulta GitHub Releases una vez al iniciar."),
    ("Auto", "Automático"),
    ("Back", "Atrás"),
    ("CHANGES", "CAMBIOS"),
    ("COMMIT MESSAGE", "MENSAJE DE COMMIT"),
    ("Change folder", "Cambiar carpeta"),
    ("Check again", "Comprobar de nuevo"),
    ("Check for updates", "Buscar actualizaciones"),
    ("Checking Ollama...", "Comprobando Ollama..."),
    ("Choose a project folder", "Elige una carpeta de proyecto"),
    ("Choose a project folder first.", "Elige primero una carpeta de proyecto."),
    ("Choose a project folder to start.", "Elige una carpeta de proyecto para empezar."),
    ("Choose local model", "Elige un modelo local"),
    ("Choose model", "Elegir modelo"),
    ("Choose project folder", "Elegir carpeta de proyecto"),
    ("Commit language", "Idioma del commit"),
    (
        "CommitQuill reads your git diff and drafts a Conventional Commits message with a local model.",
        "CommitQuill lee tu git diff y redacta un mensaje de Conventional Commits con un modelo local.",
    ),
    (
        "CommitQuill writes messages with a local model server. Start one you already have, or install one below, then check again.",
        "CommitQuill escribe mensajes con un servidor de modelos local. Inicia uno que ya tengas o instala uno abajo y comprueba de nuevo.",
    ),
    ("Contacting local model", "Contactando con el modelo local"),
    ("Copied to clipboard.", "Copiado al portapapeles."),
    ("Copy", "Copiar"),
    ("Copy command", "Copiar comando"),
    (
        "Could not copy. Select the message and press Ctrl+C.",
        "No se pudo copiar. Selecciona el mensaje y pulsa Ctrl+C.",
    ),
    ("Could not start Ollama.", "No se pudo iniciar Ollama."),
    (
        "Ctrl+Alt+G is taken by another app. Open the panel from the app menu or tray.",
        "Ctrl+Alt+G lo usa otra aplicación. Abre el panel desde el menú de la app o la bandeja.",
    ),
    (
        "Ctrl+Alt+G opens this panel anywhere. Closing the window hides it. If a tray icon is present, exit from its menu.",
        "Ctrl+Alt+G abre este panel en cualquier momento. Cerrar la ventana la oculta. Si hay un icono en la bandeja, sal desde su menú.",
    ),
    ("Detailed", "Detallado"),
    ("Detailed message", "Mensaje detallado"),
    ("Download", "Descargar"),
    ("Edit the message if needed, then copy it.", "Edita el mensaje si hace falta y cópialo."),
    ("Emoji in detailed messages", "Emoji en mensajes detallados"),
    ("English", "Inglés"),
    ("General", "General"),
    ("Generate", "Generar"),
    ("Generate, review, copy", "Genera, revisa, copia"),
    ("Generating...", "Generando..."),
    ("HOW IT WORKS", "CÓMO FUNCIONA"),
    ("Hide window", "Ocultar ventana"),
    (
        "Global shortcut unavailable. Start CommitQuill from the app menu.",
        "Atajo global no disponible. Inicia CommitQuill desde el menú de la app.",
    ),
    ("LOCAL MODEL SERVERS", "SERVIDORES LOCALES"),
    ("LOCAL MODELS", "MODELOS LOCALES"),
    ("Language of buttons and labels.", "Idioma de los botones y las etiquetas."),
    ("Language of generated messages.", "Idioma de los mensajes generados."),
    (
        "Language, messages, model server, and updates.",
        "Idioma, mensajes, servidor de modelos y actualizaciones.",
    ),
    ("Loading...", "Cargando..."),
    ("MESSAGE STYLE", "ESTILO DEL MENSAJE"),
    ("Maximize", "Maximizar"),
    ("Message ready", "Mensaje listo"),
    ("Message style", "Estilo del mensaje"),
    ("Minimize", "Minimizar"),
    ("Model server", "Servidor de modelos"),
    ("Model server unavailable", "Servidor de modelos no disponible"),
    ("No changes in this repository.", "Sin cambios en este repositorio."),
    (
        "No changes to generate from. Edit a tracked file or stage something first.",
        "No hay cambios para generar. Edita un archivo rastreado o prepara algo primero.",
    ),
    ("No commits yet.", "Aún no hay commits."),
    ("No files in this folder.", "No hay archivos en esta carpeta."),
    ("No limit, richer body, emojis", "Sin límite, cuerpo más rico, emojis"),
    ("No local model server", "No hay servidor de modelos local"),
    ("No local model server is running.", "No hay ningún servidor de modelos local en ejecución."),
    ("No models in this server", "No hay modelos en este servidor"),
    ("No models installed", "No hay modelos instalados"),
    ("No project folder", "Sin carpeta de proyecto"),
    ("No tracked changes to generate from.", "No hay cambios rastreados para generar."),
    ("Nothing to copy.", "Nada que copiar."),
    ("Off", "Apagado"),
    (
        "Ollama, LM Studio, Jan, KoboldCpp or llama.cpp. Your diff never leaves this PC.",
        "Ollama, LM Studio, Jan, KoboldCpp o llama.cpp. Tu diff nunca sale de este equipo.",
    ),
    ("On", "Encendido"),
    ("Open it with a model loaded", "Ábrelo con un modelo cargado"),
    ("Pick a local model", "Elige un modelo local"),
    ("Preparing prompt", "Preparando el prompt"),
    ("Press Ctrl+Alt+G any time to open CommitQuill.", "Pulsa Ctrl+Alt+G cuando quieras para abrir CommitQuill."),
    ("Pull command copied.", "Comando de descarga copiado."),
    ("RECENT COMMITS", "COMMITS RECIENTES"),
    ("Reading changes", "Leyendo cambios"),
    ("Ready", "Listo"),
    ("Refresh changes", "Actualizar cambios"),
    ("Refresh models", "Actualizar modelos"),
    ("Refreshing...", "Actualizando..."),
    ("Restore", "Restaurar"),
    ("Retrying message", "Reintentando el mensaje"),
    ("Run llama-server with a model", "Ejecuta llama-server con un modelo"),
    ("Run: ollama pull qwen2.5-coder:7b", "Ejecuta: ollama pull qwen2.5-coder:7b"),
    ("Set up a local server", "Configurar un servidor local"),
    ("Settings", "Ajustes"),
    ("Settings are saved automatically.", "Los ajustes se guardan automáticamente."),
    (
        "Start here. Nothing is generated until you pick a folder.",
        "Empieza aquí. No se genera nada hasta que elijas una carpeta.",
    ),
    ("Start Ollama", "Iniciar Ollama"),
    ("Start the local API server", "Inicia el servidor API local"),
    ("Start the local server", "Inicia el servidor local"),
    (
        "Start the server, or install the one you already use, then check again.",
        "Inicia el servidor o instala el que ya usas y comprueba de nuevo.",
    ),
    (
        "Start the subject and every bullet with an emoji.",
        "Empieza el asunto y cada viñeta con un emoji.",
    ),
    ("Starting Ollama...", "Iniciando Ollama..."),
    ("That folder is not inside a git repository.", "Esa carpeta no está dentro de un repositorio git."),
    (
        "The server is running, but it has no models. Load a model there, then check again.",
        "El servidor funciona, pero no tiene modelos. Carga un modelo allí y comprueba de nuevo.",
    ),
    ("Translating message", "Traduciendo el mensaje"),
    ("Turn changes into commit messages", "Convierte cambios en mensajes de commit"),
    ("Update available", "Actualización disponible"),
    ("Validating message", "Validando el mensaje"),
    ("Where CommitQuill sends the prompt.", "Adónde envía CommitQuill el prompt."),
    (
        "Write a commit message, or generate one from the diff.",
        "Escribe un mensaje de commit o genera uno a partir del diff.",
    ),
    ("Write the message myself", "Escribir el mensaje yo mismo"),
    ("chars", "caracteres"),
    ("no commits", "sin commits"),
    ("no git", "sin git"),
    ("The model returned an empty message.", "El modelo devolvió un mensaje vacío."),
    (
        "The first line is not a valid Conventional Commit subject.",
        "La primera línea no es un asunto válido de Conventional Commits.",
    ),
    ("The description is empty.", "La descripción está vacía."),
    ("The scope is not closed.", "El ámbito no está cerrado."),
    (
        "The diff changes code, so 'docs' is not the right type.",
        "El diff cambia código, así que 'docs' no es el tipo correcto.",
    ),
    ("The subject is longer than 50 characters.", "El asunto supera los 50 caracteres."),
    ("The message contains code fences.", "El mensaje contiene bloques de código."),
    ("This is not a folder.", "Esto no es una carpeta."),
    ("Ollama is not running. Start it with: ollama serve", "Ollama no está en ejecución. Inícialo con: ollama serve"),
    (
        "LM Studio is not running. Start the local server in LM Studio.",
        "LM Studio no está en ejecución. Inicia el servidor local en LM Studio.",
    ),
    (
        "Jan is not running. Start the local API server in Jan.",
        "Jan no está en ejecución. Inicia el servidor API local en Jan.",
    ),
    (
        "KoboldCpp is not running. Open KoboldCpp with a model loaded.",
        "KoboldCpp no está en ejecución. Ábrelo con un modelo cargado.",
    ),
    (
        "llama.cpp is not running. Start llama-server with a model loaded.",
        "llama.cpp no está en ejecución. Inicia llama-server con un modelo cargado.",
    ),
];

static FRENCH: &[(&str, &str)] = &[
    (" is not running", " n'est pas démarré"),
    ("50 char subject, 72 char body", "Sujet 50, corps 72"),
    ("50/72 rule", "Règle 50/72"),
    (
        "Any project folder, with or without git. CommitQuill remembers it.",
        "N'importe quel dossier de projet, avec ou sans git. CommitQuill s'en souvient.",
    ),
    ("App language", "Langue de l'app"),
    ("Ask GitHub Releases once at startup.", "Interroge GitHub Releases une fois au démarrage."),
    ("Auto", "Automatique"),
    ("Back", "Retour"),
    ("CHANGES", "MODIFICATIONS"),
    ("COMMIT MESSAGE", "MESSAGE DE COMMIT"),
    ("Change folder", "Changer de dossier"),
    ("Check again", "Vérifier à nouveau"),
    ("Check for updates", "Rechercher des mises à jour"),
    ("Checking Ollama...", "Vérification d'Ollama..."),
    ("Choose a project folder", "Choisissez un dossier de projet"),
    ("Choose a project folder first.", "Choisissez d'abord un dossier de projet."),
    ("Choose a project folder to start.", "Choisissez un dossier de projet pour commencer."),
    ("Choose local model", "Choisissez un modèle local"),
    ("Choose model", "Choisir un modèle"),
    ("Choose project folder", "Choisir un dossier de projet"),
    ("Commit language", "Langue du commit"),
    (
        "CommitQuill reads your git diff and drafts a Conventional Commits message with a local model.",
        "CommitQuill lit votre git diff et rédige un message Conventional Commits avec un modèle local.",
    ),
    (
        "CommitQuill writes messages with a local model server. Start one you already have, or install one below, then check again.",
        "CommitQuill écrit les messages avec un serveur de modèles local. Démarrez-en un ou installez-en un ci-dessous, puis vérifiez à nouveau.",
    ),
    ("Contacting local model", "Contact du modèle local"),
    ("Copied to clipboard.", "Copié dans le presse-papiers."),
    ("Copy", "Copier"),
    ("Copy command", "Copier la commande"),
    (
        "Could not copy. Select the message and press Ctrl+C.",
        "Copie impossible. Sélectionnez le message et appuyez sur Ctrl+C.",
    ),
    ("Could not start Ollama.", "Impossible de démarrer Ollama."),
    (
        "Ctrl+Alt+G is taken by another app. Open the panel from the app menu or tray.",
        "Ctrl+Alt+G est pris par une autre application. Ouvrez le panneau depuis le menu de l'app ou la zone de notification.",
    ),
    (
        "Ctrl+Alt+G opens this panel anywhere. Closing the window hides it. If a tray icon is present, exit from its menu.",
        "Ctrl+Alt+G ouvre ce panneau partout. Fermer la fenêtre la masque. S'il y a une icône de notification, quittez depuis son menu.",
    ),
    ("Detailed", "Détaillé"),
    ("Detailed message", "Message détaillé"),
    ("Download", "Télécharger"),
    ("Edit the message if needed, then copy it.", "Modifiez le message si besoin, puis copiez-le."),
    ("Emoji in detailed messages", "Emoji dans les messages détaillés"),
    ("English", "Anglais"),
    ("General", "Général"),
    ("Generate", "Générer"),
    ("Generate, review, copy", "Générez, vérifiez, copiez"),
    ("Generating...", "Génération..."),
    ("HOW IT WORKS", "COMMENT ÇA MARCHE"),
    ("Hide window", "Masquer la fenêtre"),
    (
        "Global shortcut unavailable. Start CommitQuill from the app menu.",
        "Raccourci global indisponible. Lancez CommitQuill depuis le menu de l'app.",
    ),
    ("LOCAL MODEL SERVERS", "SERVEURS LOCAUX"),
    ("LOCAL MODELS", "MODÈLES LOCAUX"),
    ("Language of buttons and labels.", "Langue des boutons et des libellés."),
    ("Language of generated messages.", "Langue des messages générés."),
    (
        "Language, messages, model server, and updates.",
        "Langue, messages, serveur de modèles et mises à jour.",
    ),
    ("Loading...", "Chargement..."),
    ("MESSAGE STYLE", "STYLE DU MESSAGE"),
    ("Maximize", "Agrandir"),
    ("Message ready", "Message prêt"),
    ("Message style", "Style du message"),
    ("Minimize", "Réduire"),
    ("Model server", "Serveur de modèles"),
    ("Model server unavailable", "Serveur de modèles indisponible"),
    ("No changes in this repository.", "Aucune modification dans ce dépôt."),
    (
        "No changes to generate from. Edit a tracked file or stage something first.",
        "Aucune modification à générer. Modifiez un fichier suivi ou indexez quelque chose.",
    ),
    ("No commits yet.", "Aucun commit pour l'instant."),
    ("No files in this folder.", "Aucun fichier dans ce dossier."),
    ("No limit, richer body, emojis", "Sans limite, corps plus riche, emojis"),
    ("No local model server", "Aucun serveur de modèles local"),
    ("No local model server is running.", "Aucun serveur de modèles local n'est démarré."),
    ("No models in this server", "Aucun modèle sur ce serveur"),
    ("No models installed", "Aucun modèle installé"),
    ("No project folder", "Aucun dossier de projet"),
    ("No tracked changes to generate from.", "Aucune modification suivie à générer."),
    ("Nothing to copy.", "Rien à copier."),
    ("Off", "Désactivé"),
    (
        "Ollama, LM Studio, Jan, KoboldCpp or llama.cpp. Your diff never leaves this PC.",
        "Ollama, LM Studio, Jan, KoboldCpp ou llama.cpp. Votre diff ne quitte jamais ce PC.",
    ),
    ("On", "Activé"),
    ("Open it with a model loaded", "Ouvrez-le avec un modèle chargé"),
    ("Pick a local model", "Choisissez un modèle local"),
    ("Preparing prompt", "Préparation du prompt"),
    ("Press Ctrl+Alt+G any time to open CommitQuill.", "Appuyez sur Ctrl+Alt+G à tout moment pour ouvrir CommitQuill."),
    ("Pull command copied.", "Commande de téléchargement copiée."),
    ("RECENT COMMITS", "COMMITS RÉCENTS"),
    ("Reading changes", "Lecture des modifications"),
    ("Ready", "Prêt"),
    ("Refresh changes", "Actualiser les modifications"),
    ("Refresh models", "Actualiser les modèles"),
    ("Refreshing...", "Actualisation..."),
    ("Restore", "Restaurer"),
    ("Retrying message", "Nouvelle tentative"),
    ("Run llama-server with a model", "Lancez llama-server avec un modèle"),
    ("Run: ollama pull qwen2.5-coder:7b", "Exécutez : ollama pull qwen2.5-coder:7b"),
    ("Set up a local server", "Configurer un serveur local"),
    ("Settings", "Paramètres"),
    ("Settings are saved automatically.", "Les paramètres sont enregistrés automatiquement."),
    (
        "Start here. Nothing is generated until you pick a folder.",
        "Commencez ici. Rien n'est généré avant de choisir un dossier.",
    ),
    ("Start Ollama", "Démarrer Ollama"),
    ("Start the local API server", "Démarrez le serveur API local"),
    ("Start the local server", "Démarrez le serveur local"),
    (
        "Start the server, or install the one you already use, then check again.",
        "Démarrez le serveur ou installez celui que vous utilisez, puis vérifiez à nouveau.",
    ),
    (
        "Start the subject and every bullet with an emoji.",
        "Commence le sujet et chaque puce par un emoji.",
    ),
    ("Starting Ollama...", "Démarrage d'Ollama..."),
    ("That folder is not inside a git repository.", "Ce dossier n'est pas dans un dépôt git."),
    (
        "The server is running, but it has no models. Load a model there, then check again.",
        "Le serveur fonctionne mais n'a aucun modèle. Chargez-y un modèle, puis vérifiez à nouveau.",
    ),
    ("Translating message", "Traduction du message"),
    ("Turn changes into commit messages", "Transformez les modifications en messages de commit"),
    ("Update available", "Mise à jour disponible"),
    ("Validating message", "Validation du message"),
    ("Where CommitQuill sends the prompt.", "Où CommitQuill envoie le prompt."),
    (
        "Write a commit message, or generate one from the diff.",
        "Écrivez un message de commit ou générez-en un à partir du diff.",
    ),
    ("Write the message myself", "Écrire le message moi-même"),
    ("chars", "caractères"),
    ("no commits", "aucun commit"),
    ("no git", "sans git"),
    ("The model returned an empty message.", "Le modèle a renvoyé un message vide."),
    (
        "The first line is not a valid Conventional Commit subject.",
        "La première ligne n'est pas un sujet Conventional Commits valide.",
    ),
    ("The description is empty.", "La description est vide."),
    ("The scope is not closed.", "La portée n'est pas fermée."),
    (
        "The diff changes code, so 'docs' is not the right type.",
        "Le diff modifie du code, donc 'docs' n'est pas le bon type.",
    ),
    ("The subject is longer than 50 characters.", "Le sujet dépasse 50 caractères."),
    ("The message contains code fences.", "Le message contient des blocs de code."),
    ("This is not a folder.", "Ce n'est pas un dossier."),
    ("Ollama is not running. Start it with: ollama serve", "Ollama n'est pas démarré. Lancez-le avec : ollama serve"),
    (
        "LM Studio is not running. Start the local server in LM Studio.",
        "LM Studio n'est pas démarré. Démarrez le serveur local dans LM Studio.",
    ),
    (
        "Jan is not running. Start the local API server in Jan.",
        "Jan n'est pas démarré. Démarrez le serveur API local dans Jan.",
    ),
    (
        "KoboldCpp is not running. Open KoboldCpp with a model loaded.",
        "KoboldCpp n'est pas démarré. Ouvrez-le avec un modèle chargé.",
    ),
    (
        "llama.cpp is not running. Start llama-server with a model loaded.",
        "llama.cpp n'est pas démarré. Lancez llama-server avec un modèle chargé.",
    ),
];

pub fn lookup(language: &str, key: &str) -> Option<&'static str> {
    let table = match language {
        "de" => GERMAN,
        "es" => SPANISH,
        "fr" => FRENCH,
        _ => return None,
    };

    table.iter().find(|(source, _)| *source == key).map(|(_, target)| *target)
}

#[cfg(test)]
pub fn tables() -> [&'static [(&'static str, &'static str)]; 3] {
    [GERMAN, SPANISH, FRENCH]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_known_keys() {
        assert_eq!(lookup("de", "Settings"), Some("Einstellungen"));
        assert_eq!(lookup("es", "Settings"), Some("Ajustes"));
        assert_eq!(lookup("fr", "Settings"), Some("Paramètres"));
        assert_eq!(lookup("en", "Settings"), None);
        assert_eq!(lookup("de", "Not a known key"), None);
    }

    #[test]
    fn every_table_has_the_same_keys() {
        let mut reference: Vec<&str> = tables()[0].iter().map(|(key, _)| *key).collect();
        reference.sort_unstable();

        for table in tables() {
            let mut keys: Vec<&str> = table.iter().map(|(key, _)| *key).collect();
            keys.sort_unstable();
            assert_eq!(keys, reference);
        }
    }

    #[test]
    fn has_no_duplicate_keys() {
        for table in tables() {
            let mut seen = std::collections::HashSet::new();
            for (key, _) in table {
                assert!(seen.insert(*key), "duplicate key: {key}");
            }
        }
    }

    #[test]
    fn the_interface_carries_every_translation() {
        let slint = include_str!("../ui/app.slint");

        for (index, table) in tables().iter().enumerate() {
            let prefix = ["tDe", "tEs", "tFr"][index];
            for (key, value) in *table {
                let line = format!("if en == \"{key}\" {{ return \"{value}\"; }}");
                assert!(slint.contains(&line), "missing {prefix} entry: {key}");
            }
        }
    }
}

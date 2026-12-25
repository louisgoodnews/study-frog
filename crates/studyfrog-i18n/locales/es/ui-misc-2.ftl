# Draft translation (es), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (sin título)
ui-misc-grade-choice-line = Tu respuesta obtuvo { $pct } % ({ $rule }). Calificación sugerida: { $rating }.
ui-misc-console-script-text-a11y = Texto del script
ui-misc-console-error-end = al final
ui-misc-console-error-line = línea { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  error: { $text }
ui-misc-console-line-event = { $time }s  evento { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Se guardó { $n } prompt en { $folder }.
   *[other] Se guardaron { $n } prompts en { $folder }.
}
ui-misc-prompts-not-text = { $name } no es un archivo de texto. Para un PDF, copia primero su texto en un archivo .txt.
ui-misc-prompts-file-empty = { $name } está vacío.
ui-misc-run-progress-base = { $done } hechos · { $open } restantes
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 repetición)
   *[other] { $base } ({ $n } repeticiones)
}
ui-misc-clock-one-min = Queda un minuto
ui-misc-clock-ten-sec = Quedan diez segundos
ui-misc-clock-time-used = Tiempo empleado { $time }
ui-misc-run-time-line = { $pacing }, usado { $used }
ui-misc-run-time-line-rate = { $pacing }, usado { $used }, { $rate } respuestas por minuto
ui-misc-contrast-range-error = Elige entre { $lo } y { $hi } elementos para un ejercicio contrastivo.
ui-misc-contrast-saved = Distinción guardada en { $targets }.
ui-misc-focus-break-over = El descanso ha terminado.
ui-misc-focus-recorded = Bloque de enfoque de { $minutes } min registrado; { $today } min hoy.
ui-misc-focus-recorded-towards = Bloque de enfoque de { $minutes } min registrado para "{ $title }"; { $today } min hoy.
ui-misc-focus-record-failed = No se pudo registrar el bloque de enfoque: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Sesión de enfoque de { $n } minuto.
   *[other] Sesión de enfoque de { $n } minutos.
}
ui-misc-tutorial-step-1-title = Crea una pila
ui-misc-tutorial-step-1-text = Una pila guarda lo que estudias para una asignatura. Pulsa "+ Crear" en la barra superior, elige Pila como tipo, ponle un nombre y créala.
ui-misc-tutorial-step-2-title = Crea una tarjeta
ui-misc-tutorial-step-2-text = Pulsa "+ Crear" otra vez, mantén Tarjeta como tipo, elige tu pila como elemento superior y escribe una pregunta en el anverso y la respuesta en el reverso.
ui-misc-tutorial-step-3-title = Repásala
ui-misc-tutorial-step-3-text = Elige tu pila, inicia el repaso, pulsa Espacio para ver la respuesta y califica del 1 al 4 qué tan bien la sabías.
ui-misc-tutorial-step-4-title = Planifica una sesión
ui-misc-tutorial-step-4-text = Elige un día en el calendario y añade una sesión de estudio para tu pila, así StudyFrog te lo recordará.
ui-misc-run-compare-failed = No se pudo comparar tu respuesta: { $error }
ui-misc-run-exam-compare-failed = No se pudo comparar una respuesta; cuenta 0: { $error }
ui-misc-run-rerate-failed = No se pudo cambiar la calificación: { $error }
ui-misc-run-format-fit-failed = No se pudo leer la comparación de formatos: { $error }
ui-misc-run-save-step-failed = No se pudo guardar tu progreso: { $error }
ui-misc-run-start-failed = No se pudo iniciar la sesión: { $error }
ui-misc-run-load-item-failed = No se pudo cargar un elemento: { $error }
ui-misc-run-item-unloaded = (este elemento no se pudo cargar: { $error })
ui-misc-search-failed = Error en la búsqueda: { $error }
ui-misc-console-exported = El registro de la consola se escribió en { $path }.
ui-misc-console-export-failed = No se pudo escribir el registro de la consola: { $error }
ui-misc-jobs-load-failed = No se pudieron leer las tareas: { $error }
ui-misc-jobs-saved = Guardado. Los nuevos ajustes se aplican desde la próxima ejecución.
ui-misc-jobs-need-name-script = Una tarea nueva necesita un nombre y un script.
ui-misc-jobs-duplicate = Ya existe una tarea llamada { $name }.
ui-misc-jobs-added = Añadida. Configura su programación o eventos y luego guarda.
ui-misc-help-need-vault = Abre primero un almacén: tus propias páginas de ayuda se guardan en él.
ui-misc-help-default-page-name = Mi página
ui-misc-help-fallback-title = Página
ui-misc-help-copy-name = { $title } (mi copia)
ui-misc-help-saved = Guardada "{ $name }".
ui-misc-help-deleted = Se eliminó la página.
ui-misc-help-delete-failed = No se pudo eliminar la página: { $error }
ui-misc-help-unknown-link = Ninguna página de ayuda se llama "{ $target }".
ui-misc-help-load-failed = No se pudieron leer tus páginas de ayuda: { $error }
ui-misc-poll-failed = Error al comprobar el almacén: { $error }
ui-misc-studio-opened = Abierto { $path }
ui-misc-studio-open-failed = Error al abrir { $path }: { $error }
ui-misc-studio-saved = Script guardado en { $path }
ui-misc-studio-save-failed = Error al guardar el script: { $error }
ui-misc-studio-result = Resultado: { $value }
ui-misc-studio-error = Error de script: { $error }
ui-misc-jobs-reading = Leyendo las tareas…
ui-misc-console-cut = … (cortado)
ui-misc-console-script-finished = finalizado
ui-misc-console-script-timeout = superó su tiempo límite
ui-misc-console-script-failed = falló (código de salida { $code })
ui-misc-console-script-line = script { $job } { $how }
ui-misc-choice-no-item = llegó un mensaje de selección sin elemento de selección
ui-misc-choice-already-answered = la selección ya está respondida
ui-misc-choice-bad-options = las opciones elegidas no encajan con el elemento
ui-misc-choice-bad-option-num = la opción { $number } no está en la tarjeta
ui-misc-choice-nothing-chosen = se solicitó enviar sin haber elegido nada
ui-misc-nav-need-vault = la pantalla { $screen } necesita una bóveda abierta
ui-misc-console-script-started = se inició { $job }; su salida se mostrará cuando termine
ui-misc-jobs-access-read = lectura
ui-misc-jobs-access-write = escritura
ui-misc-jobs-access-destructive = destructivo
ui-misc-canvas-badge-card = TARJETA
ui-misc-canvas-badge-note = NOTA
ui-misc-canvas-badge-text = TEXTO

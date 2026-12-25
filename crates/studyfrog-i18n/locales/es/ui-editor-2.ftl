# Draft translation (es), not yet reviewed by a native speaker. Source: locales/en/ui-editor-2.ftl.
ui-editor-macro-table-help = Una tabla: columnas por filas de cuerpo
ui-editor-macro-toc-help = La tabla de contenidos de la nota
ui-editor-macro-code-help = Un bloque de código, con lenguaje
ui-editor-macro-quote-help = Una cita
ui-editor-macro-image-help = Elegir una imagen para añadir
ui-editor-macro-color-help = Texto en color
ui-editor-macro-rule-help = Línea divisoria horizontal (---)
ui-editor-macro-header-help = Encabezado de sección con nivel
ui-editor-macro-h-help = Abreviatura de encabezado
ui-editor-macro-arrow-right-help = Flecha derecha (->)
ui-editor-macro-arrow-right-short-help = Abreviatura de flecha derecha
ui-editor-macro-arrow-left-help = Flecha izquierda (<-)
ui-editor-macro-arrow-left-short-help = Abreviatura de flecha izquierda
ui-editor-macro-hide-help = Cajón de respuesta oculto
ui-editor-macro-spoiler-help = Spoiler plegable
ui-editor-macro-panel-help = Bloque de aviso o nota destacada
ui-editor-macro-callout-help = Bloque destacado
ui-editor-macro-link-help = Plantilla de enlace Markdown
ui-editor-macro-bold-help = Texto en negrita (**text**)
ui-editor-macro-b-help = Abreviatura de texto en negrita
ui-editor-macro-italic-help = Texto en cursiva (*text*)
ui-editor-macro-i-help = Abreviatura de texto en cursiva
ui-editor-macro-graph-help = Plantilla de diagrama de flujo Mermaid
ui-editor-link-missing = Ningún elemento se titula "{ $target }".
ui-editor-link-failed = No se pudo seguir el enlace: { $error }
ui-editor-open-failed = No se pudo abrir: { $error }
ui-editor-format-fit-failed = No se pudo leer el ajuste de formato: { $error }
ui-editor-backlinks-failed = No se pudieron encontrar enlaces: { $error }
ui-editor-graph-load-failed = No se pudo cargar el grafo: { $error }
ui-editor-learn-need-save-report = Guarda el modo antes de poder leer su informe.
ui-editor-learn-report-failed = No se pudo leer el informe: { $error }
ui-editor-learn-list-failed = No se pudieron listar los modos: { $error }
ui-editor-learn-open-failed = No se pudo abrir el modo: { $error }
ui-editor-learn-fix-first = No guardado: corrige primero los puntos indicados abajo.
ui-editor-learn-need-save-run = Guarda el modo antes de poder ejecutarlo.
ui-editor-canvas-new-note-label = Nueva nota
ui-editor-canvas-parse-failed = No se puede leer { $path }, así que no se modificó: { $error }
ui-editor-canvas-undo-plain = Se modificó el lienzo
ui-editor-canvas-undo-stack = Se modificó el lienzo de { $stack }
ui-editor-canvas-save-failed = No se pudo guardar el lienzo de { $stack }: { $error }. El diseño se conserva; la próxima edición lo intentará de nuevo.
ui-editor-canvas-node-fallback = Nodo { $id }
ui-editor-canvas-preview-type = **Tipo**: { $kind }
ui-editor-canvas-preview-item-id = **ID de elemento**: `{ $item_id }`
ui-editor-canvas-preview-pos = **Posición**: ({ $x }, { $y })
ui-editor-val-empty-title = el título no debe estar vacío
ui-editor-val-field-title = el título
ui-editor-val-field-desc = la descripción
ui-editor-val-single-line = { $what } debe ser una sola línea sin caracteres de control
ui-editor-val-field-tag = una etiqueta
ui-editor-conflict-flush = El archivo cambió fuera de StudyFrog. Usa primero Recargar desde el disco o Conservar el mío.
ui-editor-learn-need-name = dale un nombre al modo
ui-editor-learn-need-start = el grafo no tiene nodo inicial
ui-editor-learn-report-runs = { $n ->
    [one] { $n } sesión
   *[other] { $n } sesiones
}
ui-editor-learn-report-items = { $n ->
    [one] { $n } elemento
   *[other] { $n } elementos
}
ui-editor-learn-report-counts = { $runs } ({ $finished } terminadas), { $items } alcanzados.

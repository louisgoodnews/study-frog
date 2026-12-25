# Draft translation (pt), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (sem título)
ui-misc-grade-choice-line = A tua resposta obteve { $pct } % ({ $rule }). Avaliação sugerida: { $rating }.
ui-misc-console-script-text-a11y = Texto do script
ui-misc-console-error-end = no fim
ui-misc-console-error-line = linha { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  erro: { $text }
ui-misc-console-line-event = { $time }s  evento { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Guardado { $n } prompt em { $folder }.
   *[other] Guardados { $n } prompts em { $folder }.
}
ui-misc-prompts-not-text = { $name } não é um ficheiro de texto. Para um PDF, copia primeiro o texto para um ficheiro .txt.
ui-misc-prompts-file-empty = { $name } está vazio.
ui-misc-run-progress-base = { $done } feitos · { $open } restantes
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 repetição)
   *[other] { $base } ({ $n } repetições)
}
ui-misc-clock-one-min = Falta um minuto
ui-misc-clock-ten-sec = Faltam dez segundos
ui-misc-clock-time-used = Tempo usado { $time }
ui-misc-run-time-line = { $pacing }, usado { $used }
ui-misc-run-time-line-rate = { $pacing }, usado { $used }, { $rate } respostas por minuto
ui-misc-contrast-range-error = Escolhe entre { $lo } e { $hi } itens para um exercício contrastivo.
ui-misc-contrast-saved = Distinção guardada em { $targets }.
ui-misc-focus-break-over = A pausa terminou.
ui-misc-focus-recorded = Bloco de foco de { $minutes } min registado; { $today } min hoje.
ui-misc-focus-recorded-towards = Bloco de foco de { $minutes } min registado para "{ $title }"; { $today } min hoje.
ui-misc-focus-record-failed = Não foi possível registar o bloco de foco: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Sessão de foco de { $n } minuto.
   *[other] Sessão de foco de { $n } minutos.
}
ui-misc-tutorial-step-1-title = Criar um baralho
ui-misc-tutorial-step-1-text = Um baralho guarda o que aprendes numa disciplina. Prime "+ Criar" na barra superior, escolhe Baralho como tipo, dá-lhe um nome e cria-o.
ui-misc-tutorial-step-2-title = Criar um cartão
ui-misc-tutorial-step-2-text = Prime "+ Criar" novamente, mantém Cartão como tipo, escolhe o teu baralho como pai e escreve uma pergunta na frente e a resposta no verso.
ui-misc-tutorial-step-3-title = Praticar
ui-misc-tutorial-step-3-text = Escolhe o teu baralho, inicia a prática, prime Espaço para ver a resposta e avalia de 1 a 4 o quanto sabias.
ui-misc-tutorial-step-4-title = Planear uma sessão
ui-misc-tutorial-step-4-text = Escolhe um dia no calendário e adiciona uma sessão de estudo para o teu baralho, para que o StudyFrog te lembre.
ui-misc-run-compare-failed = Não foi possível comparar a tua resposta: { $error }
ui-misc-run-exam-compare-failed = Não foi possível comparar uma resposta; conta 0: { $error }
ui-misc-run-rerate-failed = Não foi possível alterar a classificação: { $error }
ui-misc-run-format-fit-failed = Não foi possível ler a comparação de formatos: { $error }
ui-misc-run-save-step-failed = Não foi possível guardar o teu progresso: { $error }
ui-misc-run-start-failed = Não foi possível iniciar a sessão: { $error }
ui-misc-run-load-item-failed = Não foi possível carregar um item: { $error }
ui-misc-run-item-unloaded = (este item não pôde ser carregado: { $error })
ui-misc-search-failed = A pesquisa falhou: { $error }
ui-misc-console-exported = O registo da consola foi escrito em { $path }.
ui-misc-console-export-failed = Não foi possível escrever o registo da consola: { $error }
ui-misc-jobs-load-failed = Não foi possível ler as tarefas: { $error }
ui-misc-jobs-saved = Guardado. As novas definições aplicam-se a partir da próxima execução.
ui-misc-jobs-need-name-script = Uma nova tarefa precisa de um nome e de um script.
ui-misc-jobs-duplicate = Já existe uma tarefa chamada { $name }.
ui-misc-jobs-added = Adicionada. Define o agendamento ou os eventos e guarda.
ui-misc-help-need-vault = Abre primeiro um cofre: as tuas próprias páginas de ajuda são guardadas nele.
ui-misc-help-default-page-name = A minha página
ui-misc-help-fallback-title = Página
ui-misc-help-copy-name = { $title } (minha cópia)
ui-misc-help-saved = Guardado "{ $name }".
ui-misc-help-deleted = A página foi eliminada.
ui-misc-help-delete-failed = Não foi possível eliminar a página: { $error }
ui-misc-help-unknown-link = Nenhuma página de ajuda se chama "{ $target }".
ui-misc-help-load-failed = Não foi possível ler as tuas páginas de ajuda: { $error }
ui-misc-poll-failed = A verificação do cofre falhou: { $error }
ui-misc-studio-opened = Aberto { $path }
ui-misc-studio-open-failed = Falha ao abrir { $path }: { $error }
ui-misc-studio-saved = Script guardado em { $path }
ui-misc-studio-save-failed = Falha ao guardar o script: { $error }
ui-misc-studio-result = Resultado: { $value }
ui-misc-studio-error = Erro de script: { $error }
ui-misc-jobs-reading = A ler as tarefas…
ui-misc-console-cut = … (cortado)
ui-misc-console-script-finished = terminado
ui-misc-console-script-timeout = excedeu o seu tempo limite
ui-misc-console-script-failed = falhou (código de saída { $code })
ui-misc-console-script-line = script { $job } { $how }
ui-misc-choice-no-item = chegou uma mensagem de escolha sem item de escolha
ui-misc-choice-already-answered = a escolha já foi respondida
ui-misc-choice-bad-options = as opções escolhidas não correspondem ao item
ui-misc-choice-bad-option-num = a opção { $number } não está no cartão
ui-misc-choice-nothing-chosen = submissão pedida sem nada escolhido
ui-misc-nav-need-vault = o ecrã { $screen } precisa de um cofre aberto
ui-misc-console-script-started = { $job } iniciado; a saída aparecerá quando terminar
ui-misc-jobs-access-read = leitura
ui-misc-jobs-access-write = escrita
ui-misc-jobs-access-destructive = destrutivo
ui-misc-canvas-badge-card = CARTÃO
ui-misc-canvas-badge-note = NOTA
ui-misc-canvas-badge-text = TEXTO

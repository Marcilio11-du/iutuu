# ADR 0006 — Assistente de IA

Estado: Aceite, com pontos propostos · Data: 2026-12-15

## Contexto

Numa vídeo-aula, um conceito nem sempre fica claro. Perguntar num chat externo obriga a descrever todo o contexto, mesmo para uma dúvida pontual. O assistente deve conhecer a aula e o momento em que o aluno está. Isso inclui o que se vê (código no ecrã, comandos, erros) e o que o professor faz, não só o que diz: a maioria das aulas é gravação de ecrã, algumas têm câmara, duram em média 20 minutos e raramente passam de 30.

## Decisão

- **Modelo (aceite):** Gemini Flash, através do Google AI Studio, por ter os limites gratuitos mais largos. Os limites mudam e devem ser confirmados antes do lançamento.
- **Contexto, nível 1: linha do tempo da aula (proposta):** no upload, o vídeo é enviado uma só vez ao Gemini, que devolve texto com marcação de tempo por segmentos de 20 a 30 s: o que o professor disse, o que aparece no ecrã e o que está a fazer. Fica guardado com a aula e substitui a legenda simples no contexto. Cada pergunta leva essa linha do tempo, o minuto actual e a pergunta, sem pesquisa vectorial.
- **Contexto, nível 2: corte de vídeo (proposta):** em perguntas visuais ("o que mudou neste ecrã?"), o assistente envia também um corte do vídeo à volta do minuto actual (cerca de ±60 s), em vez da aula inteira.
- **Custo (medido num teste, 2026-12-15):** o Gemini amostra 1 fotograma por segundo e o áudio. Numa aula de 6 min 35 s (ecrã, 1080p) o AI Studio contou 41,5 mil tokens de vídeo, cerca de 105 por segundo, o valor da resolução baixa. Extrapolando: 20 min são cerca de 126 mil tokens de entrada e 30 min cerca de 189 mil, pagos uma só vez; um corte de 2 min são cerca de 13 mil. A saída (JSON) foi de uns 3 mil tokens (valor aproximado), cerca de 10 mil numa aula de 20 min. A resolução normal custaria cerca de 3 vezes mais e só se justifica se o código ficar ilegível.
- **Resposta (proposta):** indica o momento da aula em que algo foi dito, com ligação ao instante exacto.
- **Isolamento (proposta):** a ligação ao modelo fica num só módulo, atrás de uma interface, para trocar de fornecedor (por exemplo, Groq) sem mexer no resto.
- **Limites (proposta):** limite de pedidos por utilizador, para não esgotar a quota partilhada.

## Consequências

- A camada gratuita tem limites diários e, consoante a região, pode usar os dados para treino. Rever antes do lançamento.
- A análise corre uma vez por aula, no worker, e não bloqueia a publicação se falhar.
- Teste inicial (uma aula de ecrã de 6 min) positivo: código, comandos e marcações de tempo correctos, sem invenção. Faltam uma aula longa (20 a 30 min) e uma com câmara.
- Os fotogramas a 1 por segundo podem perder código que muda depressa; validar com aulas reais antes de fixar a taxa.
- Enviar as aulas a um fornecedor externo expõe o conteúdo dos professores: confirmar os termos do fornecedor e se o professor deve ser informado.
- A pesquisa na web é opcional e fica para depois.

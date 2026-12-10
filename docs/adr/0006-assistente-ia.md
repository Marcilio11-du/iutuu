# ADR 0006 — Assistente de IA

Estado: Aceite, com pontos propostos · Data: 2026-12-10

## Contexto

Numa vídeo-aula, um conceito nem sempre fica claro. Perguntar num chat externo obriga a descrever todo o contexto, mesmo para uma dúvida pontual. O assistente deve conhecer a aula e o momento em que o aluno está.

## Decisão

- **Modelo (aceite):** Gemini Flash, através do Google AI Studio, por ter os limites gratuitos mais largos. Os limites mudam e devem ser confirmados antes do lançamento.
- **Contexto (proposta):** cada pergunta leva a legenda completa da aula, com marcação de tempo, o minuto actual do aluno e a pergunta. A legenda de uma aula cabe no contexto do modelo, por isso não é preciso pesquisa vectorial.
- **Resposta (proposta):** indica o momento da aula em que algo foi dito, com ligação ao instante exacto.
- **Isolamento (proposta):** a ligação ao modelo fica num só módulo, atrás de uma interface, para trocar de fornecedor (por exemplo, Groq) sem mexer no resto.
- **Limites (proposta):** limite de pedidos por utilizador, para não esgotar a quota partilhada.

## Consequências

- A camada gratuita tem limites diários e, consoante a região, pode usar os dados para treino. Rever antes do lançamento.
- A pesquisa na web é opcional e fica para depois.

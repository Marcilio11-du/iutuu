# Módulos e comunicação

Conforme o código dos PRs abertos, até ao #94. Uma seta significa "chama" ou "usa"; a tracejado, o que está previsto mas ainda não está ligado.

```mermaid
flowchart TB
  B([Navegador])
  WK[Worker<br/>fora deste repositório]
  subgraph APP[Aplicação]
    WEB[routes/web.rs]
    API[routes/api.rs]
    MW[middleware<br/>autenticação, sessão revogada,<br/>Inertia, token do worker]
    H[http/handlers]
    POL[policies e models<br/>autorização]
    ACT[actions<br/>accounts, sessions, settings,<br/>content, activity, markdown, ai_keys]
    R2S[services/r2]
    AIS[services/assistant]
  end
  DB[(PostgreSQL)]
  R2[(Cloudflare R2)]
  G[Gemini]
  B --> WEB
  B -->|partes do vídeo, URL assinada| R2
  WK -.-> API
  WEB --> MW
  API --> MW
  MW --> H
  H --> POL
  H --> ACT
  H -->|upload multipart| R2S
  H --> DB
  POL --> DB
  ACT --> DB
  R2S --> R2
  ACT -.->|chave do aluno| AIS
  ACT -->|valida a chave| G
  AIS -.-> G
  WK -.-> R2
```

## Quem usa o quê

| Handler | Depende de |
| --- | --- |
| registration | `accounts`, `sessions`, `settings` |
| sessions | `sessions`, `settings` |
| passwords, profile | `sessions` |
| students | `accounts` |
| settings | `settings` |
| lessons, modules | `content` |
| lesson_progress | `activity` (regista) |
| activity, courses, history | `activity` (resume) |
| challenges, projects | `markdown` |
| ai_key | `ai_keys` |
| uploads | `services/r2` e tabela `upload_parts` |
| worker_jobs | tabela `processing_jobs` |
| notes, ratings | só os modelos |

## Ainda por ligar

- **Assistente:** `services/assistant` existe, mas nenhuma rota faz perguntas ao Gemini.
- **Reprodução de vídeo:** `services/r2` sabe assinar URLs de leitura, mas nenhum handler o usa.
- **Worker:** a API (`/worker/jobs/...`) está pronta; o processo que a consome não está no repositório.

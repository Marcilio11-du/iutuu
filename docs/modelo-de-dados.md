# Modelo de dados

Conforme as migrações dos PRs abertos, até ao #94. Em `dev` ainda só existem `users` e `sessions` (mais o que for entretanto integrado). Actualizar este ficheiro no mesmo PR que mudar uma migração.

Todas as chaves estrangeiras apagam em cascata. `created_at` e `updated_at` são omitidos nos diagramas.

## Contas

```mermaid
erDiagram
  users {
    bigint id PK
    string name
    string email UK
    string password
    enum role "admin ou student"
    boolean active
  }
  sessions {
    string id PK
    bigint user_id "sem FK"
    text payload
    int last_activity
    timestamp revoked_at "opcional"
  }
  ai_keys {
    bigint id PK
    bigint user_id FK, UK
    text ciphertext
    string nonce
    string key_id
    string last4
    timestamp validated_at
  }
  settings {
    string key PK
    text value
  }
  users ||..o{ sessions : "abre"
  users ||--o| ai_keys : "guarda"
```

## Conteúdo e vídeo

```mermaid
erDiagram
  courses {
    bigint id PK
    string title
    text description
    string area
    boolean published
  }
  modules {
    bigint id PK
    bigint course_id FK
    string title
    int position
  }
  lessons {
    bigint id PK
    bigint module_id FK
    string title
    int position
    boolean published
    string video_key "opcional"
    string captions_key "opcional"
    int duration_seconds
  }
  uploads {
    bigint id PK
    bigint lesson_id FK
    string object_key
    text multipart_upload_id
    int parts_total
    string status
  }
  upload_parts {
    bigint id PK
    bigint upload_id FK "único com part_number"
    int part_number
    string etag
  }
  processing_jobs {
    bigint id PK
    bigint lesson_id FK
    bigint upload_id FK
    string status
    int attempts
    int progress
    timestamp locked_at "opcional"
    string lock_token "opcional"
    text error "opcional"
  }
  courses ||--o{ modules : "tem"
  modules ||--o{ lessons : "tem"
  lessons ||--o{ uploads : "recebe"
  uploads ||--o{ upload_parts : "divide-se em"
  lessons ||--o{ processing_jobs : "processa"
  uploads ||--o{ processing_jobs : "origina"
```

## Actividade do aluno

```mermaid
erDiagram
  lesson_progresses {
    bigint user_id FK "único com lesson_id"
    bigint lesson_id FK
    bigint position_seconds
    boolean completed
    timestamp completed_at "opcional"
  }
  notes {
    bigint user_id FK
    bigint lesson_id FK
    bigint second
    text text
  }
  activities {
    bigint user_id FK "único com date"
    date date
    bigint seconds
  }
  ratings {
    bigint user_id FK "único com course_id"
    bigint course_id FK
    int score
    text comment
  }
  users ||--o{ lesson_progresses : ""
  lessons ||--o{ lesson_progresses : ""
  users ||--o{ notes : ""
  lessons ||--o{ notes : ""
  users ||--o{ activities : ""
  users ||--o{ ratings : ""
  courses ||--o{ ratings : ""
```

## Desafios e projectos

```mermaid
erDiagram
  challenges {
    bigint id PK
    bigint course_id FK
    bigint module_id FK "opcional"
    string title
    text body
  }
  challenge_attachments {
    bigint challenge_id FK
    string label
    text url
    int position
  }
  challenge_completions {
    bigint user_id FK "único com challenge_id"
    bigint challenge_id FK
    timestamp completed_at
  }
  projects {
    bigint id PK
    string title
    text cover_url "opcional"
    text description
  }
  project_links {
    bigint project_id FK
    string label
    text url
    string icon "opcional"
    int position
  }
  courses ||--o{ challenges : "tem"
  modules |o--o{ challenges : "pode ter"
  challenges ||--o{ challenge_attachments : "anexa"
  challenges ||--o{ challenge_completions : ""
  users ||--o{ challenge_completions : ""
  projects ||--o{ project_links : "tem"
```

## Ainda sem tabela

- Linha do tempo da aula gerada pelo Gemini ([ADR 0006](adr/0006-assistente-ia.md)).
- Perguntas ao assistente, necessárias para o limite diário por aluno.

Ficam de fora as tabelas do framework (`cache`, `jobs`).

# ADR 0001 — Stack da aplicação

Estado: Aceite · Data: 2026-12-10

## Contexto

A plataforma serve um grupo fechado, deve correr em servidores modestos e é desenvolvida por duas pessoas full stack. O projecto também serve para estudar uma stack recente.

## Decisão

- **Back-end e servidor web:** Laravel Rust (Axum e Tokio), compilado num único binário.
- **Front-end:** Inertia com React e TypeScript, servido pela própria aplicação.
- **Base de dados:** PostgreSQL.

## Consequências

- O Laravel Rust está em beta (primeira versão a 1 de Dezembro de 2026). A versão fica fixada no `Cargo.lock` e cada actualização é lida antes de ser aplicada.
- Não há front-end separado: as páginas recebem dados (*props*) dos *handlers*, e a especificação de design lista esses dados página a página.
- Compilar Rust demora. A compilação acontece no CI e só o binário, dentro de uma imagem Docker ([0007](0007-docker.md)), vai para os servidores.
- Uma única aplicação significa um só *deploy* e menos configuração de sessões e CORS.

## Alternativas consideradas

- **API e front-end separados** (por exemplo, front na Vercel): rejeitada por duplicar o *deploy* e a gestão de sessões.
- **Outro framework de back-end:** rejeitado; a escolha também visa estudar o Laravel Rust.

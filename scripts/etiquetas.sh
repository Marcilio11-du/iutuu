#!/usr/bin/env bash
# Cria (ou actualiza) as etiquetas do repositório. Precisa do GitHub CLI autenticado (`gh auth login`).
# Uso: scripts/etiquetas.sh [dono/repositório]
set -euo pipefail

repo="${1:-$(gh repo view --json nameWithOwner --jq .nameWithOwner)}"

criar() {
    gh label create "$1" --color "$2" --description "$3" --repo "$repo" --force
}

criar "tipo: funcionalidade" "0e8a16" "Funcionalidade nova"
criar "tipo: bug" "d73a4a" "Algo não funciona como esperado"
criar "tipo: tarefa" "5319e7" "Infra, CI, documentação e outras tarefas técnicas"
criar "área: back-end" "1d76db" "Aplicação, API e base de dados"
criar "área: front-end" "c5def5" "Páginas, componentes e design"
criar "área: infra" "fbca04" "Docker, servidores e deploy"
criar "área: ci" "bfdadc" "Pipelines e automatização"
criar "essencial" "b60205" "Obrigatória para o projecto funcionar"
criar "opcional" "cfd3d7" "Pode ser adiada ou cortada"
criar "fase 1" "ededed" "Assistir e gerir conteúdo"
criar "fase 2" "ededed" "Estudar melhor: IA, notas, progresso"
criar "fase 3" "ededed" "Descobrir e expandir"
criar "bloqueada" "e99695" "Depende de outra issue ou decisão"

# Arquitectura

Visão de conjunto da aplicação em produção. As decisões estão em [docs/adr](adr/README.md). Ver também o [modelo de dados](modelo-de-dados.md) e os [módulos](modulos.md).

```mermaid
flowchart TB
  U([Utilizador])
  CF[Cloudflare<br/>DNS e túnel]
  subgraph S1[Servidor 1]
    A[Aplicação A]
    P[(PostgreSQL<br/>primária)]
  end
  subgraph S2[Servidor 2]
    B[Aplicação B]
    R[(PostgreSQL<br/>réplica)]
  end
  O[(Cloudflare R2<br/>vídeos e legendas)]
  W[Worker<br/>FFmpeg e legendas]
  U -->|páginas| CF
  CF --> A
  CF --> B
  A --> P
  B --> P
  P -. replicação .-> R
  U -->|vídeo HLS| O
  A -->|URLs assinadas| O
  B -->|URLs assinadas| O
  W -->|lê e escreve| O
  W -->|API autenticada| CF
```

## Componentes

| Componente | Função | ADR |
| --- | --- | --- |
| Aplicação | Laravel Rust com Inertia, React e TypeScript, num único binário | [0001](adr/0001-stack.md) |
| Duas instâncias | Mesma aplicação em dois servidores, sem estado local | [0002](adr/0002-implantacao-e-dados.md) |
| PostgreSQL | Uma primária (escritas) e uma réplica | [0002](adr/0002-implantacao-e-dados.md) |
| Cloudflare | DNS e túnel de entrada | [0003](adr/0003-entrada-cloudflare.md) |
| R2 e worker | Armazenamento e processamento de vídeo | [0004](adr/0004-video.md) |
| Contas e sessões | Criação só pelo admin; máximo de duas sessões | [0005](adr/0005-contas-e-sessoes.md) |
| Assistente de IA | Gemini Flash com a linha do tempo da aula (fala e ecrã) | [0006](adr/0006-assistente-ia.md) |
| Docker | PostgreSQL em desenvolvimento; imagem da aplicação em produção, publicada no GHCR | [0007](adr/0007-docker.md) |

## Fluxo de upload

1. O administrador envia os dados da aula; a aplicação regista-a e devolve URLs assinadas.
2. O navegador envia o ficheiro em partes, directamente para o R2.
3. A aplicação guarda as partes concluídas, para retomar se a ligação cair.
4. O worker gera as resoluções em HLS e as legendas com marcação de tempo.
5. A aula fica disponível quando o processamento termina.

## Quando um servidor cai

| Cai | Efeito |
| --- | --- |
| Servidor 2 | O serviço continua; fica-se sem réplica actualizada até voltar |
| Servidor 1 | A réplica é promovida manualmente e a aplicação B passa a apontar para ela |

# ADR 0007 — Docker no desenvolvimento e no deploy

Estado: Aceite, com pontos propostos · Data: 2026-12-10

Os pontos marcados **(proposta)** ainda não foram confirmados.

## Contexto

A aplicação corre em dois servidores de proveniências diferentes, e a equipa tem duas pessoas. É preciso que o deploy seja simples e repetível, e que o ambiente de desenvolvimento seja igual para todos. Os testes precisam de uma base de dados PostgreSQL real.

## Decisão

- **Desenvolvimento:** `docker-compose.yml` com PostgreSQL 18 (a mesma versão do CI). A aplicação corre no computador de cada pessoa com `laravel dev` e liga-se a esse PostgreSQL.
- **Imagem de produção:** `Dockerfile` em várias fases. Compila os assets e o binário em modo *release* e produz uma imagem final pequena, com o binário, os assets, as vistas e a pasta `storage`, a correr sem privilégios de administrador.
- **Publicação:** ao criar uma tag `vX.Y.Z` em `prod`, o CI constrói a imagem e publica-a no GitHub Container Registry (`ghcr.io/marcilio11-du/iutuu`).
- **Servidores:** cada um corre, com Docker Compose, a aplicação, um worker de filas (`queue:work`) e o `cloudflared` (ver [0003](0003-entrada-cloudflare.md)). O modelo está em [`deploy/`](../../deploy/README.md).
- **Migrações (proposta):** correm uma vez por versão, num só servidor, antes de arrancar a nova versão (`migrate --force`), como pede a documentação do framework.
- **Actualizar e voltar atrás:** mudar a tag da imagem e repetir `docker compose up -d`.
- **Sem estado no contentor:** sessões, filas e cache vivem na base de dados e os vídeos no R2. O que for escrito em `storage/` perde-se quando o contentor é recriado; logs vão para `stderr`.

## Fora do âmbito (decidir à parte)

- Base de dados de produção em contentor ou instalada no servidor. Afecta a replicação e a promoção manual do [0002](0002-implantacao-e-dados.md).
- O worker de vídeo (FFmpeg), que terá a sua própria imagem ([0004](0004-video.md)).

## Consequências

- Os dois servidores precisam do Docker Engine instalado.
- O deploy deixa de depender de ter o Rust, o Node ou outras ferramentas nos servidores.
- Uma versão é uma tag: o *rollback* é repor a tag anterior.
- A imagem só compila com o `Cargo.lock` versionado (`--locked`); sem ele, a construção falha.
- É preciso configurar na aplicação os proxies de confiança (`trust_proxies`), para o IP real do utilizador chegar através do túnel. Fica numa issue de back-end.
- Por omissão, os pacotes do GitHub Container Registry nascem privados; o pacote tem de ser tornado público, ou os servidores fazem `docker login`.

## Alternativas consideradas

- **Binário com systemd:** rejeitada. Obriga a copiar ficheiros e a manter o ambiente de cada servidor à mão, o que complica o deploy.
- **Docker Hub:** possível, mas o GitHub Container Registry está ligado ao repositório e é gratuito em repositórios públicos.

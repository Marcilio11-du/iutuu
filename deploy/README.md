# Deploy com Docker

Cada servidor corre a mesma pilha: a aplicação, um worker de filas e o `cloudflared` (túnel). Decisões em [ADR 0007](../docs/adr/0007-docker.md). Estes passos são um modelo e devem ser validados no primeiro deploy.

## Primeira vez, em cada servidor

1. Instala o Docker Engine e o plugin Compose.
2. Copia a pasta `deploy/` para o servidor.
3. Cria `deploy/.env` e `deploy/.env.production` a partir dos exemplos (`.env.example` e `.env.production.example`) e preenche-os.
   - `APP_KEY`: a **mesma** nos dois servidores. Gera-a uma vez com `docker run --rm ghcr.io/marcilio11-du/iutuu:<versão> ./iutuu key:generate --show`.
   - `TUNNEL_TOKEN`: o **mesmo** token nos dois servidores.
4. A imagem é pública só se o pacote estiver público no GitHub (Packages → Package settings). Se não estiver, faz `docker login ghcr.io`.

## Migrações

Correm **uma vez por versão, num só servidor** (o da base de dados primária), antes de arrancar a nova versão:

```bash
docker compose run --rm app ./iutuu migrate --force
```

## Arrancar ou actualizar

```bash
# Em deploy/.env, define IUTUU_VERSION=<tag> (por exemplo, 0.2.0)
docker compose pull
docker compose up -d
docker compose ps
```

O `app` só fica *healthy* quando `/up` responde, e o `cloudflared` só arranca depois disso.

## Voltar atrás

Volta a pôr a tag anterior em `IUTUU_VERSION` e repete `docker compose up -d`. As migrações são compatíveis com a versão anterior ([ADR 0002](../docs/adr/0002-implantacao-e-dados.md)), por isso não precisam de ser desfeitas.

## Ainda em aberto

- Base de dados de produção em contentor ou nativa (ADR próprio).
- Proxies de confiança (`trust_proxies`) na aplicação, para o IP real do utilizador chegar através do túnel. Issue de back-end.

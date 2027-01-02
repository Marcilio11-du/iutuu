# Contribuir

Este guia descreve como trabalhamos. As decisões técnicas estão em [docs/adr](docs/adr/README.md).

## Ambiente de desenvolvimento

Precisas de:

- Rust 1.99 ou superior ([rustup](https://rustup.rs));
- Node.js 24 (LTS). Versões ímpares, como a 25, não são suportadas;
- Docker, para o PostgreSQL;
- o [Laravel CLI](https://laravel.com/rust/docs/0.x/installation) (`curl -fsSL https://laravel.com/install.sh | sh`).

```bash
cp .env.example .env
laravel key:generate --show   # cola o resultado em APP_KEY, no .env
docker compose up -d          # PostgreSQL de desenvolvimento
npm install
laravel migrate
laravel dev                   # http://127.0.0.1:8000
```

Antes de abrir o PR, corre o que o CI corre: `cargo fmt`, `cargo clippy --all-targets`, `cargo test`, `npm run types:check` e `npm run check`.

## Dados de exemplo

Para popular a base local com um administrador, um aluno e um curso de exemplo:

```bash
laravel db:seed
```

Para recriar a base de dados de desenvolvimento e semeá-la:

```bash
laravel migrate:fresh --seed
```

O seeder só corre com `APP_ENV=local` ou `APP_ENV=testing`; em qualquer outro ambiente é recusado sem criar dados. As contas de exemplo são `admin@iutuu.test` (administrador) e `aluno@iutuu.test` (aluno), ambas com a palavra-passe `password`.

## Branches

| Branch | Função |
| --- | --- |
| `prod` | Código em produção. Não se mexe directamente; só recebe PRs de lançamento vindos de `dev`. |
| `dev` | Branch de integração e **predefinida** do repositório. Todas as alterações chegam aqui. |
| `<tipo>/<n>-<resumo>` | Uma branch por issue, criada a partir de `dev`. Exemplo: `feat/12-sessoes-activas`. É apagada automaticamente após o merge. |

> `Closes #n` só fecha a issue quando o PR é integrado na branch predefinida. Por isso `dev` deve ser a predefinida (Settings → General → Default branch).

## Issues e milestones

- Toda a alteração nasce de uma issue, associada a uma milestone.
- A milestone dá contexto: quem pegar no projecto mais tarde percebe como o desenvolvimento evoluiu.
- A descrição da issue é clara e técnica e contém:
  - **Contexto:** o que e porquê.
  - **Solução proposta:** com base nos ADRs. É uma proposta, não uma imposição.
  - **Fluxo de trabalho:** um resumo curto, só como ajuda.
  - **Critérios de aceitação.**

## Antes de implementar

As issues não listam ficheiros nem módulos: o esqueleto e o código que já existe mostram o padrão. Antes de escrever código:

- Lê o ADR e a issue relevantes, e as issues de que esta depende.
- Abre um ou dois ficheiros vizinhos (um handler, um modelo, um teste) e segue o mesmo estilo. Se não houver padrão ainda, a tua solução passa a ser o padrão: explica-a no PR.
- Lê a skill respectiva em `.agents/skills/` e a documentação do framework, em vez de adivinhar APIs.
- Se algo na issue estiver ambíguo ou na secção «A confirmar», pergunta na issue antes de implementar.

## Quadro do projecto

O quadro (GitHub Projects) mostra o estado de cada issue e é actualizado quase todo automaticamente:

| Coluna | Quando |
| --- | --- |
| Backlog | A issue entra no quadro. |
| In progress | Alguém começou (branch criada, sem PR). Move-se à mão, ou volta para aqui quando a revisão pede alterações. |
| In review | Um PR está ligado à issue (`Closes #n`). |
| Done | O PR é integrado ou a issue é fechada. |

Só as issues entram no quadro, não os PRs (por isso os do Dependabot ficam de fora). O que bloqueia uma issue vê-se na própria issue («Blocked by»).

## Commits

Seguimos [Conventional Commits](https://www.conventionalcommits.org/pt-br/v1.0.0/):

```
tipo(âmbito): resumo no imperativo
```

Tipos: `feat`, `fix`, `docs`, `refactor`, `test`, `perf`, `ci`, `chore`. Mudanças que quebram compatibilidade levam `!` (por exemplo, `feat(auth)!: ...`).

## Pull requests

- Um PR por issue, que a implementa por inteiro.
- A descrição inclui `Closes #n`.
- O título segue Conventional Commits.
- O CI tem de passar antes da revisão.
- Cada PR é revisto por outro membro do projecto. Quem revê comenta, quem escreveu responde e corrige.
- Proposta: integrar com **squash**, para ficar um commit por issue em `dev`, com o título do PR como mensagem.

## Rever um PR

O CI já verifica formatação, `clippy`, testes, segurança e build. Quem revê olha para o que o CI não vê.

**Primeiro:** lê a issue e os critérios de aceitação. O PR faz o que a issue pede, e só isso?

**O que verificar**

- **Comportamento:** corre o PR localmente e segue o «Como testar». Experimenta o caminho feliz e um erro.
- **Testes:** cobrem o comportamento novo e os casos de erro, e não testam o framework. Um teste que nunca falharia não vale nada.
- **Segurança e acessos:** cada rota tem a política certa (aluno não vê dados de outro, só o admin faz acções de admin). Nada de segredos, `.env` ou chaves no código. Entradas validadas com `Valid<T>`. Regras sensíveis (chave de registo, limite de sessões) vivem no serviço, não só no formulário.
- **Base de dados:** a migração só avança e é compatível com a versão anterior da aplicação (ver ADR 0002). Há índices para o que se pesquisa. Sem consultas dentro de ciclos.
- **Estilo:** segue o padrão dos ficheiros vizinhos e o `AGENTS.md`. Handlers curtos e orientados ao recurso, sem camadas especulativas, comentários só para o porquê.
- **Front-end (quando houver):** os props da página têm tipos, os estados vazio, de erro e de carregamento estão tratados, e funciona no telemóvel.
- **Documentação:** o ADR ou a documentação mudou se a decisão mudou.

**Como comentar**

- Diz o que vês e porquê, e propõe uma alternativa. Pergunta se não tiveres a certeza.
- Marca `nit:` para detalhes que não bloqueiam e `bloqueia:` para o que tem de mudar antes do merge.
- Quem escreveu responde a cada comentário e resolve-o. Quem revê aprova quando os `bloqueia:` estiverem tratados.
- Revê em até um dia útil. PRs pequenos ajudam: se o PR passar de umas centenas de linhas, pede para o dividir.

## CI

O CI é a primeira camada de revisão: o que uma máquina verifica não deve ficar para a revisão humana. Corre em cada PR para `dev` e `prod` e verifica:

- formatação e *lint* do Rust (`cargo fmt --check`, `cargo clippy -D warnings`) e do front-end (`npm run check`);
- testes (`cargo test`), com PostgreSQL;
- tipos do front-end (`npm run types:check`) e *build* dos assets;
- título do PR em Conventional Commits;
- auditoria de dependências (`cargo audit`, `npm audit`);
- procura de segredos (gitleaks);
- construção da imagem Docker.

## Lançamentos

1. PR de `dev` para `prod`.
2. Tag semântica (`vX.Y.Z`) em `prod`.
3. A tag publica a imagem Docker no GitHub Container Registry (ver [deploy](deploy/README.md)).
4. GitHub Release com notas geradas a partir dos commits.

## Segurança

O repositório é público. Nunca se fazem commits de segredos, chaves ou endereços de servidores. A configuração vive em variáveis de ambiente; o repositório só tem um `.env.example` com valores fictícios.

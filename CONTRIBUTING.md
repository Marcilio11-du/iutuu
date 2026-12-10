# Contribuir

Este guia descreve como trabalhamos. As decisões técnicas estão em [docs/adr](docs/adr/README.md).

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

## CI

O CI é a primeira camada de revisão: o que uma máquina verifica não deve ficar para a revisão humana. A lista exacta é definida na issue do CI e inclui, no mínimo:

- formatação e *lint* (por exemplo, `cargo fmt --check` e `cargo clippy`);
- testes automatizados;
- compilação;
- verificação do título do PR (Conventional Commits);
- verificação de dependências e de segredos.

## Lançamentos

1. PR de `dev` para `prod`.
2. Tag semântica (`vX.Y.Z`) em `prod`.
3. GitHub Release com notas geradas a partir dos commits.

## Segurança

O repositório é público. Nunca se fazem commits de segredos, chaves ou endereços de servidores. A configuração vive em variáveis de ambiente; o repositório só tem um `.env.example` com valores fictícios.

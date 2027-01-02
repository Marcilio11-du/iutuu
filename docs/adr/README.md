# Decisões de arquitectura (ADR)

Cada ADR regista uma decisão, o contexto e as consequências. Um ADR **aceite** foi decidido pela equipa; um ADR ou ponto **proposto** ainda pode mudar e deve ser confirmado na issue respectiva.

| N.º | Decisão | Estado |
| --- | --- | --- |
| [0001](0001-stack.md) | Stack da aplicação | Aceite |
| [0002](0002-implantacao-e-dados.md) | Implantação e base de dados | Aceite |
| [0003](0003-entrada-cloudflare.md) | Entrada de tráfego com Cloudflare | Aceite, a validar |
| [0004](0004-video.md) | Armazenamento e reprodução de vídeo | Parcialmente aceite |
| [0005](0005-contas-e-sessoes.md) | Contas e sessões | Aceite |
| [0006](0006-assistente-ia.md) | Assistente de IA | Aceite, com pontos propostos |
| [0007](0007-docker.md) | Docker no desenvolvimento e no deploy | Aceite, com pontos propostos |
| [0008](0008-chave-ia-por-utilizador.md) | Chave de IA por utilizador, cifrada no servidor | Aceite |

## Modelo

```markdown
# ADR NNNN — Título

Estado: Proposta | Aceite | Substituída por NNNN · Data: AAAA-MM-DD

## Contexto
## Decisão
## Consequências
## Alternativas consideradas
```

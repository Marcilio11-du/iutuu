# ADR 0005 — Contas e sessões

Estado: Aceite · Data: 2026-12-10

## Contexto

O acesso é para um grupo fechado. As contas não podem ser criadas por terceiros e uma conta não deve ser partilhada livremente.

## Decisão

- **Criação de contas:** só o administrador cria contas.
- **Chave de registo:** um interruptor guardado na base de dados, desligado por defeito. Só o administrador o liga e desliga, numa zona de perigo do painel. Quando ligado, as pessoas podem criar a própria conta.
- **Sessões:** no máximo duas activas por conta, guardadas na base de dados. No terceiro login, termina-se a sessão mais antiga.

## Detalhes de implementação (proposta)

- A chave é verificada **no serviço que cria contas**, e não apenas nas rotas ou no formulário. Com a chave desligada, nenhuma via cria uma conta, incluindo pedidos directos à API.
- Contar, revogar e criar sessões acontece numa só transacção, com bloqueio da linha do utilizador, para evitar que dois logins simultâneos ultrapassem o limite.
- Guarda-se um identificador da sessão (de preferência o seu *hash*), a data de criação e a última actividade.

## Consequências

- Os testes devem tentar criar contas por todas as vias possíveis com a chave desligada.
- Um terceiro dispositivo faz sair o mais antigo sem aviso; a interface deve explicá-lo ao utilizador afectado.

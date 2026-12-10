# ADR 0002 — Implantação e base de dados

Estado: Aceite · Data: 2026-12-10

## Contexto

Pretende-se redundância sem a complexidade de um cluster. Há dois servidores disponíveis, de proveniências diferentes.

## Decisão

- A mesma aplicação corre em **dois servidores**, uma instância em cada.
- **PostgreSQL** com uma **primária** no servidor 1 e uma **réplica** no servidor 2. Só a primária aceita escritas; as duas instâncias ligam-se à primária.
- Na primeira versão, a promoção da réplica é **manual**: um script testado e um procedimento escrito.
- Os *backups* são feitos à parte. A réplica não é *backup*, porque copia também os erros.

## Condições para as instâncias

- Sem estado local: sessões, filas e progresso vivem na base de dados.
- A mesma chave da aplicação nas duas instâncias; senão uma não lê os cookies cifrados pela outra.
- Os ficheiros estáticos das duas versões ficam disponíveis durante um *deploy*.
- As migrações são compatíveis com a versão anterior da aplicação.

## Consequências

- Se o servidor 1 cair, há alguns minutos de paragem até a réplica ser promovida.
- Promover automaticamente exige um terceiro nó que desempate; sem ele, uma falha de rede pode criar duas primárias (*split-brain*). Fica para quando o uso o justificar, com ferramentas como Patroni.

## Alternativas consideradas

- **Escritas nas duas bases (*multi-primary*):** rejeitada. Os dados divergem e a resolução de conflitos é complexa.
- **Promoção automática desde já:** adiada pelo custo de um terceiro nó e de testar as falhas.

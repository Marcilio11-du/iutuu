# ADR 0003 — Entrada de tráfego com Cloudflare

Estado: Aceite, a validar · Data: 2026-12-10

## Contexto

É preciso distribuir pedidos pelas duas instâncias e tolerar a queda de uma, com o menor custo de implementação. Um dos servidores não tem as portas abertas para a Internet.

## Decisão

- O DNS do domínio fica na Cloudflare.
- Cada servidor corre o `cloudflared`, com o **mesmo túnel** nos dois. O túnel faz ligações de saída para a Cloudflare, que entrega os pedidos à aplicação local.
- Os **vídeos não passam pelo túnel**: são servidos a partir do R2 (ver [0004](0004-video.md)).

## A validar antes de adoptar

- Se o mesmo túnel em dois servidores faz *failover* como esperado.
- A latência a partir de Angola.
- As condições de uso da Cloudflare actuais para o tráfego desta aplicação.

## Consequências

- Não são precisas portas abertas nem DDNS.
- A Cloudflare termina o TLS e vê o tráfego em claro, e passa a ser uma dependência.
- É necessário um domínio.

## Alternativas consideradas

- **Load balancer próprio:** mais configuração e outro ponto de falha.
- **DNS com *failover* sem túnel:** exige IPs públicos estáveis e depende do TTL do DNS.

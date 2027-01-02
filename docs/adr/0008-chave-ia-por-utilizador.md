# ADR 0008 — Chave de IA por utilizador, cifrada no servidor

Estado: Aceite · Data: 2026-12-30

## Contexto

O Google AI Studio não permite criar chaves em nome de outra pessoa. O assistente de IA (#32/#33) precisa de uma chave Gemini, mas não deve existir uma chave partilhada da aplicação no repositório nem no front-end.

## Decisão

- Cada conta gera uma chave no Google AI Studio e a chave é validada pelo servidor em `GET https://generativelanguage.googleapis.com/v1beta/models` com o cabeçalho `x-goog-api-key`.
- A chave é cifrada em repouso com AES-256-GCM, com nonce único por registo e `key_id` para rotação da chave mestra. A chave mestra vive na variável de ambiente `AI_KEY_MASTER_KEY` (32 bytes em hexadecimal) e `AI_KEY_ID` identifica a versão.
- A base de dados guarda apenas `ciphertext`, `nonce`, `key_id`, `last4` e `validated_at`. A chave completa nunca regressa ao front-end nem é escrita em logs/erros.
- A API autenticada `GET/PUT/DELETE /api/me/ai-key` expõe apenas se existe chave e os últimos quatro caracteres; o `PUT` tem limite de pedidos.
- O front-end nunca guarda a chave em `localStorage`; usa a área de transferência de forma explícita/assistida, só envia o conteúdo quando corresponde ao formato `AIza…`, e oferece sempre o campo manual.
- As chamadas ao Gemini são feitas pelo back-end com a chave decifrada do utilizador autenticado.

## Consequências

- Perder a chave mestra implica pedir a cada utilizador que volte a colar a sua chave.
- A leitura automática da área de transferência é best effort e depende do navegador; o campo manual é obrigatório.
- A chave pertence à conta e é partilhada pelas sessões dessa conta.

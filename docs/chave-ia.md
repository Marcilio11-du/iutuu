# Chave de IA por utilizador

O assistente de IA usa uma chave Gemini criada por cada utilizador no Google AI Studio. A chave nunca é guardada no navegador (`localStorage`) nem enviada directamente do browser para o Google: é enviada ao back-end, validada e cifrada em repouso.

## Fluxo na interface (Perfil → Chave de IA)

1. O utilizador escolhe **Gerar chave**: abre `https://aistudio.google.com/apikey` num novo separador (`noopener,noreferrer`) e o ecrã fica à espera durante 10 minutos.
2. Ao regressar ao site (`visibilitychange`/`focus`), a página tenta ler a área de transferência (`navigator.clipboard.readText()`).
3. Só o conteúdo que corresponde exactamente a `^AIza[0-9A-Za-z_-]{35}$` é enviado ao servidor; qualquer outro é ignorado silenciosamente.
4. O campo **Colar chave** e o botão **Colar da área de transferência** estão sempre disponíveis como alternativa manual.
5. Após sucesso, o ecrã mostra «Chave ligada ••••abcd», com **Substituir** e **Remover**.

Aviso: «Só lemos a área de transferência depois de clicares em Gerar chave e enquanto este ecrã estiver à espera.»

## Servidor

- `GET /api/me/ai-key` — `{ configured, last4, validatedAt }`, sem a chave completa.
- `PUT /api/me/ai-key` — recebe `{ "api_key": "AIza…" }`, valida o formato, consulta `generativelanguage.googleapis.com/v1beta/models` com `x-goog-api-key`, cifra com AES-256-GCM e guarda apenas `ciphertext`, `nonce`, `key_id`, `last4` e `validated_at`. Tem limite de 5 pedidos por minuto.
- `DELETE /api/me/ai-key` — remove a chave (204).
- A chave mestra vem de `AI_KEY_MASTER_KEY` (64 caracteres hexadecimais) e `AI_KEY_ID` (por omissão `v1`), documentados em `.env.example`, `docker-compose.yml` e `deploy/`.

Erros distinguidos: chave inválida (422), quota esgotada (429), falta de rede/serviço indisponível (503), permissão negada para ler a área de transferência e conteúdo fora do formato (não enviado).

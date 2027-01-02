# ADR 0004 — Armazenamento e reprodução de vídeo

Estado: Parcialmente aceite · Data: 2026-12-10

Os pontos marcados **(proposta)** ainda não foram confirmados.

## Contexto

Os vídeos são grandes, enviados em alta resolução por administradores com ligações por vezes fracas, e devem ser vistos em várias resoluções.

## Decisão

- **Armazenamento (aceite):** Cloudflare R2, compatível com S3. A camada gratuita inclui 10 GB por mês e não há custo de saída de dados.
- **Cliente S3 (aceite):** o disco S3 do `laravel-rust` (feature `s3`, AWS SDK for Rust), registado como disco `r2` em `src/config/filesystems.rs` a partir de `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_BUCKET` e `R2_PUBLIC_URL`, com região `auto` e endpoint `https://<conta>.r2.cloudflarestorage.com`. `src/services/r2.rs` gera URLs assinadas de envio e de leitura com validade curta.
- **Upload (aceite):** o navegador envia o ficheiro em partes (multipart S3) directamente para o R2, com URLs assinadas por parte; a aplicação guarda as partes concluídas para retomar um envio interrompido e conclui o multipart ao receber a última parte.
- **Processamento (proposta):** um worker com FFmpeg, separado da aplicação, gera as resoluções em HLS e, a seguir, a análise da aula (ver ADR 0006) com marcação de tempo. Fala com a aplicação por API autenticada, sem acesso directo à base de dados, e pergunta por trabalhos pendentes (modelo *pull*).
- **Reprodução (proposta):** HLS adaptativo com URLs temporárias. O HLS cifrado é opcional.
- **Legendas e linha do tempo (proposta):** as legendas vêm da análise do vídeo pelo Gemini, que também produz a linha do tempo (fala e ecrã) usada pelo assistente de IA. Ficam guardadas com a aula, em ficheiros com marcação de tempo.

## Consequências

- Acima da camada gratuita, o R2 custa 0,015 USD por GB por mês.
- Há uma só cópia dos vídeos processados; os originais devem ser guardados noutro sítio.
- As URLs temporárias e a cifragem dificultam a descarga, mas não a impedem: a gravação do ecrã não se consegue evitar.
- O worker pode correr numa VM gratuita, mas a disponibilidade depende do fornecedor.

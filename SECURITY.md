# Segurança

## Versões suportadas

| Versão | Suporte |
| --- | --- |
| 3.x | correções de segurança e bugs |
| < 3.0 | não suportado |

## Como reportar

Abra um **GitHub Security Advisory** privado em
<https://github.com/brunossouza/taiga-mcp/security/advisories/new>.

Inclua: versão, forma de uso (stdio/HTTP/container), passos de reprodução e impacto.
Não abra issue pública antes do aviso.

## Modelo de segurança

- **Credenciais** vêm apenas do ambiente (`TAIGA_URL`, `TAIGA_USERNAME`,
  `TAIGA_PASSWORD`, `TAIGA_API_TOKEN`). Não há arquivo de configuração com segredos.
- **Redaction**: `Config` e `AuthMode` mascaram senha/token em `Debug`; mensagens de
  erro truncam corpos de resposta e nunca incluem credenciais.
- **stdout limpo** no transporte stdio: logs vão exclusivamente para stderr.
- **Escrita controlada**: `TAIGA_READ_ONLY=true` bloqueia qualquer mutação. Operações
  irreversíveis exigem, além disso, `TAIGA_ENABLE_DESTRUCTIVE=true`.
- **Upload de anexos**: `file_path` só é aceito dentro de `TAIGA_ALLOWED_UPLOAD_DIRS`
  (checagem após `canonicalize`, sem path traversal); o arquivo é aberto uma única
  vez, validado no descritor aberto (arquivo regular, sem symlink; FIFO não bloqueia
  no Unix) e lido de forma limitada por `TAIGA_MAX_UPLOAD_BYTES`. Alternativa é
  `content_base64`.
- **Respostas limitadas**: `TAIGA_MAX_RESPONSE_BYTES` é verificado em
  `Content-Length` e durante o streaming, abortando a resposta antes de bufferizar
  o payload inteiro (inclusive comprimido); paginação tem cap em
  `TAIGA_MAX_PAGINATION_PAGES`.
- **HTTP**: allowlist de `Host` (anti DNS rebinding), validação de `Origin`
  (rejeita requisições de navegador), limite de corpo
  (`TAIGA_HTTP_MAX_BODY_BYTES`), shutdown gracioso. Não há autenticação própria do
  servidor MCP — proteja a porta com rede privada, proxy autenticado ou mTLS.
- **TLS**: `reqwest` com `rustls` e `webpki-roots`; nenhuma dependência de OpenSSL.
  Use `https://` em `TAIGA_URL`; com `http://` e credenciais/token, o servidor
  registra aviso em stderr de que os segredos trafegam sem criptografia.
- **Container**: roda como usuário não-root (`uid 10001`), imagem Debian slim.
- **Sem persistência própria**: tokens ficam em memória; nada é gravado em disco
  (exceto uploads que você mesmo apontar como `file_path`).

## Recomendações de implantação

1. Use um usuário Taiga dedicado, com o menor papel possível.
2. Em HTTP, exponha apenas em loopback ou atrás de proxy autenticado.
3. Habilite `TAIGA_READ_ONLY` em cenários de consulta/relatório.
4. Deixe `TAIGA_ENABLE_DESTRUCTIVE` desligado por padrão.
5. Restrinja `TAIGA_ALLOWED_UPLOAD_DIRS` ao mínimo necessário.
6. Rode com `TAIGA_LOG_LEVEL=info` (ou menor) em produção; não habilite `debug` com
   dados sensíveis.
7. Use `https://` em `TAIGA_URL`; se precisar de `http://` em rede isolada, trate o
   aviso de credenciais sem TLS e restrinja a rota ao mínimo possível.

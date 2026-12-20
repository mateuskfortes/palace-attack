# Registro de mudanças para IA

Este registro conserva decisões técnicas e mudanças de comportamento que podem ser importantes em tarefas futuras de agentes. Ele complementa o código e o histórico Git; não substitui nenhum dos dois.

## O que registrar

Crie uma nota para uma mudança coerente quando ela introduzir uma regra, contrato, limite, decisão de arquitetura, convenção de assets ou limitação que não seja óbvia ao ler o código atual. Registre também a validação feita e o que ainda não foi implementado.

Não crie uma nota para cada commit. Mudanças locais e autoexplicativas, como formatação ou renomeações sem impacto, ficam cobertas pelo Git. Não copie notas de versão do jogo para cá; elas pertencem ao processo em `docs/technical/versioning.md`.

## Organização e nomes

Guarde uma nota por mudança em `changes/AAAA/MM/`. Use `<sha-curto>-<assunto>.md` quando já houver commit; antes do commit, use `<AAAA-MM-DD>-<assunto>.md` e atualize o nome e o campo de commit quando o SHA estiver disponível. Use um assunto curto em `kebab-case`.

Notas são históricas e concisas. Não reescreva uma nota antiga para refletir o estado atual; crie outra nota que registre a mudança posterior. Cada worktree deve criar seu próprio arquivo para reduzir conflitos entre agentes.

## Como agentes consultam o registro

Antes de trabalhar, procure notas por domínio, item ou nome de módulo com `rg -n` e leia apenas os arquivos relevantes. Trate as notas como contexto histórico: confirme o comportamento atual no código, em `AGENTS.md` e na documentação vigente. Se uma nota contradiz esses arquivos, não a use como regra atual; registre a correção numa nota nova quando ela for duradoura.

## Modelo

```markdown
# Título curto

- Data: AAAA-MM-DD
- Commit: SHA curto ou `pendente`
- Domínios: lista curta

## Mudança
- O que mudou e por quê.

## Decisões e impactos
- Regras, contratos ou limites importantes para tarefas futuras.

## Validação e pendências
- Comandos ou verificações feitos; diga quando não houve teste.
- Comportamento planejado que ainda não existe.
```

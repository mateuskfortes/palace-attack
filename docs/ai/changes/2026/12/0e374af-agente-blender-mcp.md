# Agente de modelagem com Blender MCP

- Data: 2026-12-22
- Commit: `0e374af`
- Domínios: Blender, assets, Codex

## Mudança

- O agente de projeto `blender_modeler` usa o MCP da sessão principal e lê duas skills locais adaptadas para o fluxo Blender e Bevy. O guia em `docs/technical/assets.md` registra uso, origem e licença.
- O agente principal delega automaticamente a etapa de Blender ao `blender_modeler` pelo conteúdo do pedido. O agente de modelagem opera a cena em exclusividade e o principal coordena a integração Rust quando solicitada.

## Validação e pendências

- Os dois arquivos SKILL.md passaram no quick_validate. O TOML foi lido e os caminhos conferidos. A sessão principal consultou o addon e a cena do Blender via MCP. A delegação em nova sessão ainda precisa de conferência.

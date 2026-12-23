---
name: blender-stylized-game-assets
description: Modelar e animar assets low poly Cozy Fantasy, conferir encaixes e preparar GLBs para o Bevy usando o Blender MCP do Palace Attack.
---

# Modelagem no Blender MCP

## Cena e volumes

- Consulte o estado do addon, a cena e a vista atual pelo MCP. Use execute_blender_code para ler bpy.data.filepath, bpy.data.is_dirty, coleções e transformações. Trabalhe na coleção do item e mantenha objetos de comparação separados.
- Construa a silhueta com volumes simples e proporções robustas. Use chanfros discretos onde a luz ajuda a ler a forma. Compare o acabamento pictórico com a árvore, o baú ou as esteiras já aprovadas.
- Use a API de dados para alterações locais. Ao usar operadores, defina modo, objeto ativo e seleção explicitamente. Preserve UVs, hierarquia e pivôs ao agrupar partes. Mantenha componentes móveis separados.
- No Blender, use XY como chão e Z como altura. No Bevy, confira XZ como chão e Y como altura após a conversão glTF. Posicione a raiz no centro da base. Confira limites transformados em coordenadas do mundo, inclusive com modificadores. Consulte as exceções de junção em AGENTS.md.

## Materiais, movimento e prévia

- Localize nós pelo tipo, como BSDF_PRINCIPLED. Configure cor, metalicidade e rugosidade nos inputs do shader. Para detalhes procedurais importantes no GLB, use texturas compatíveis com glTF.
- Defina os pivôs nos eixos mecânicos. Inspecione início, meio, último quadro reproduzido e passagem ao primeiro. Evite repetir a pose de fechamento na reprodução. Para esteiras use as medidas, o sentido e o período de docs/technical/assets.md.
- Use look para comparar silhueta, base, folgas, sombras e alinhamento nas vistas relevantes. Ajuste apenas a peça alvo. Para módulos conectáveis, use instâncias de referência sem modificar os originais. Deixe a vista solicitada aberta.

## Entrega

Salve a fonte em assets/models/blender. Quando o pedido incluir integração, exporte apenas o modelo alvo para o caminho espelhado em assets/models/final, em snake_case. Confira via MCP a cena 0, malhas, materiais, dimensões, orientação e canais de animação esperados do GLB. Exclua objetos auxiliares, duplicatas da prévia e cenas vazias da exportação.

Adaptada de [blender-stylized-game-assets](https://github.com/bbroeking/broeking-skills/tree/4ddad997c914f6766602e6fca70ef31bc455a84a/skills/blender-stylized-game-assets). Licença MIT em LICENSE.

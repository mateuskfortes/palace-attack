# Instruções do projeto

## Contexto

Este repositório será um jogo 3D em primeira pessoa, feito com Bevy e Rust. A jogabilidade combina produção e logística de fábrica com defesa contra ondas de inimigos.

Direção estética: combinar 3D pictórico, com referências painterly e impressionistas, Cozy Fantasy e aparência de diorama/miniatura.

O menu inicial e Configurações usam a [paleta Rosé Pine Dawn](docs/design/paleta-menu.md).

Plataformas-alvo: a versão inicial será para Linux, o suporte a Windows virá em breve e Android é uma meta futura. Evite acoplar a lógica do jogo a um sistema operacional; isole adaptações específicas de plataforma quando forem necessárias.

O desenvolvimento inicial será singleplayer, com multiplayer planejado para o futuro. Para facilitar essa evolução, mantenha as regras da simulação separadas da entrada local e da apresentação; não presuma que existe apenas um jogador. Não adicione infraestrutura de rede até o multiplayer entrar no escopo de implementação.

## Agente de modelagem 3D

Sempre que o pedido envolver criar ou ajustar um modelo 3D, animar, preparar uma prévia ou exportar um asset pelo Blender, o agente principal deve iniciar ou reutilizar o subagente de projeto [blender_modeler](.codex/agents/blender_modeler.toml) e delegar a etapa de Blender a ele. Faça isso automaticamente pelo conteúdo do pedido, mesmo quando o usuário não mencionar o agente, o Blender ou o MCP. Passe a worktree, a referência, o item, o footprint e a etapa solicitada, conforme disponíveis.

O `blender_modeler` executa a etapa diretamente via MCP. Mantenha um único operador por sessão do Blender e aguarde a entrega da etapa antes de integrar o asset em Rust, quando solicitado. Se a sessão não disponibilizar o subagente, informe o bloqueio.

O agente lê [concept-to-blender-plan](.agents/skills/concept-to-blender-plan/SKILL.md) ao planejar peças ou comparar referências e [blender-stylized-game-assets](.agents/skills/blender-stylized-game-assets/SKILL.md) para modelagem, animação, prévia e exportação. Consulte o [guia de uso](docs/technical/assets.md#agente-de-modelagem-no-blender).

## Organização do projeto

- `src/gameplay/` guarda as regras do jogador, do mundo, da construção, da fábrica e do combate. `src/screens/` organiza as telas e `src/ui/` reúne os componentes de interface.
- `assets/` guarda os recursos do jogo por tipo. As fontes `.blend` ficam em `assets/models/blender/` e os exports `.glb` em `assets/models/final/`, com subpastas espelhadas.
- `docs/design/` guarda a direção visual. `docs/technical/` reúne guias técnicos e `docs/ai/changes/` guarda registros de mudanças.
- `tests/` é o local para testes de integração. Testes unitários ficam perto dos módulos que exercitam.
- `.codex/agents/` guarda os agentes do projeto e `.agents/skills/` guarda as skills locais.

Crie arquivos quando houver código, recursos ou documentação para eles. Para consultar a estrutura atual do repositório, use `rg --files`. Inclua `--hidden` para pesquisar nas pastas de configuração.

## Decisões e dúvidas

- Consulte o usuário antes de tomar decisões em aberto que alterem a jogabilidade, o escopo ou a arquitetura. Pare o trabalho relacionado ao identificar um problema de escalabilidade e consulte o usuário antes de prosseguir. Resolva dúvidas de implementação pelo código e pela documentação quando eles já definirem a resposta.

## Arquitetura e código

- `main.rs` monta e executa o `App`; `app.rs` configura a aplicação; `game.rs` registra as funcionalidades do jogo.
- Organize o código por funcionalidade. Cada módulo principal (`factory.rs`, `combat.rs`, `player.rs` e outros) registra sua própria lógica no Bevy e pode declarar submódulos na pasta de mesmo nome.
- Se uma funcionalidade não se encaixar naturalmente nos módulos existentes, crie um novo módulo no nível apropriado em vez de forçá-la em outro.
- Prefira a convenção Rust `feature.rs` com submódulos em `feature/`; não use `mod.rs`.
- Agrupe sistemas relacionados à mesma mecânica. Separe componentes, recursos ou sistemas em arquivos próprios quando isso melhorar a navegação, sem criar arquivos genéricos por obrigação.
- Organize a fábrica por mecânica, não por item individual. `factory/items.rs` define identidade, pilhas e definições compartilhadas; `factory/items/catalog.rs` consulta o catálogo de itens. Inventários ficam em `inventory.rs`; armazenamento e baús em `storage/`; transporte, esteiras, conectores e transferências em `logistics/`. Receitas e máquinas ficam nos módulos próprios de produção.
- Mantenha módulos privados por padrão e exponha apenas o necessário entre funcionalidades.
- Comece com um pacote Cargo. Só introduza um workspace ou crates separados quando houver uma fronteira concreta de compilação ou dependência.
- Não adicione dependências, formatos de dados ou infraestrutura de build sem uma necessidade definida pelo jogo.

## Construção e simulação

- Use o módulo `building/` e o índice da grade para validar colocação e demolição. Declare em `Footprint` as células ocupadas e os pontos que precisam de apoio. A simulação valida a mira do jogador que emitiu o comando.
- Mantenha as regras de construção e a topologia das esteiras independentes dos modelos e da renderização.
- Registre superfícies fixas adicionais com `WalkableSurface` para que participem do índice espacial usado pelo movimento.
- Consulte [grade, terreno e apoio](docs/technical/mecanicas.md#grade-terreno-e-apoio) e [colocação e esteiras](docs/technical/mecanicas.md#colocação-e-esteiras).

## Controles e interface

- `screens/settings.rs` compõe as abas de configuração; implemente cada categoria em `screens/settings/<categoria>.rs` e mantenha seus valores de runtime fora da apresentação.
- Ofereça no controle Xbox todas as ações de construção disponíveis no teclado e mostre os atalhos na interface.
- Leia o controle por `ActiveGamepad` e respeite o foco da janela. Mantenha os atalhos e transições na entrada local e na UI. Envie comandos por entidade à simulação.
- Mantenha a seleção comum de ferramentas em `screens/in_game/build_controls.rs` e o comportamento de cada ferramenta em `screens/in_game/build_controls/<ferramenta>.rs`. Cada módulo cuida do próprio estado, atalhos específicos, apresentação e envio de comandos para a simulação. Guarde a ferramenta ativa e os estados por jogador.
- Consulte [atalhos e telas](docs/technical/mecanicas.md#atalhos-e-telas) e [inventário](docs/technical/mecanicas.md#inventário-e-itens-de-depuração).

## Assets

- Mantenha o primeiro nível de `assets/` organizado por tipo (`models`, `textures`, `ui`, `audio`, `materials`, `scenes` e `data`). Separe cada tipo por domínio e categoria, incluindo os dados em `assets/data/`, para que uma única pasta não acumule milhares de arquivos.
- Para modelos, guarde fontes editáveis em `assets/models/blender/` e exports do jogo em `assets/models/final/`. Espelhe os subdiretórios de domínio/categoria/item nos dois lados. Por exemplo, use `models/blender/storage/chests/wooden_chest/wooden_chest.blend` e `models/final/storage/chests/wooden_chest/wooden_chest.glb`.
- Crie uma pasta por item quando houver arquivos relacionados — como fonte Blender, export, texturas próprias, variantes ou referências. Para um asset que consiste em um único arquivo, uma pasta exclusiva é opcional; mantenha-o na categoria adequada.
- Organize UI por uso: telas em `assets/ui/screens/<screen>/`, ícones em categorias como `assets/ui/icons/factory/` e `assets/ui/icons/items/`, e elementos compartilhados em pastas próprias. Não crie uma subpasta por ícone simples sem arquivos associados.
- Use nomes e IDs semânticos em `snake_case`, estáveis e sem sufixos de revisão como `v2`; use variantes no nome apenas quando forem itens distintos no jogo. O Bevy carrega exports com caminhos relativos a `assets/`; não carregue arquivos-fonte `.blend` em runtime.
- Modelos colocados em uma célula devem manter a geometria visual dentro dos limites XZ do footprint, exceto os detalhes da junção entre esteiras alinhadas. A engrenagem e o apoio da junção devem ficar centrados na borda compartilhada e podem cruzar visualmente para a célula vizinha; o footprint lógico continua ocupando uma célula e só um segmento fornece cada junção.
- Aqueça os modelos de construção em lotes isolados antes da partida. Consulte [organização dos modelos](docs/technical/assets.md) e [aquecimento](docs/technical/mecanicas.md#aquecimento-de-modelos).

## Testes, versão e registros

- Teste regras determinísticas de fábrica e combate sem depender da renderização. Coloque testes de integração em `tests/` e testes menores junto do módulo correspondente.
- Siga o versionamento semântico documentado em `docs/technical/versioning.md`; mantenha `Cargo.toml` como única fonte da versão do jogo.
- Registre em `docs/ai/changes/` decisões e mudanças duradouras que ajudem agentes futuros, seguindo `docs/ai/README.md`. Faça uma nota por mudança coerente, ligada ao commit quando existir; não duplique cada commit nem use esse registro como estado atual do projeto. Antes de uma tarefa, procure só as notas relevantes ao domínio com `rg`; confirme os fatos no código e na documentação atual.

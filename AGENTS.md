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

## Organização aprovada

Use esta estrutura como referência ao adicionar código. Crie arquivos quando houver implementação para eles; não adicione arquivos vazios só para preencher a árvore.

```text
Cargo.toml
README.md
AGENTS.md
.cargo/
└── config.toml
.github/
└── workflows/
assets/
├── audio/
├── data/
│   ├── enemies/
│   ├── items/
│   ├── machines/
│   ├── recipes/
│   └── towers/
├── fonts/
│   ├── DejaVuSans.ttf
│   ├── DejaVuSerif.ttf
│   └── COPYRIGHT-DejaVu.txt
├── materials/
├── models/
│   ├── blender/
│   │   ├── cozy_ornamental_tree.blend
│   │   ├── cozy_storage_chest.blend
│   │   └── factory/
│   │       └── logistics/
│   │           ├── collectors/
│   │           │   └── wooden_belt_collector/
│   │           │       └── wooden_belt_collector.blend
│   │           └── belts/
│   │               └── straight_conveyor/
│   │                   ├── conveyor_single.blend
│   │                   └── straight_conveyor.blend
│   └── final/
│       ├── cozy_ornamental_tree.glb
│       ├── cozy_storage_chest.glb
│       └── factory/
│           └── logistics/
│               ├── collectors/
│               │   └── wooden_belt_collector/
│               │       └── wooden_belt_collector.glb
│               └── belts/
│                   └── straight_conveyor/
│                       ├── conveyor_single.glb
│                       ├── conveyor_start.glb
│                       ├── conveyor_middle.glb
│                       └── conveyor_end.glb
├── scenes/
├── textures/
└── ui/
    └── menu-workshop.png
docs/
├── ai/
│   ├── README.md
│   └── changes/
│       └── 2026/
│           └── 12/
│               ├── ce05771-grid-build-models.md
│               ├── c9a08f3-wood-nine-slot-inventory.md
│               └── c9a08f3-chest-inventory-transfer.md
├── design/
│   ├── paleta-menu.md
│   └── paleta-menu.png
├── technical/
│   ├── assets.md
│   └── versioning.md
src/
├── main.rs
├── app.rs
├── controls.rs
├── game.rs
├── asset_tracking.rs
├── audio.rs
├── dev_tools.rs
├── screens.rs
├── screens/
│   ├── controller_navigation.rs
│   ├── loading.rs
│   ├── main_menu.rs
│   ├── menu_button.rs
│   ├── menu_layout.rs
│   ├── palette.rs
│   ├── settings.rs
│   ├── settings/
│   │   ├── controls.rs
│   │   ├── layout.rs
│   │   └── navigation.rs
│   ├── in_game.rs
│   ├── in_game_overlay.rs
│   ├── in_game/
│   │   ├── build_controls.rs
│   │   ├── building_models.rs
│   │   └── conveyor_animation.rs
│   ├── loading.rs
│   └── loading/
│       └── stage.rs
├── ui.rs
├── ui/
│   ├── hud.rs
│   ├── build_menu.rs
│   ├── inventory.rs
│   ├── inventory/
│   │   ├── layout.rs
│   │   └── navigation.rs
│   └── notifications.rs
├── gameplay.rs
└── gameplay/
    ├── collision.rs
    ├── player.rs
    ├── player/
    │   ├── input.rs
    │   ├── input_tests.rs
    │   ├── movement.rs
    │   ├── movement_tests.rs
    │   ├── camera.rs
    │   ├── debug_inventory.rs
    │   ├── tools.rs
    │   └── interaction.rs
    ├── world.rs
    ├── world_tests.rs
    ├── world/
    │   ├── chunks.rs
    │   ├── chunks_tests.rs
    │   ├── grid.rs
    │   ├── grid/
    │   │   └── raycast.rs
    │   ├── grid_tests.rs
    │   ├── grid_debug.rs
    │   ├── terrain.rs
    │   ├── walkable_index.rs
    │   └── spawning.rs
    ├── building.rs
    ├── building/
    │   ├── placement.rs
    │   ├── construction.rs
    │   └── validation.rs
    ├── factory.rs
    ├── factory/
    │   ├── items.rs
    │   ├── items/
    │   │   └── catalog.rs
    │   ├── inventory.rs
    │   ├── storage.rs
    │   ├── storage/
    │   │   └── chest.rs
    │   ├── recipes.rs
    │   ├── production.rs
    │   ├── logistics.rs
    │   └── logistics/
    │       ├── belts.rs
    │       ├── connectors.rs
    │       └── transfer.rs
    ├── combat.rs
    └── combat/
        ├── towers.rs
        ├── enemies.rs
        ├── waves.rs
        ├── targeting.rs
        └── projectiles.rs
tests/
├── factory_simulation.rs
└── combat_simulation.rs
```

## Convenções de código

- Em caso de qualquer dúvida ou problema de escalabilidade, pare o trabalho relacionado e consulte o usuário antes de prosseguir.
- `main.rs` monta e executa o `App`; `app.rs` configura a aplicação; `game.rs` registra as funcionalidades do jogo.
- Organize o código por funcionalidade. Cada módulo principal (`factory.rs`, `combat.rs`, `player.rs` e outros) registra sua própria lógica no Bevy e pode declarar submódulos na pasta de mesmo nome.
- Se uma funcionalidade não se encaixar naturalmente nos módulos existentes, crie um novo módulo no nível apropriado em vez de forçá-la em outro; atualize esta estrutura quando isso acontecer.
- Prefira a convenção Rust `feature.rs` com submódulos em `feature/`; não use `mod.rs`.
- Agrupe sistemas relacionados à mesma mecânica. Separe componentes, recursos ou sistemas em arquivos próprios quando isso melhorar a navegação, sem criar arquivos genéricos por obrigação.
- `screens/settings.rs` compõe as abas de configuração; implemente cada categoria em `screens/settings/<categoria>.rs` e mantenha seus valores de runtime fora da apresentação.
- Organize a fábrica por mecânica, não por item individual. `factory/items.rs` define identidade, pilhas e definições compartilhadas; `factory/items/catalog.rs` consulta o catálogo de itens. Inventários ficam em `inventory.rs`; armazenamento e baús em `storage/`; transporte, esteiras, conectores e transferências em `logistics/`. Receitas e máquinas ficam nos módulos próprios de produção.
- O inventário do jogador tem 9 slots e o baú tem 27. Ambos usam o componente `Inventory`; cada slot comporta uma pilha de um tipo de item e o limite vem do catálogo. A UI solicita transferências por `TransferStack`. O sistema em `gameplay/factory/logistics/transfer.rs` confere se o pedido envolve o inventário do jogador indicado e o baú que ele abriu e ainda alcança pela mira. A transferência usa as regras de pilha de `gameplay/factory/inventory.rs`.
- Construções da fábrica usam as regras compartilhadas de colocação e validação em `building/`. Módulos de armazenamento e logística definem o comportamento específico do baú, da esteira e do conector, sem duplicar o índice da grade. A interface solicita colocação e demolição com `PlaceBuilding` e `RemoveBuilding`. A simulação calcula o alvo a partir da posição e da mira do jogador indicado no comando em `gameplay/building/construction.rs`. A colocação e a topologia funcionam sem recursos visuais. `screens/in_game/building_models.rs` observa o tipo da construção e a topologia da esteira para anexar os modelos. Esteiras retas na mesma direção usam `conveyor_single`, `conveyor_start`, `conveyor_middle` e `conveyor_end` conforme as células vizinhas imediatas. Quando uma única entrada perpendicular chega à saída de uma esteira, o tile receptor vira uma curva automática de 90°; cruzamentos ou entradas ambíguas não formam curva. A curva escolhe a mão pelo fluxo e usa o GLB com saída arredondada quando não há uma próxima esteira conectada. A borracha cabe no footprint; o conjunto visual da junção fica centrado na borda e pode atravessá-la. A animação toca todos os clipes daquele GLB.
- Mantenha módulos privados por padrão e exponha apenas o necessário entre funcionalidades.
- Agrupe assets por tipo e dados de jogo por domínio em `assets/data/`.
- Mantenha o primeiro nível de `assets/` organizado por tipo (`models`, `textures`, `ui`, `audio`, `materials`, `scenes` e `data`). Dentro de cada tipo, organize por domínio e categoria para que pastas únicas não acumulem milhares de arquivos.
- Para modelos, guarde fontes editáveis em `assets/models/blender/` e exports do jogo em `assets/models/final/`. Espelhe os subdiretórios de domínio/categoria/item nos dois lados. Por exemplo, use `models/blender/storage/chests/wooden_chest/wooden_chest.blend` e `models/final/storage/chests/wooden_chest/wooden_chest.glb`.
- Crie uma pasta por item quando houver arquivos relacionados — como fonte Blender, export, texturas próprias, variantes ou referências. Para um asset que consiste em um único arquivo, uma pasta exclusiva é opcional; mantenha-o na categoria adequada.
- Organize UI por uso: telas em `assets/ui/screens/<screen>/`, ícones em categorias como `assets/ui/icons/factory/` e `assets/ui/icons/items/`, e elementos compartilhados em pastas próprias. Não crie uma subpasta por ícone simples sem arquivos associados.
- Use nomes e IDs semânticos em `snake_case`, estáveis e sem sufixos de revisão como `v2`; use variantes no nome apenas quando forem itens distintos no jogo. O Bevy carrega exports com caminhos relativos a `assets/`; não carregue arquivos-fonte `.blend` em runtime.
- Siga o versionamento semântico documentado em `docs/technical/versioning.md`; mantenha `Cargo.toml` como única fonte da versão do jogo.
- Registre em `docs/ai/changes/` decisões e mudanças duradouras que ajudem agentes futuros, seguindo `docs/ai/README.md`. Faça uma nota por mudança coerente, ligada ao commit quando existir; não duplique cada commit nem use esse registro como estado atual do projeto. Antes de uma tarefa, procure só as notas relevantes ao domínio com `rg`; confirme os fatos no código e na documentação atual.
- Registre as células 3D exatas que cada construção ocupa em `Footprint`, incluindo vazios. As células são cubos de 1 m. O footprint gira em quartos de volta no eixo Y; a origem é o canto mínimo do volume após a rotação e o pivô do modelo fica no centro da face inferior. A grade mede 32 × 32 × 256 células, com Y de 0 a 255. Cada chunk cobre 16 × 16 células XZ em toda a altura; o índice aloca apenas as camadas Y ocupadas de cada chunk e libera uma camada quando sua última célula é desocupada. O chão e superfícies fixas ficam fora do índice de construções.
- Modelos colocados em uma célula devem manter a geometria visual dentro dos limites XZ do footprint, exceto os detalhes da junção entre esteiras alinhadas. A engrenagem e o apoio da junção devem ficar centrados na borda compartilhada e podem cruzar visualmente para a célula vizinha; o footprint lógico continua ocupando uma célula e só um segmento fornece cada junção.
- A colocação mira a face de uma construção ou a superfície do terreno e encaixa o volume na grade. A mira de construção alcança 8 m. Perto da horizontal, se a mira não atingir uma construção diretamente, procure a face superior mais alta abaixo do ponto final do raio. Mire para baixo para construir no piso. A mira da esteira usa a altura visível do modelo, enquanto a ocupação e o apoio usam células inteiras. F3 mostra a fatia Y apontada pela prévia e os volumes ocupados.
- As construções atuais selecionáveis são esteira, baú, coletor e cubo de madeira. O cubo ocupa 1×1×1 célula e usa malha/material do Bevy, sem arquivo de modelo.
- O cenário registra seu perímetro de colisão em `gameplay/collision.rs`. A movimentação usa o raio horizontal do jogador para deslizar nas bordas.
- Cada construção define os pontos inferiores que precisam de apoio e se pode apoiar construções. Por enquanto, esteira, coletor e baú exigem apoio; todas as células inferiores do baú precisam de apoio. O cubo de madeira ocupa 1×1×1 m e apoia construções pela célula acima; as demais construções não apoiam outras. O terreno apoia construções em células planas na altura exata da base. A malha, a caminhada e a mira usam as mesmas amostras de altura de 1 m, compartilhadas entre os chunks. Superfícies fixas adicionais podem usar `WalkableSurface`; construções não são caminháveis nesta etapa.
- Registre as superfícies fixas adicionais com `WalkableSurface`. O índice em `gameplay/world/walkable_index.rs` registra cada superfície nos chunks XZ que sua projeção cobre dentro da grade, atualiza os registros quando a superfície ou seu `GlobalTransform` muda e os remove quando a superfície sai. O movimento consulta os candidatos no chunk dos pés e usa `height_at` para conferir a altura. O terreno principal usa sua consulta direta.
- Use o controle ativo de `controls.rs` para ler botões e analógicos na partida e nos menus. Só leia comandos do controle quando a janela principal tiver foco. Mantenha a seleção enquanto o dispositivo estiver conectado e escolha outro disponível na desconexão. Cada tela decide quais ações estão disponíveis no seu contexto e quando capturar ou liberar o cursor. A configuração do cursor da janela principal fica em `controls.rs`.
- Toda ação de construção disponível por teclado também deve ser acessível no controle Xbox. Na tela de jogo, Q seleciona construção e E seleciona demolição. LB/RB percorrem as ferramentas. Clique esquerdo, C ou RT usam a ferramenta ativa. A rodinha e o D-pad esquerdo/direito percorrem a mesma lista de peças exibida na barra. R ou B gira a peça. Exiba os atalhos na interface. A barra envia `PlaceBuilding` ou `RemoveBuilding`; a simulação mantém a construção gratuita por enquanto. A demolição exige mira direta, impede a remoção de baús com itens ou de peças que fornecem apoio obrigatório a outra construção e atualiza as junções das esteiras vizinhas.
- Aqueça os modelos de construção em `Screen::Loading`, antes de gerar a partida. Use os handles já registrados em `BuildingModels` e processe lotes limitados em uma câmera com textura e camada de renderização próprias. A cena temporária usa apenas componentes visuais e não registra entidades na grade. Separe os modelos e enquadre a câmera usando os limites das malhas transformadas de cada lote. Mantenha as opções de renderização compatíveis com as da câmera de jogo.
- Os itens iniciais de teste ficam em `gameplay/player/debug_inventory.rs` e são aplicados apenas quando `debug_assertions` está ativo. No perfil release padrão, o jogador começa com o inventário vazio.
- O inventário abre com I ou Y e fecha com I, Y ou B. D-pad e setas navegam por linha e coluna. Na troca com um baú, esquerda e direita atravessam para o painel vizinho na borda da grade.
- Mantenha os atalhos e as transições de tela na entrada local e na UI. Os módulos de simulação recebem comandos por entidade e aplicam as regras de jogo sem consultar teclado, controle, sessão local ou estado de tela. `screens/in_game_overlay.rs` decide as transições entre jogo, inventário, baú e Configurações. O atalho de Configurações tem prioridade sobre os atalhos de inventário e baú no mesmo quadro. Para baús, o módulo envia `ChestInteraction`. O armazenamento verifica alcance e mira, registra ou encerra `OpenChest` no jogador, e a UI acompanha esse acesso.
- Mire para um baú próximo e use F ou X para abrir e fechar. Clique ou Enter/A transfere a pilha selecionada; pilhas que não couberem ficam parcialmente no inventário de origem.
- Teste regras determinísticas de fábrica e combate sem depender da renderização. Coloque testes de integração em `tests/` e testes menores junto do módulo correspondente.
- Comece com um pacote Cargo. Só introduza um workspace ou crates separados quando houver uma fronteira concreta de compilação ou dependência.
- Não adicione dependências, formatos de dados ou infraestrutura de build sem uma necessidade definida pelo jogo.

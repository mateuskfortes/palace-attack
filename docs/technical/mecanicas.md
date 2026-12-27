# Mecânicas e implementação

Consulte este guia para os valores, controles e fluxos atuais do jogo. As regras para alterações estão no [AGENTS.md](../../AGENTS.md).

## Grade, terreno e apoio

- Registre as células 3D exatas que cada construção ocupa em `Footprint`, incluindo vazios. As células são cubos de 1 m. O footprint gira em quartos de volta no eixo Y; a origem é o canto mínimo do volume após a rotação e o pivô do modelo fica no centro da face inferior. A grade mede 32 × 32 × 256 células, com Y de 0 a 255. Cada chunk cobre 16 × 16 células XZ em toda a altura; o índice aloca apenas as camadas Y ocupadas de cada chunk e libera uma camada quando sua última célula é desocupada. O chão e superfícies fixas ficam fora do índice de construções.
- As construções atuais selecionáveis são esteira, baú, coletor, cubo de madeira e funil. O cubo ocupa 1×1×1 célula e usa malha/material do Bevy, sem arquivo de modelo. O funil também ocupa 1×1×1 célula.
- O cenário registra seu perímetro de colisão em `gameplay/collision.rs`. A movimentação usa o raio horizontal do jogador para deslizar nas bordas.
- Cada construção define os pontos inferiores que precisam de apoio e se pode apoiar construções. O baú exige apoio nas quatro células inferiores. O funil exige apoio em sua célula inferior. Cada tipo pode apoiar qualquer construção, uma lista de tipos ou nenhuma. Cubos de madeira e funis apoiam qualquer tipo, esteiras e baús apoiam apenas funis, e coletores não apoiam outras peças. A prévia e a colocação consultam a mesma regra. A demolição protege o apoio já usado por outra construção. O terreno apoia construções em células planas na altura exata da base. A malha, a caminhada e a mira usam as mesmas amostras de altura de 1 m, compartilhadas entre os chunks. Superfícies fixas adicionais podem usar `WalkableSurface`; construções não são caminháveis nesta etapa.
- Registre as superfícies fixas adicionais com `WalkableSurface`. O índice em `gameplay/world/walkable_index.rs` registra cada superfície nos chunks XZ que sua projeção cobre dentro da grade, atualiza os registros quando a superfície ou seu `GlobalTransform` muda e os remove quando a superfície sai. O movimento consulta os candidatos no chunk dos pés e usa `height_at` para conferir a altura. O terreno principal usa sua consulta direta.

## Edição de terreno

- Selecione Terreno com T, pela barra ou percorrendo as ferramentas com LB/RB. R ou B alterna entre Abaixar e Elevar. Clique esquerdo, C ou RT aplica uma edição na célula de 1 × 1 m atingida diretamente pela mira, a até 8 m.
- A prévia mostra o próximo Y inteiro na direção escolhida e indica bloqueios. Mirar em Y=2,6 abaixa a célula para Y=2 ou eleva para Y=3. Mirar em um inteiro avança um nível. Os limites são Y=0 e Y=255. Os quatro cantos recebem a nova altura, e células vizinhas podem virar rampas por compartilharem cantos.
- A simulação recalcula a mira da entidade que enviou `EditTerrain` e usa a mesma validação da prévia. Bloqueia a edição ao invadir uma construção, remover apoio ou levantar o terreno acima dos pés de um jogador. Atualiza só os chunks dependentes das amostras alteradas, incluindo as bordas que leem essas amostras para calcular as normais. A árvore e as marcas do perímetro acompanham o solo. Uma nova partida gera novamente o relevo inicial.

## Colocação e esteiras

- Construções da fábrica usam as regras compartilhadas de colocação e validação em `building/`. Módulos de armazenamento e logística definem o comportamento específico do baú, das esteiras e dos funis, sem duplicar o índice da grade. A interface solicita colocação e demolição com `PlaceBuilding` e `RemoveBuilding`. A simulação calcula o alvo a partir da posição e da mira do jogador indicado no comando em `gameplay/building/construction.rs`. A colocação e a topologia funcionam sem recursos visuais. `screens/in_game/building_models.rs` observa o tipo da construção e as topologias da esteira e dos funis para anexar os modelos. Esteiras retas na mesma direção usam `conveyor_single`, `conveyor_start`, `conveyor_middle` e `conveyor_end` conforme as células vizinhas imediatas. Quando uma única entrada perpendicular chega à saída de uma esteira, o tile receptor vira uma curva automática de 90°; cruzamentos ou entradas ambíguas não formam curva. A curva escolhe a mão pelo fluxo e usa o GLB com saída arredondada quando não há uma próxima esteira conectada. Funis empilhados escolhem as variantes `top`, `middle` e `bottom` pela ocupação das células verticais adjacentes; uma peça sem vizinhos usa `solo`. A borracha cabe no footprint; o conjunto visual da junção fica centrado na borda e pode atravessá-la. A animação toca todos os clipes daquele GLB.
- A colocação usa o raio direto da mira, com alcance de 8 m, para atingir a face de uma construção ou a superfície do terreno. Mire para baixo para construir no piso. A mira da esteira usa a altura visível do modelo, enquanto a ocupação e o apoio usam células inteiras. F3 mostra a fatia Y apontada pela prévia e os volumes ocupados.
- A prévia de construção acompanha a mira a cada quadro. A simulação recalcula a mira no clique e só coloca a peça quando a posição e a rotação conferem com a prévia enviada.
- Consulte [assets.md](assets.md) para os modelos, encaixes e animações das esteiras.

## Atalhos e telas

- Use o controle ativo de `controls.rs` para ler botões e analógicos na partida e nos menus. Só leia comandos do controle quando a janela principal tiver foco. Mantenha a seleção enquanto o dispositivo estiver conectado e escolha outro disponível na desconexão. Cada tela decide quais ações estão disponíveis no seu contexto e quando capturar ou liberar o cursor. A configuração do cursor da janela principal fica em `controls.rs`.
- Toda ação de construção disponível por teclado também deve ser acessível no controle Xbox. Na tela de jogo, Q seleciona construção, V seleciona Mão vazia e T seleciona terreno. Mão vazia não executa ações. Construção e demolição usam a mesma ferramenta: clique esquerdo, C ou LT constrói; clique direito, E ou RT demole. LB/RB percorrem as ferramentas. A rodinha e o D-pad esquerdo/direito percorrem a mesma lista de peças exibida na barra. R ou B gira a peça. Exiba os atalhos na interface. A seleção comum de ferramenta fica em `screens/in_game/build_controls.rs`; cada ferramenta tem módulo próprio em `screens/in_game/build_controls/`, mantém seu estado, atalhos específicos, uso e prévia. Esses módulos enviam `PlaceBuilding` ou `RemoveBuilding` à simulação. A construção continua gratuita por enquanto. A demolição exige mira direta, impede a remoção de baús com itens ou de peças que fornecem apoio obrigatório a outra construção e atualiza as junções das esteiras vizinhas.
- Durante a partida, o canto superior esquerdo mostra os atalhos gerais. O direito mostra as ações da ferramenta ativa e indica quando a mira alcança um baú. Os atalhos acompanham o último dispositivo usado. A barra inferior indica a ferramenta e a peça selecionadas, e os avisos de construção e terreno aparecem sob a mira.
- Em Configurações, os atalhos ficam no canto superior direito do painel. LB/RB ou Page Up/Page Down alternam as abas. O direcional e as setas continuam navegando pelas opções da aba ativa.
- O inventário abre com I ou Y e fecha com I, Y ou B. D-pad e setas navegam por linha e coluna. Na troca com um baú, esquerda e direita atravessam para o painel vizinho na borda da grade.
- Mantenha os atalhos e as transições de tela na entrada local e na UI. Os módulos de simulação recebem comandos por entidade e aplicam as regras de jogo sem consultar teclado, controle, sessão local ou estado de tela. `screens/in_game_overlay.rs` decide as transições entre jogo, inventário, baú e Configurações. O atalho de Configurações tem prioridade sobre os atalhos de inventário e baú no mesmo quadro. Para baús, o módulo envia `ChestInteraction`. O armazenamento verifica alcance e mira, registra ou encerra `OpenChest` no jogador, e a UI acompanha esse acesso.
- Mire para um baú próximo e use F ou X para abrir e fechar. Clique ou Enter/A transfere a pilha selecionada; pilhas que não couberem ficam parcialmente no inventário de origem.

## Transporte de itens

- O baú só troca itens com esteiras através de um coletor alinhado entre os dois: o baú entrega uma unidade à esteira, e uma esteira que aponta de volta ao coletor deposita uma unidade no baú quando há espaço. O coletor não guarda itens nem adiciona espera. Em `gameplay/factory/logistics/flow.rs`, `CHEST_OUTPUT_INTERVAL` define 500 ms entre liberações de cada saída do baú e `BELT_CELL_SECONDS` define 1 s para percorrer uma célula de esteira.
- A simulação de logística em `FixedUpdate` usa a entrada e a saída da esteira, inclusive nas curvas. Cargas aguardam na ponta quando a saída não tem destino compatível, a próxima esteira está cheia ou o baú não tem espaço. A demolição protege esteiras e funis carregados.
- O coletor usa o eixo Z local do modelo para alinhar a abertura com a rota na grade. Coletores alinhados deixam o item passar no mesmo passo quando o destino tem espaço. Cada funil guarda uma unidade, aceita fluxo vindo de esteira ou funil acima e entrega para a célula abaixo quando ela pode receber.
- A apresentação lê o progresso da carga e move uma malha compartilhada sobre a esteira. O inventário continua sendo a fonte da quantidade armazenada.

## Inventário e itens de depuração

- O inventário do jogador tem 9 slots e o baú tem 27. Ambos usam o componente `Inventory`; cada slot comporta uma pilha de um tipo de item e o limite vem do catálogo. A UI solicita transferências por `TransferStack`. O sistema em `gameplay/factory/logistics/transfer.rs` confere se o pedido envolve o inventário do jogador indicado e o baú que ele abriu e ainda alcança pela mira. A transferência usa as regras de pilha de `gameplay/factory/inventory.rs`.
- Os itens iniciais de teste ficam em `gameplay/player/debug_inventory.rs` e são aplicados apenas quando `debug_assertions` está ativo. No perfil release padrão, o jogador começa com o inventário vazio.

## Aquecimento de modelos

- A fila de aquecimento termina quando todos os lotes são processados. Um lote com 6 segundos sem progresso é pulado e registrado no log. O tempo total depende dos lotes da partida.

- Aqueça os modelos de construção em `Screen::Loading`, antes de gerar a partida. Use os handles já registrados em `BuildingModels` e processe lotes limitados em uma câmera com textura e camada de renderização próprias. A cena temporária usa apenas componentes visuais e não registra entidades na grade. Separe os modelos e enquadre a câmera usando os limites das malhas transformadas de cada lote. Mantenha as opções de renderização compatíveis com as da câmera de jogo.

## Logs em desenvolvimento

`cargo run` mostra os logs do jogo em tempo real no terminal, incluindo o nível `TRACE` dos módulos de `palace_attack`. Os registros incluem transições de tela e pausa, entrada e movimento, prévia e comandos de construção, aquecimento e modelos, inventários e decisões da logística. O transporte registra a célula, a entidade, o progresso de cada item, o caminho pelo coletor e o motivo de bloqueios.

Para guardar uma sessão em arquivo e acompanhá-la ao mesmo tempo, use `NO_COLOR=1 cargo run 2>&1 | tee /tmp/palace-attack-dev.log`. Se `RUST_LOG` já estiver definido no ambiente, ele substitui o filtro padrão do Bevy. Use `RUST_LOG=info,palace_attack::gameplay::factory::logistics=trace cargo run` para acompanhar especificamente a logística em detalhe.

Os logs por quadro e por passo de simulação geram bastante saída em partidas longas. O perfil release usa o filtro padrão do Bevy.

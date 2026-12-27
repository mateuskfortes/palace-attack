# Organização dos modelos 3D

Modelos 3D ficam em `assets/models/`, separados pelo formato e pela função do arquivo:

- `assets/models/blender/`: arquivos-fonte `.blend`, para editar no Blender.
- `assets/models/final/`: arquivos exportados que o jogo carrega, como `.glb`.

Use nomes descritivos em `snake_case` e mantenha as fontes e exportações do mesmo item na mesma hierarquia de domínio/categoria. Uma fonte Blender pode gerar vários exports quando o item tem variantes visuais; documente a relação entre eles.

O Bevy carrega os arquivos finais com caminhos relativos à pasta `assets/`. A árvore usa `models/final/cozy_ornamental_tree.glb`, a esteira usa os segmentos descritos abaixo e o baú usa `models/final/cozy_storage_chest.glb` em `AssetServer`. Os arquivos `.blend` são fontes editáveis e não são carregados pelo jogo.

Ao editar um modelo, abra a fonte em `blender/` e exporte novamente para `final/`. Se o nome ou a pasta do arquivo final mudar, atualize também os caminhos de carregamento no código Rust.

## Variantes da esteira reta

O modelo isolado usa `assets/models/blender/factory/logistics/belts/straight_conveyor/conveyor_single.blend` e `conveyor_single.glb`, com as duas pontas arredondadas. Os segmentos conectáveis são editados em `straight_conveyor.blend` e exportados como `conveyor_start.glb`, `conveyor_middle.glb` e `conveyor_end.glb` na mesma pasta final.

As pontas livres do início e do fim têm borracha arredondada, dois pés e duas engrenagens. Os pés das variantes conectáveis não têm rebites dourados expostos. A borracha termina no limite da célula nas junções. O início e o meio carregam na saída o conjunto de rolo, engrenagem e apoio, centralizado na borda entre as células; o conjunto cruza visualmente para a célula seguinte.

Todos os exports mantêm 1,0 m de largura na grade; as raízes de início, meio e fim compartilham o mesmo centro transversal, e suas correias móveis têm 0,6351 m de largura. O modelo isolado mede 0,9958 m de comprimento; o fim, 0,9864 m; início e meio medem 1,0972 m e 1,1108 m porque incluem a engrenagem centralizada na junção, que cruza cerca de 11 cm para dentro da célula seguinte. Essa saliência é visual; a ocupação lógica continua 1 × 1 célula. O `.blend` conectável mantém as variantes lado a lado; ao exportar, zere apenas o deslocamento de apresentação em X e preserve o ajuste local que centraliza a largura.

`ConveyorBelt` guarda a direção da esteira na grade e o segmento visual. O sistema de construção consulta apenas as células imediatamente anterior e seguinte: sem predecessora ou sucessora usa `conveyor_single.glb`; sem predecessora e com sucessora usa `conveyor_start.glb`; com ambas usa `conveyor_middle.glb`; e com predecessora sem sucessora usa `conveyor_end.glb`. As curvas automáticas de 90° e a escolha entre saída conectada e livre estão descritas abaixo; cruzamentos ainda não têm variantes.

Cada export tem seus próprios clipes de animação, com ciclo de 48 intervalos de quadro a 24 fps (2 segundos, do frame 1 ao 49). O sistema associa os clipes ao handle do modelo instanciado e toca todos eles: os exports conectáveis separam rotação das engrenagens e movimento das nervuras; o isolado contém ambos no mesmo clipe. As malhas da correia têm UV `BeltFlow_UV`, com U no sentido do transporte e V atravessando a largura; isso permite textura de fluxo por shader, mas a UV não se desloca por conta própria no GLB. O ruído procedural de bump do `.blend` não é exportado pelo glTF; o jogo recebe as cores e os valores de metalicidade/aspereza, sem essa granulação.

As quatro variantes compartilham os materiais de borracha grafite, latão, roletes e madeira da direção visual Cozy Fantasy da esteira curva. As nervuras móveis recebem um tom grafite um pouco mais claro para continuarem visíveis sem perder o contraste com a borracha. A geometria das pontas e das junções permanece específica de cada segmento.

## Esteira curva de 90°

A fonte está em `assets/models/blender/factory/logistics/belts/curved_conveyor_90/curved_conveyor_90.blend`. Ela contém as coleções `MODEL - curved_conveyor_90`, `MODEL - curved_conveyor_90_mirrored` e as duas variantes com saída arredondada. Os exports base são `curved_conveyor_90.glb` e `curved_conveyor_90_mirrored.glb`; `curved_conveyor_90_rounded_output.glb` e `curved_conveyor_90_mirrored_rounded_output.glb` arredondam apenas a saída livre e animam as nervuras descendo essa ponta. Todos ficam em `assets/models/final/factory/logistics/belts/curved_conveyor_90/`. A correia ocupa uma célula de 1 × 1 m e termina em duas faces perpendiculares. As pontas têm 0,6351 m de largura e usam as mesmas alturas da correia reta, 0,397 m no topo e 0,173 m na face inferior do retorno.

O segmento anterior fornece a junção de entrada. A curva fornece o rolo e os dois conjuntos de engrenagem e apoio da saída. As engrenagens opostas ficam alinhadas no mesmo ponto longitudinal, com apoios de dimensões iguais e simétricos através da largura da correia. As barras de latão acompanham as duas bordas da curva.

O clipe `ConveyorLoop` cobre 48 intervalos de quadro a 24 fps. As 39 nervuras circulam pela faixa superior, contornam os roletes nas pontas e retornam por baixo numa malha contínua de borracha. O deslocamento é de 1/17 m a cada 2 segundos, no mesmo passo das esteiras retas. A distância média entre nervuras na curva é 0,05832 m e o ajuste no fechamento do ciclo fica abaixo de 0,6 mm. A correia tem UV `ArcFlow_UV`, com U seguindo o percurso completo e V atravessando a largura. As engrenagens da saída giram com as nervuras. A cena `Prévia | início, curva e fim` no Blender monta os três modelos em células adjacentes. Cada GLB exporta apenas uma mão da curva.

O sistema de construção escolhe a curva base quando uma esteira seguinte aceita a saída; sem conexão válida, usa a variante `rounded_output` correspondente à mão da curva. A entrada mantém o encaixe normal. As quatro variantes são aquecidas antes da partida e cada uma registra seu clipe `ConveyorLoop`.

## Funil de madeira

A fonte editável está em `assets/models/blender/factory/logistics/hoppers/wooden_hopper/wooden_hopper.blend`. Os exports ficam em `assets/models/final/factory/logistics/hoppers/wooden_hopper/`: `hopper_solo.glb` para a peça avulsa, `hopper_top.glb` para o topo da coluna, `hopper_middle.glb` para os módulos internos e `hopper_bottom.glb` para a base. Cada módulo mede 1 × 1 × 1 m. O topo e o meio incluem a junção inferior; o meio também se encaixa com outro meio acima. A base termina a coluna com a saída inferior.

O jogo escolhe a variante pela presença de outro funil na célula imediatamente acima ou abaixo. Assim, uma coluna de quatro usa topo, dois meios e base; adicionar ou remover módulos atualiza apenas os vizinhos verticais. As quatro variantes entram no aquecimento de modelos. A movimentação de itens pelo funil ainda não está implementada.

## Agente de modelagem no Blender

Abra o Codex na raiz desta worktree em uma nova sessão, com o servidor MCP do Blender habilitado e o addon conectado. O agente [blender_modeler](../../.codex/agents/blender_modeler.toml) herda o acesso MCP da sessão principal. O projeto usa o servidor `blender` ou o alias `mcp_for_blender`. O agente confere a conexão e a cena antes de editar.

A sessão principal delega automaticamente a etapa de Blender ao `blender_modeler` quando o pedido envolve modelar, ajustar, animar, preparar uma prévia ou exportar um asset. Você pode pedir a peça diretamente.

> Modele uma caixa de madeira de 1×1 célula com base na imagem anexada. Salve o .blend e deixe a prévia aberta em três quartos.

Para a etapa seguinte, peça a exportação do GLB e a integração no Bevy. O agente principal cuida da integração Rust. Em uma revisão de modelo, identifique o arquivo existente e os detalhes que precisam mudar. Se houver uma cena com trabalho não salvo, preserve-a antes de abrir outra.

### Skills vinculadas

| Skill | Quando o agente usa |
| --- | --- |
| [concept-to-blender-plan](../../.agents/skills/concept-to-blender-plan/SKILL.md) | Traduz referências em proporções, volumes, materiais e pontos de encaixe. |
| [blender-stylized-game-assets](../../.agents/skills/blender-stylized-game-assets/SKILL.md) | Orienta o trabalho via MCP, materiais, pivôs, animação, inspeção visual e exportação para Bevy. |

O agente lê os arquivos diretamente. A ativação implícita das duas skills está desabilitada para evitar que sejam acionadas em tarefas gerais. Também é possível usar `$concept-to-blender-plan` ou `$blender-stylized-game-assets` explicitamente.

As duas skills são adaptações locais em português de [Brian Broeking, revisão 4ddad99](https://github.com/bbroeking/broeking-skills/tree/4ddad997c914f6766602e6fca70ef31bc455a84a/skills). Cada pasta preserva a licença MIT. Ao atualizar, revise as diferenças de eixos, caminhos, exportação glTF e operação da cena aberta. Consulte também a [documentação de subagentes do Codex](https://developers.openai.com/codex/subagents/).

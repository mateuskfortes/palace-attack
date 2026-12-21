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

`ConveyorBelt` guarda a direção da esteira na grade e o segmento visual. O sistema de construção consulta apenas as células imediatamente anterior e seguinte: sem predecessora ou sucessora usa `conveyor_single.glb`; sem predecessora e com sucessora usa `conveyor_start.glb`; com ambas usa `conveyor_middle.glb`; e com predecessora sem sucessora usa `conveyor_end.glb`. Só trechos retos com a mesma direção se conectam nesta etapa; curvas e cruzamentos ainda não têm variantes.

Cada export tem seus próprios clipes de animação. O sistema associa os clipes ao handle do modelo instanciado e toca todos eles: os exports conectáveis separam rotação das engrenagens e movimento da borracha; o isolado contém ambos no mesmo clipe.

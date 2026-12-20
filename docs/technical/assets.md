# Organização dos modelos 3D

Modelos 3D ficam em `assets/models/`, separados pelo formato e pela função do arquivo:

- `assets/models/blender/`: arquivos-fonte `.blend`, para editar no Blender.
- `assets/models/final/`: arquivos exportados que o jogo carrega, como `.glb`.

Use nomes descritivos em `snake_case` e mantenha o mesmo nome-base entre a fonte e a exportação. Por exemplo, `cozy_ornamental_tree.blend` gera `cozy_ornamental_tree.glb`.

O Bevy carrega os arquivos finais com caminhos relativos à pasta `assets/`. A árvore usa `models/final/cozy_ornamental_tree.glb`, a esteira usa `models/final/cozy_conveyor_belt.glb` e o baú usa `models/final/cozy_storage_chest.glb` em `AssetServer`. Os arquivos `.blend` são fontes editáveis e não são carregados pelo jogo.

Ao editar um modelo, abra a fonte em `blender/` e exporte novamente para `final/` com o mesmo nome-base. Se o nome ou a pasta do arquivo final mudar, atualize também os caminhos de carregamento no código Rust.

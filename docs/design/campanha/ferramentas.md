# Ferramentas

Este documento reúne as ações que o jogador seleciona durante a partida. A seleção e os atalhos atuais estão em `src/screens/in_game/build_controls.rs`. Os comportamentos ficam em `src/screens/in_game/build_controls/`. As regras de simulação relacionadas estão no [guia de mecânicas](../../technical/mecanicas.md).

## Ferramentas disponíveis no protótipo

| Ferramenta | Ação atual | Controles de teclado | Controles Xbox |
|---|---|---|---|
| Construção | Escolher uma peça, ajustar sua orientação e solicitar a colocação na mira | Q seleciona, rodinha escolhe a peça, R gira, C ou clique usa | LB/RB percorrem ferramentas, D-pad escolhe a peça, B gira, RT usa |
| Demolição | Solicitar a remoção da construção apontada, sujeita à validação da simulação | E seleciona, C ou clique usa | LB/RB percorrem ferramentas, RT usa |
| Terreno | Escolher a direção de edição e solicitar uma alteração no terreno apontado | T seleciona, C ou clique usa | LB/RB percorrem ferramentas, RT usa |

Os controles compartilhados também permitem percorrer as ferramentas pela ordem Construção, Demolição e Terreno. A interface mostra os atalhos da ferramenta selecionada.

## Decisões de design

Para descrever uma ferramenta planejada, registre a ação que ela oferece, o resultado que o jogador observa, os limites da ação, seus controles e o momento em que fica disponível. Quando ela depender de uma peça fabricada ou de um recurso, ligue a ferramenta a [Itens](itens.md) e [Produção](producao.md).

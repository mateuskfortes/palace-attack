# Design da campanha

O Palace Attack combina fábrica e defesa. A campanha dá ao jogador um motivo para construir a fábrica e usa as ondas de inimigos para mostrar quando a produção, o estoque ou o transporte precisam melhorar.

O ciclo proposto é preparar uma linha de produção, abastecer a defesa, enfrentar uma onda e usar o intervalo para corrigir o que faltou.

## Onde registrar cada decisão

| Documento | Conteúdo |
|---|---|
| [História](historia.md) | Premissa, papel do jogador, conflito e momentos da narrativa |
| [Progressão](progressao.md) | Ordem dos marcos, objetivos, condições de conclusão e desbloqueios |
| [Itens](itens.md) | Função, origem e primeiro uso de cada item |
| [Ferramentas](ferramentas.md) | Ações que o jogador usa para construir e modificar o mundo |
| [Armas](armas.md) | Armas de combate e sua relação com a defesa e a produção |
| [Produção](producao.md) | Receitas, máquinas e fluxo de materiais entre a origem e o destino |

## Como evoluir o plano

- Use **Atual** para comportamentos confirmados no protótipo e **Proposta** para ideias em discussão.
- Ao propor um item, registre qual problema ele resolve. Quando houver um marco associado ao seu primeiro uso, faça a ligação com [Progressão](progressao.md). Registre ingredientes, quantidades e tempos em [Produção](producao.md) quando forem definidos.
- Ao planejar uma ferramenta, registre sua ação, o resultado esperado e quando ela fica disponível em [Ferramentas](ferramentas.md).
- Ao planejar uma arma, registre o alvo, a forma de uso e os recursos envolvidos em [Armas](armas.md). Ligue a fabricação e o abastecimento a [Itens](itens.md) e [Produção](producao.md) quando fizerem parte do design.
- Use esta pasta para decisões de design. As regras implementadas ficam no código e no [guia de mecânicas](../../technical/mecanicas.md). O [catálogo Rust](../../../src/gameplay/factory/items/catalog.rs) define os itens que o jogo usa durante a execução.

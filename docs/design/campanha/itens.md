# Itens

Use este catálogo para explicar a função de cada item no jogo. Quando um item entrar no plano, registre sua categoria, origem, destino e quando aparece na progressão. As quantidades usadas para fabricar itens ficam em [Produção](producao.md).

## Catálogo inicial

| Item | Estado | Categoria | Origem | Uso e disponibilidade |
|---|---|---|---|---|
| Madeira (`wood`) | Atual no inventário | Recurso bruto | Estoque de depuração no protótipo | Transferência entre inventário e baú |

A Madeira é o único item cadastrado no [catálogo Rust atual](../../../src/gameplay/factory/items/catalog.rs). Baú, esteira, coletor e cubo de madeira são peças de construção no protótipo. A decisão de transformar alguma delas em item de inventário pertence ao desenho da progressão.

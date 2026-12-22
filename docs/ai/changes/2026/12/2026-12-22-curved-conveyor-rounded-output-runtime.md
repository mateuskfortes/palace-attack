# Saída arredondada da curva no runtime

- Data: 2026-12-22
- Commit: `pendente`
- Domínios: esteiras, construção, animação, assets

## Mudança
- A curva escolhe a variante base quando há uma esteira compatível na saída e a variante `rounded_output` quando a saída está livre.
- As duas mãos da curva têm exports próprios com as nervuras da borda de saída animadas.
- As quatro curvas são carregadas no aquecimento e registradas no sistema de animação.

## Decisões e impactos
- A detecção considera uma conexão válida quando a esteira adjacente aceita o fluxo na direção de saída da curva.
- A entrada permanece conectável; só o terminal de saída livre usa a ponta arredondada.
- Ao exportar do Blender, habilite apenas a cena ativa e selecione os objetos da variante. Exportar todas as cenas incluía uma cena vazia que o carregador glTF do Bevy rejeitava.

## Validação e pendências
- `cargo run` abriu o jogo e concluiu o aquecimento sem erros de carregamento após reexportar os dois GLBs. A colocação manual não foi conferida.
- A seleção é atualizada ao colocar esteiras; o projeto ainda não tem um fluxo de remoção de construções para atualizar a variante após remover a esteira de saída.

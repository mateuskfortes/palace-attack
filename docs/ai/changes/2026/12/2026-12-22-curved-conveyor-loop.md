# Ciclo fechado e curva nas duas mãos

- Data: 2026-12-22
- Commit: `pendente`
- Domínios: assets, esteiras, animação

## Mudança

- A malha de borracha fecha o percurso por cima, ao redor dos roletes e por baixo. Trinta e nove nervuras percorrem o mesmo caminho sem encolher nas pontas.
- O ciclo continua com 48 intervalos a 24 fps e move as nervuras 1/17 m em 2 segundos, acompanhando a velocidade linear.
- A engrenagem interna da saída foi alinhada longitudinalmente com a oposta e os apoios são simétricos.
- A fonte `.blend` guarda a curva original e a coleção espelhada. Os GLBs exportam cada mão em arquivo separado.

## Validação e pendências

- A malha fechada tem UV `ArcFlow_UV`, 768 vértices, nenhuma aresta de borda e nenhuma aresta não manifold.
- Os dois GLBs foram conferidos pelo MCP do Blender. Cada um contém 39 nervuras, 80 canais de animação e um clipe de 2 segundos.
- O desvio entre o avanço por ciclo e o passo médio das nervuras é de aproximadamente 0,5 mm.
- A curva ainda não está integrada ao sistema de construção do Bevy.

# Rotação das engrenagens da esteira

- Data: 2026-12-20
- Commit: pendente
- Domínios: esteiras, animação, assets

## Mudança

- Os quatro anéis de apoio têm raio 6% menor que antes.
- Pivôs nomeados permitem girar as quatro engrenagens em torno do eixo importado.
- Os pivôs têm keyframes no mesmo Action das nervuras. A rotação foi invertida para acompanhar o sentido da faixa e avança um dente no ciclo.
- O GLB exporta os quatro canais de rotação e o canal de morph no mesmo clipe. O Bevy só reproduz esse clipe; não existe giro procedural das engrenagens no código.

## Validação

- O GLB exportado contém um clipe com quatro canais de rotação e um canal de morph.
- No Blender, os keyframes das engrenagens foram verificados nos frames 1, 12 e 24: 0°, cerca de 14,35° e 30°.
- `cargo build` passou sem avisos e `cargo run` iniciou o jogo usando o adaptador Vulkan da NVIDIA.
- A rotação foi confirmada no asset; ainda não confirmei visualmente uma esteira colocada dentro do jogo.

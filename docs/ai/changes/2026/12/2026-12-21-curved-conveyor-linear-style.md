# Padronização visual da esteira curva

- Data: 2026-12-21
- Commit: `pendente`
- Domínios: assets, esteiras, animação

## Mudança
- A esteira curva reutiliza o perfil low-poly das engrenagens da esteira reta, com cubos de apoio proporcionais, saddles dourados e tampas centrais visíveis nos quatro lados externos.
- Adicionadas duas barras laterais curvas na borda interna e externa, sem atravessar o vão central.
- Os quatro conjuntos de apoio usam as malhas de `conveyor_end` adaptadas à curva. Cada perna se encaixa no anel fixo entre a correia e a engrenagem. O anel, a perna, a base e o pé permanecem fora do clipe de rotação.
- Tambores usam bronze escuro; oito roletes usam latão com tampas nas extremidades; as 32 nervuras receberam chanfro leve.
- Reexportado `curved_conveyor_90.glb`; o NLA `ConveyorLoop` continua sendo um clipe único de 2 segundos.

## Decisões e impactos
- A curvatura, a UV `ArcFlow_UV`, os movimentos das nervuras e a rotação das engrenagens foram preservados.
- As barras seguem as bordas da curva e deixam a abertura interna sem travessas.
- O modelo continua sem integração no runtime do Bevy.

## Validação e pendências
- A fonte Blender mantém as ações NLA das quatro engrenagens e das 32 nervuras.
- Nos quadros 1 a 49, os quatro apoios permaneceram fixos e a folga axial entre cada anel e sua engrenagem foi de 1,13 mm.
- O GLB foi reexportado com um clipe de 68 canais por 2 segundos; foram conferidos os componentes, UV e chaves de animação.
- Não foram executados testes Rust nem validação visual dentro do jogo.

# Acabamento e ciclo das esteiras retas

- Data: 2026-12-21
- Commit: `pendente`
- Domínios: assets, esteiras, animação

## Mudança
- Padronizados os materiais da esteira isolada e dos segmentos conectáveis com a paleta grafite, latão e madeira da variante curva.
- Adicionado UV `BeltFlow_UV` às malhas de correia e nervuras; as nervuras ficam ligeiramente mais claras para separar visualmente o relevo da borracha.
- Alongados os clipes existentes para cobrir 48 intervalos de quadro a 24 fps (2 segundos, do frame 1 ao 49), mantendo um clipe no modelo isolado e dois nos segmentos conectáveis.
- Reexportados os quatro GLBs. A geometria das pontas, apoios e junções não foi alterada.

## Decisões e impactos
- A animação existente continua movendo as nervuras e engrenagens; a UV estática permite shader de fluxo futuro, mas não anima textura por si só.
- O ruído procedural de bump permanece na fonte Blender, mas não aparece no GLB; os exports levam os materiais PBR e as UVs.
- O Bevy já toca todos os clipes do GLB, então não foi necessária mudança no runtime.

## Validação e pendências
- Asserções no Blender verificaram UV, materiais e intervalo dos actions nas fontes.
- Inspecionados os quatro GLBs: contagem dos clipes preservada e animações exportadas por 2 segundos.
- Não foram executados testes Rust; o modelo curvo continua sem integração no jogo.

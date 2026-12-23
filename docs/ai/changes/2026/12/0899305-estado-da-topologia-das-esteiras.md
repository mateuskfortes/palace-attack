# Estado da topologia das esteiras

- Data: 2026-12-22
- Commit: `0899305`
- Domínios: esteiras, construção, modelos

## Mudança
- `ConveyorBelt` guarda a direção de saída e um `BeltTopology`. O estado reto contém o segmento. O estado de curva contém a direção de entrada e se a saída está conectada.
- A simulação calcula o estado completo a partir da vizinhança e só escreve quando ele muda. A apresentação usa esse estado para selecionar e orientar o modelo.

## Validação e pendências
- `cargo test`: 66 testes passaram. Os testes de construção conferem a curva com saída livre, conectada e temporariamente substituída por uma reta quando surge uma entrada concorrente. A aparência em jogo não foi conferida.

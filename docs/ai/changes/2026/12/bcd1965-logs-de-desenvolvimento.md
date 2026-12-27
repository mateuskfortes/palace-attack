# Logs em tempo real no desenvolvimento

- Data: 2026-12-27
- Commit: `bcd1965`
- Domínios: diagnóstico, simulação, interface

## Mudança

- O perfil de desenvolvimento habilita `palace_attack=trace` no terminal. O filtro padrão de bibliotecas continua valendo e `RUST_LOG` pode substituir o filtro.
- Eventos incluem IDs de entidade, células e motivos de rejeição. A logística registra o progresso por passo fixo, o caminho pelos coletores, as transferências e os bloqueios. Entrada, câmera, movimento e prévia têm registros por quadro.

## Validação

- O build dev passou, e o executável emitiu os registros de inicialização e transição de tela. Os dois testes focados de logística passaram.

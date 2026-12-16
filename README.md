# ARA 897 · Performance Art

![demo do ARA 897 — os atos acendendo um a um na parede da galeria](assets/demo.gif)

<img src="assets/logo.svg" alt="logo do ARA 897: cadeira e relógio na parede branca" width="160">

**A ação, o relógio e o registro — na sua máquina.**

Performance é ação conceitual documentada: um score (roteiro) diz o que
acontece, por quanto tempo, quem participa, como se registra — e quem
autorizou ser registrado. O ARA 897 organiza esse score localmente, sem
nuvem e sem crates externas: monta o cronograma com pausas, valida
consentimento e risco, gera a checklist de produção e a ficha de registro
em Markdown que fica arquivada depois que a sala esvazia.

## O que faz

- **Score de atos** — cada ato tem título, instrução (a ação), duração em
  minutos, participantes, tipo de registro (`foto`, `video`, `relato`,
  `audio` ou `nenhum`), alvo do registro (`publico`, `performer` ou
  `espaco`), consentimento necessário/obtido, risco (`baixo`, `medio`,
  `alto`), plano de segurança e observações.
- **Cronograma** — a partir da hora de início e da pausa entre atos:
  horário de cada ato, duração total e hora de fim.
- **Validação honesta** — foto/vídeo do público sem consentimento obtido é
  **erro**; ato sem instrução, duração zero e risco alto sem plano de
  segurança também. Consentimento pendente, ato sem registro, duração
  muito longa e total acima de 4 h viram alertas.
- **Checklist de produção e documentação** — termos de consentimento,
  câmera/gravador conforme os registros previstos, planos de segurança,
  ficha arquivada com o score.
- **Ficha de registro em Markdown** — tabela do cronograma com registro e
  consentimento de cada ato, instruções completas e checklist.
- **Galeria branca** — a página local é uma parede branca minimalista com
  uma cadeira no centro, um relógio de parede e os atos como fichas
  pregadas. Mude duração, registro ou consentimento numa ficha e
  recalcule: o relógio passa a marcar o fim previsto e os erros aparecem
  na etiqueta da parede.

## Demo (saída real)

```console
$ ./bin/ara897 demo
ARA 897 · Performance Art — demo determinística
Cadeira vazia, relógio cheio — Artista fictícia da demonstração
Data de referência 2026-12-16 · início 19:00 · fim 20:20 · 80 min (60 de atos + 20 de pausas)
  19:00–19:10  A cadeira espera (10 min · registro foto de espaco · risco baixo)
  19:15–19:30  Sentar sem pressa (15 min · registro video de performer · risco baixo)
  19:35–19:55  O minuto emprestado (20 min · registro audio de publico · risco medio)
  20:00–20:10  Retrato de costas (10 min · registro foto de publico · risco baixo)
  20:15–20:20  Relato final (5 min · registro relato de performer · risco medio)
  sem erros nem alertas — score pronto para a parede.
Checklist (9 itens):
  [ ] Score impresso e relógio/cronômetro conferidos com a equipe
  [ ] Saídas livres, passagem acessível e ponto de apoio identificado
  [ ] Termos de consentimento impressos e caneta na entrada
  [ ] Câmera fotográfica: bateria, cartão e enquadramento testados
  [ ] Câmera de vídeo: tripé, bateria e armazenamento testados
  [ ] Gravador de áudio: nível testado e pilhas/bateria reservas
  [ ] Caderno e caneta para o relato escrito durante a ação
  [ ] Planos de segurança dos atos de risco médio/alto lidos com a equipe
  [ ] Ficha de registro preenchida ao fim e arquivada com o score
```

![print da galeria branca do ARA 897](assets/print.png)

![linha do tempo dos atos da demo](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). Nenhuma crate externa é baixada.

```sh
make build                       # cargo build --release
./bin/ara897 demo                # demonstração determinística
./bin/ara897 demo --json         # demo em JSON (score + análise)
./bin/ara897 roteiro exemplo/performance.json   # analisa um score seu
./bin/ara897 ficha exemplo/performance.json     # ficha de registro (Markdown)
./bin/ara897 grafico assets/grafico.svg         # linha do tempo SVG da demo
./bin/ara897 serve               # galeria em http://127.0.0.1:8970
./bin/ara897 --version
make test                        # testes de integração
make check                       # testes + demo + exemplo + diff do gráfico
```

O arquivo de exemplo [`exemplo/performance.json`](exemplo/performance.json)
mostra o formato completo do score — copie, troque os atos e rode
`roteiro` nele. Se houver erros (por exemplo, foto do público sem
consentimento), o comando lista os erros e sai com código de falha.

## API local

Servidor HTTP só com a biblioteca padrão do Rust, escutando apenas em
`127.0.0.1:8970`:

| Rota | O que devolve |
|---|---|
| `GET /` | a galeria branca (cadeira, relógio e fichas dos atos) |
| `GET /api/health` | `{"ok":true,"agente":"ara897","porta":8970}` |
| `GET /api/demo` | `{"score": {...}, "analise": {...}}` da demo |
| `POST /api/roteiro` | recebe um score JSON e devolve score + análise (cronograma, erros, alertas, checklist); JSON inválido → `400` |

## Testes

`cargo test` roda 12 testes de integração: demo determinística e
cronograma com pausas, erro de foto do público sem consentimento,
validações de ato (instrução, duração, risco, registro), alertas, parser
JSON próprio (escapes, unicode, erros), ida e volta do score em JSON,
exemplo do repositório, ficha em Markdown, gráfico determinístico e a
API (health/demo/POST/página/404).

## Privacidade e ressalvas

Tudo roda na sua máquina: sem rede externa, sem CDN, sem telemetria, sem
conta. Os scores são arquivos seus; nada sai do `127.0.0.1`.

**Consentimento e segurança, sem rodeio:** registrar imagem ou voz de
pessoas do público exige autorização delas — o ARA 897 marca a falta de
consentimento como erro, mas quem colhe e guarda os termos é você. A
ferramenta organiza o score e aponta pendências; ela **não substitui**
as regras e licenças do espaço, a avaliação de risco de quem produz nem
orientação de segurança profissional. Performance com risco de verdade
(exaustão, altura, objetos cortantes, público em movimento) pede plano,
equipe e, quando for o caso, não fazer.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).

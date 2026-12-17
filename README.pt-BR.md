<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1367" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1367" width="120"></p>

# ARA 1367 — Arquivo de Festas Populares

**Um arquivo de cartazes das festas populares: registros e metadados preservados na sua máquina, com completude, risco de preservação e detecção de duplicados.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1367/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1367 preserva localmente registros e metadados de festas populares. Cada registro tem `name`, `place`, `month`, `category`, `first_recorded`, `media`, `sources`, `description` e `consent`. A partir desses campos, ele calcula:

- **Completude dos metadados %** — parcela dos 9 campos presentes (a descrição precisa de pelo menos 20 caracteres para contar)
- **Risco de preservação 0–100** — peso de 45% para a incompletude, até 30 pontos por poucas fontes, até 25 por pouca/nenhuma mídia arquivada; classificado baixo / moderado / alto / crítico
- **Campos faltantes** por registro, para saber exatamente o que coletar em seguida
- **Possíveis duplicados** por nome + local normalizados (ignora caixa, espaços e acentos)
- **Completude e risco médios por categoria**
- Interface de **parede de cartazes** clicáveis (verde bandeira, vidro/neon escuro premium), trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

Os dados da demo são **fictícios**: nomes e lugares genéricos inventados, data de referência fixa 2026-12-17. Nada afirmam sobre nenhuma festa real.

## Interface

![ARA 1367](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1367 demo
./bin/ara1367 demo --lang pt
./bin/ara1367 archive exemplo/festas.json
./bin/ara1367 grafico assets/grafico.svg
./bin/ara1367 serve   # http://127.0.0.1:13670
make check
```

## Demo determinística

```text
ARA 1367 — Arquivo de Festas Populares (demo fictícia, 2026-12-17)
- Encontro Imaginado de Violeiros            completeness  55.6%  risk  63 high     missing: first_recorded,media,description,consent
- festa inventada da colheita verde          completeness  88.9%  risk  50 moderate missing: sources
- Celebração Fictícia do Rio                 completeness  77.8%  risk  33 low      missing: month,description
- Mostra Fictícia de Rua                     completeness 100.0%  risk  25 low      missing: -
- Feira Inventada de Artesanato              completeness  88.9%  risk  13 low      missing: consent
- Festa Inventada da Colheita Verde          completeness 100.0%  risk   0 low      missing: -
6 registros · completude média · risco médio · alto/crítico · grupos duplicados · maior risco | 85.2% | 30.7 | 1 | 1 | Encontro Imaginado de Violeiros
```

## Entrada de exemplo

Veja [`exemplo/festas.json`](exemplo/festas.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. `month: 0` e `first_recorded: 0` significam "ainda não registrado".

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1367","porta":13670}` |
| GET | `/api/demo` | arquivo da demo fictícia determinística |
| POST | `/api/archive` | analisa `{"records":[...]}` com os campos acima |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

Os testes cobrem completude/campos faltantes, componentes e níveis de risco, duplicados normalizados, médias por categoria, parsing, determinismo do gráfico e a página trilíngue (mesmo conjunto de chaves i18n em EN/PT/ES, seletor, preferência salva), além dos três READMEs se linkando.

## Privacidade

Roda só em `127.0.0.1:13670`, offline, sem telemetria, sem CDN e sem nuvem. Seus registros nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um organizador local de metadados que **você** fornece. **Não** é um acervo oficial nem registro de patrimônio, e não verifica autenticidade, datas, fontes nem consentimento real — cada marca é relatada exatamente como fornecida. A detecção de duplicados é uma heurística de nome+local normalizados, não prova de que dois registros descrevem a mesma festa.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).

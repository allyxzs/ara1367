<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1367" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1367" width="120"></p>

# ARA 1367 — Archivo de Fiestas Populares

**Un archivo de carteles de las fiestas populares: registros y metadatos preservados en tu máquina, con completitud, riesgo de preservación y detección de duplicados.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1367/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1367 preserva localmente registros y metadatos de fiestas populares. Cada registro tiene `name`, `place`, `month`, `category`, `first_recorded`, `media`, `sources`, `description` y `consent`. A partir de esos campos calcula:

- **Completitud de metadatos %**: proporción de los 9 campos presentes (la descripción necesita al menos 20 caracteres para contar)
- **Riesgo de preservación 0–100**: peso del 45% para la incompletitud, hasta 30 puntos por pocas fuentes, hasta 25 por poco/ningún material multimedia archivado; clasificado bajo / moderado / alto / crítico
- **Campos faltantes** por registro, para saber exactamente qué recopilar después
- **Posibles duplicados** por nombre + lugar normalizados (ignora mayúsculas, espacios y acentos)
- **Completitud y riesgo medios por categoría**
- Interfaz de **pared de carteles** clicables (verde bandera, vidrio/neón oscuro premium), trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

Los datos de la demo son **ficticios**: nombres y lugares genéricos inventados, fecha de referencia fija 2026-12-17. No afirman nada sobre ninguna fiesta real.

## Interfaz

![ARA 1367](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1367 demo
./bin/ara1367 demo --lang es
./bin/ara1367 archive exemplo/festas.json
./bin/ara1367 grafico assets/grafico.svg
./bin/ara1367 serve   # http://127.0.0.1:13670
make check
```

## Demo determinista

```text
ARA 1367 — Archivo de Fiestas Populares (demo ficticia, 2026-12-17)
- Encontro Imaginado de Violeiros            completeness  55.6%  risk  63 high     missing: first_recorded,media,description,consent
- festa inventada da colheita verde          completeness  88.9%  risk  50 moderate missing: sources
- Celebração Fictícia do Rio                 completeness  77.8%  risk  33 low      missing: month,description
- Mostra Fictícia de Rua                     completeness 100.0%  risk  25 low      missing: -
- Feira Inventada de Artesanato              completeness  88.9%  risk  13 low      missing: consent
- Festa Inventada da Colheita Verde          completeness 100.0%  risk   0 low      missing: -
6 registros · completitud media · riesgo medio · alto/crítico · grupos duplicados · mayor riesgo | 85.2% | 30.7 | 1 | 1 | Encontro Imaginado de Violeiros
```

## Entrada de ejemplo

Consulta [`exemplo/festas.json`](exemplo/festas.json): datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. `month: 0` y `first_recorded: 0` significan «aún no registrado».

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1367","porta":13670}` |
| GET | `/api/demo` | archivo de la demo ficticia determinista |
| POST | `/api/archive` | analiza `{"records":[...]}` con los campos anteriores |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

Las pruebas cubren completitud/campos faltantes, componentes y niveles de riesgo, duplicados normalizados, medias por categoría, análisis sintáctico, determinismo del gráfico y la página trilingüe (mismo conjunto de claves i18n en EN/PT/ES, selector, preferencia guardada), además de los tres README enlazándose entre sí.

## Privacidad

Funciona solo en `127.0.0.1:13670`, sin conexión, sin telemetría, sin CDN y sin nube. Tus registros nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local de metadatos que **tú** aportas. **No** es una colección oficial ni un registro patrimonial, y no verifica autenticidad, fechas, fuentes ni consentimiento real: cada marca se informa exactamente como se aportó. La detección de duplicados es una heurística de nombre+lugar normalizados, no una prueba de que dos registros describan la misma fiesta.

## Licencia

MIT © 2026 allyxzs. Consulta [LICENSE](LICENSE).

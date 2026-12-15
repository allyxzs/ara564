# ARA 564 · Sindicatos & Associações — associados, assembleias e benefícios coletivos (família ARA 5xx)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo do ARA 564: carteira de associado com carimbo EM DIA">

**A carteira de associado carimbada da sua entidade: quem está em dia,
se a assembleia teve quórum e quais benefícios o pessoal realmente usa.**

Agente de domínio da família ARA para sindicatos e associações: painel
de associados (em dia, atraso, inadimplência), arrecadação, elegíveis e
quórum das assembleias com o resultado da votação, e ranking dos
benefícios coletivos usados — tudo na sua máquina, em Rust só com a
biblioteca padrão, a partir de um único arquivo JSON que a própria
entidade mantém. Nenhuma nuvem, nenhum cadastro externo, nenhuma
telemetria.

![print da interface](assets/print.png)

## O que ele faz

- **Situação dos associados**: a partir do mês de referência e da última
  contribuição de cada um — 0 meses de atraso = **em dia**, 1 mês =
  **atraso** (tolerância), 2 ou mais = **inadimplente**. Licenciados e
  desligados ficam fora das contas de ativos. Mostra adimplência,
  arrecadação prevista × realizada no mês e o valor total em atraso
  (meses × mensalidade de cada um).
- **Assembleias e quórum**: elegível é o associado ativo com atraso de
  no máximo 1 mês. Cada assembleia traz o `quorum_minimo_pct` do
  estatuto (primeira ou segunda chamada); o agente confere presentes,
  diz se atingiu o quórum (e quantos faltaram), calcula a aprovação
  entre os votos válidos (abstenção não é voto) e carimba o resultado:
  **aprovada**, **rejeitada** ou **sem quórum**.
- **Benefícios coletivos**: quantos associados ativos usaram cada
  benefício do catálogo (jurídico, clube, convênio de saúde, cursos,
  auxílio funeral…), com percentual, total de usos e quantos não
  usaram nenhum.
- **Alertas da secretaria**: inadimplentes com meses e valor em atraso,
  assembleias sem quórum e benefícios sem nenhum uso.
- **Simulador de quórum**: mexa nos presentes, no quórum do estatuto e
  nos votos e veja o carimbo do resultado mudar na hora.

> **Ressalva honesta:** as regras de tolerância (1 mês), elegibilidade e
> aprovação são as documentadas aqui e no código — estatutos variam.
> Confira o estatuto e a convenção da sua entidade antes de usar os
> números para convocar assembleia, cobrar associado ou registrar ata.
> O agente organiza os dados que você guarda; ele não substitui a
> secretaria, o jurídico nem a assembleia.

## Exemplo real (demo determinística, referência 2026-12)

A entidade fictícia de `exemplo/associacao.json` tem **18 associados,
16 ativos**: **12 em dia, 2 com 1 mês de atraso e 2 inadimplentes**
(adimplência de **75,0%**), 1 licenciado e 1 desligado. Sobram
**14 elegíveis** para assembleia. A arrecadação do mês é de
**R$ 495,00 de R$ 652,50 previstos**, com **R$ 382,50 em atraso** no
total — Eduardo Martins (matrícula 1014) deve 4 meses (R$ 180,00) e
Luciana Ferreira (1009), 3 meses (R$ 135,00).

| benefício | associados ativos | % dos ativos |
|---|---|---|
| clube | 7 | 43,8% |
| cursos | 7 | 43,8% |
| convênio de saúde | 6 | 37,5% |
| jurídico | 4 | 25,0% |
| auxílio funeral | 1 | 6,3% |

14 dos 16 ativos (87,5%) usaram ao menos um benefício — 25 usos.

| assembleia | presentes | quórum mín. | resultado |
|---|---|---|---|
| Ordinária — orçamento 2027 | 11/14 (78,6%) | 50,0% | **aprovada** (80,0% dos votos válidos) |
| Extraordinária — reforma do estatuto | 7/14 (50,0%) | 66,7% | **sem quórum** (faltaram 3) |
| Extraordinária — convênio de saúde (2ª chamada) | 6/14 (42,9%) | 30,0% | **aprovada** (83,3%) |

![benefícios usados](assets/grafico.svg)

O gráfico acima é gerado pelo próprio código do agente
(`./bin/ara564 grafico`) e conferido byte a byte no CI.

## Como rodar

Só Rust (cargo) — nenhuma crate externa é baixada.

```bash
./bin/ara564 demo                                     # demonstração offline (JSON)
./bin/ara564 serve                                    # interface web local
./bin/ara564 painel exemplo/associacao.json           # painel da entidade
./bin/ara564 painel exemplo/associacao.json --referencia 2026-12
./bin/ara564 quorum 14 11 50 8 2 1                    # simula uma votação
./bin/ara564 grafico assets/grafico.svg
make test                                             # 9 testes, 100% offline
```

## Interface web

`./bin/ara564 serve` abre uma **carteira de associado plastificada e
carimbada** em <http://127.0.0.1:5640> (só localhost): faixa verde da
entidade, selo dourado, foto 3×4, campos datilografados, código de
barras e o carimbo de tinta da situação (**EM DIA**, **1 MÊS DE
ATRASO**, **INADIMPLENTE**…). Toque numa ficha do fichário para trocar
de associado e vire a carteira para ver os carimbos redondos dos
benefícios usados no verso. Abaixo, o **livro de atas** traz o painel
do mês, as barras de benefícios, a tabela das assembleias, os alertas
da secretaria e o simulador de quórum com carimbo de resultado.

## API JSON (local)

| rota | o que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara564","porta":5640}` |
| `GET /api/demo` | painel completo da entidade fictícia |
| `POST /api/painel` | o JSON da entidade → painel completo |
| `POST /api/quorum` | `{elegiveis, presentes, quorum_minimo_pct, votos_favor, votos_contra, abstencoes}` → quórum e resultado |

## Formato dos seus dados

Veja `exemplo/associacao.json`: `entidade`, `referencia` (AAAA-MM),
`beneficios_catalogo`, `associados` (nome, matrícula, categoria
`efetivo`/`aposentado`/`dependente`/`contribuinte`, status
`ativo`/`licenciado`/`desligado`, admissão e última contribuição em
AAAA-MM, `mensalidade_centavos`, `beneficios_usados`) e `assembleias`
(título, data, chamada, `quorum_minimo_pct`, presentes e votos).
Copie, troque pelos dados reais da sua entidade — eles nunca saem
desta máquina — e aponte a CLI para o seu arquivo.

## Privacidade

Tudo local e privado: o servidor escuta só em `127.0.0.1`, não há rede
externa, telemetria nem dependências além da biblioteca padrão do
Rust. A lista de associados da sua entidade não sai da sua máquina.

## Testes

```bash
make test    # cargo test: núcleo, JSON, demo, gráfico e servidor
make check   # testes + gráfico conferido byte a byte
```

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.

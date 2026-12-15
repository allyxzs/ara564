//! CLI do ARA 564 Sindicatos & Associações: demo, painel, quorum,
//! grafico, serve.

use std::process::ExitCode;

use ara564::exemplo::demo_json;
use ara564::grafico::grafico_svg;
use ara564::json;
use ara564::nucleo::{analisar, dados_do_json, fmt1, fmt_reais, simular_quorum, VERSAO};
use ara564::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 564 · Sindicatos & Associações — associados, assembleias e benefícios coletivos
Painel local da entidade: quem está em dia, quórum das assembleias e
benefícios usados — 100% na sua máquina.

Uso:
  ara564 demo                    demonstração determinística offline (JSON)
  ara564 painel <arquivo.json> [--referencia AAAA-MM]
                                 painel completo da entidade do arquivo
  ara564 quorum <elegiveis> <presentes> <quorum_minimo_pct> <favor> <contra> [abstencoes]
                                 simula quórum e resultado de uma votação
  ara564 grafico [caminho]       gera o SVG dos benefícios (padrão: assets/grafico.svg)
  ara564 serve [porta]           carteira de associado em http://127.0.0.1:5640/
  ara564 --version | --help

Exemplos:
  ara564 painel exemplo/associacao.json
  ara564 painel exemplo/associacao.json --referencia 2026-12
  ara564 quorum 14 11 50 8 2 1

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e os dados são
os que a entidade guarda no arquivo. Sem crates externas — só a stdlib
do Rust. As regras de quórum e tolerância são as documentadas no README;
confira o estatuto da sua entidade.";

fn rotulo_resultado(resultado: &str) -> &str {
    match resultado {
        "sem_quorum" => "sem quórum",
        outro => outro,
    }
}

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {msg}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match comando {
        "demo" => {
            println!("{}", demo_json());
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("ara564 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args
                .get(1)
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            match std::fs::write(caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não gravei {caminho}: {e}")),
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .map(|s| s.parse().unwrap_or(PORTA_PADRAO))
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e),
            }
        }
        "painel" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara564 painel <arquivo.json> [--referencia AAAA-MM]");
            };
            let referencia_arg = args
                .windows(2)
                .find(|j| j[0] == "--referencia")
                .map(|j| j[1].clone());
            let resultado = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))
                .and_then(|t| json::analisar(&t))
                .and_then(|v| dados_do_json(&v))
                .and_then(|dados| {
                    let referencia = referencia_arg.unwrap_or_else(|| dados.referencia.clone());
                    analisar(&dados, &referencia)
                });
            match resultado {
                Ok(p) => {
                    println!("{} — painel de {}", p.entidade, p.referencia);
                    println!(
                        "associados: {} ativos de {} · {} em dia · {} em atraso · {} inadimplentes",
                        p.ativos, p.total, p.em_dia, p.em_atraso, p.inadimplentes
                    );
                    println!(
                        "adimplência {}% · elegíveis para assembleia: {}",
                        fmt1(p.adimplencia_pct),
                        p.elegiveis
                    );
                    println!(
                        "arrecadação do mês: {} de {} previstos · {} em atraso no total",
                        fmt_reais(p.arrecadacao_realizada_centavos),
                        fmt_reais(p.arrecadacao_prevista_centavos),
                        fmt_reais(p.valor_em_atraso_centavos)
                    );
                    println!("benefícios usados pelos ativos:");
                    for b in &p.beneficios {
                        println!(
                            "  {}: {} associados ({}%)",
                            b.rotulo,
                            b.associados,
                            fmt1(b.pct_dos_ativos)
                        );
                    }
                    println!(
                        "  ao menos um benefício: {}/{} ativos ({}%) · {} usos",
                        p.ativos_que_usaram,
                        p.ativos,
                        fmt1(p.uso_pct),
                        p.usos_totais
                    );
                    println!("assembleias:");
                    for a in &p.assembleias {
                        println!(
                            "  {} ({}, {} chamada): {}/{} presentes ({}%, quórum mín. {}%) — {}",
                            a.assembleia.titulo,
                            a.assembleia.data,
                            a.assembleia.chamada,
                            a.assembleia.presentes,
                            a.elegiveis,
                            fmt1(a.presentes_pct),
                            fmt1(a.assembleia.quorum_minimo_pct),
                            rotulo_resultado(&a.resultado)
                        );
                    }
                    for alerta in &p.alertas {
                        println!("✎ {alerta}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        "quorum" => {
            let nums: Vec<&str> = args.iter().skip(1).map(|s| s.as_str()).collect();
            if nums.len() < 5 {
                return erro(
                    "uso: ara564 quorum <elegiveis> <presentes> <quorum_minimo_pct> <favor> <contra> [abstencoes]",
                );
            }
            let parse = |i: usize| nums[i].parse::<f64>();
            let resultado = (|| {
                simular_quorum(
                    parse(0).map_err(|_| "elegiveis inválido".to_string())? as usize,
                    parse(1).map_err(|_| "presentes inválido".to_string())? as usize,
                    parse(2).map_err(|_| "quorum_minimo_pct inválido".to_string())?,
                    parse(3).map_err(|_| "favor inválido".to_string())? as usize,
                    parse(4).map_err(|_| "contra inválido".to_string())? as usize,
                    nums.get(5)
                        .map(|s| {
                            s.parse::<usize>()
                                .map_err(|_| "abstencoes inválido".to_string())
                        })
                        .transpose()?
                        .unwrap_or(0),
                )
            })();
            match resultado {
                Ok(r) => {
                    println!(
                        "{}/{} presentes ({}%, quórum mín. {}%): {} · aprovação {}% dos votos válidos{}",
                        r.assembleia.presentes,
                        r.elegiveis,
                        fmt1(r.presentes_pct),
                        fmt1(r.assembleia.quorum_minimo_pct),
                        rotulo_resultado(&r.resultado),
                        fmt1(r.aprovacao_pct),
                        if r.faltaram_para_quorum > 0 {
                            format!(" · faltaram {} para o quórum", r.faltaram_para_quorum)
                        } else {
                            String::new()
                        }
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        outro => erro(&format!("comando desconhecido: {outro} (tente --help)")),
    }
}

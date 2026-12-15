//! Núcleo do ARA 564 Sindicatos & Associações: situação dos associados
//! (em dia / atraso / inadimplente), arrecadação, quórum e resultado das
//! assembleias e uso dos benefícios coletivos. Tudo local e determinístico,
//! a partir dos dados que a própria entidade guarda no arquivo JSON.
//!
//! Regras (abertas, documentadas — ajuste no seu estatuto se diferir):
//! - mês de referência AAAA-MM; atraso = meses entre a última contribuição
//!   e a referência. 0 = em dia; 1 = atraso (tolerância); >= 2 = inadimplente.
//! - elegível para assembleia = associado ativo com atraso <= 1
//!   (licenciado, desligado e inadimplente ficam fora da base de quórum).
//! - assembleia atinge quórum se presentes/elegíveis >= quorum_minimo_pct
//!   (o percentual vem do estatuto, por assembleia/chamada, no arquivo).
//! - pauta aprovada se, havendo quórum, votos a favor > votos contra
//!   (abstenções não contam como voto válido).

use crate::json::{escapar, lista_textos, Valor};

pub const VERSAO: &str = "1.0.0";
pub const REFERENCIA_DEMO: &str = "2026-12";

pub fn arred1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}
pub fn fmt1(x: f64) -> String {
    format!("{:.1}", x).replace('.', ",")
}
/// 65250 -> "R$ 652,50"; 123456 -> "R$ 1.234,56"
pub fn fmt_reais(centavos: i64) -> String {
    let sinal = if centavos < 0 { "-" } else { "" };
    let v = centavos.abs();
    let inteiro = (v / 100).to_string();
    let mut agrupado = String::new();
    for (i, c) in inteiro.chars().enumerate() {
        if i > 0 && (inteiro.len() - i) % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(c);
    }
    format!("{sinal}R$ {agrupado},{:02}", v % 100)
}
pub fn rotulo_beneficio(chave: &str) -> String {
    match chave {
        "juridico" => "jurídico".into(),
        "clube" => "clube".into(),
        "convenio_saude" => "convênio de saúde".into(),
        "cursos" => "cursos".into(),
        "auxilio_funeral" => "auxílio funeral".into(),
        "colonia_ferias" => "colônia de férias".into(),
        outro => outro.replace('_', " "),
    }
}

/// "2026-12" -> meses desde o ano 0 (para diferença entre meses).
pub fn meses_do_ano_mes(s: &str) -> Result<i64, String> {
    let partes: Vec<&str> = s.split('-').collect();
    if partes.len() != 2 {
        return Err(format!("mês inválido (esperado AAAA-MM): {s:?}"));
    }
    let ano: i64 = partes[0]
        .parse()
        .map_err(|_| format!("ano inválido: {s:?}"))?;
    let mes: i64 = partes[1]
        .parse()
        .map_err(|_| format!("mês inválido: {s:?}"))?;
    if !(1..=12).contains(&mes) || !(1900..=2200).contains(&ano) {
        return Err(format!("mês fora do intervalo: {s:?}"));
    }
    Ok(ano * 12 + (mes - 1))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Associado {
    pub nome: String,
    pub matricula: String,
    pub categoria: String,
    pub status: String,
    pub admissao: String,
    pub ultima_contribuicao: String,
    pub mensalidade_centavos: i64,
    pub beneficios_usados: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assembleia {
    pub titulo: String,
    pub data: String,
    pub chamada: String,
    pub quorum_minimo_pct: f64,
    pub presentes: usize,
    pub votos_favor: usize,
    pub votos_contra: usize,
    pub abstencoes: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dados {
    pub entidade: String,
    pub referencia: String,
    pub beneficios_catalogo: Vec<String>,
    pub associados: Vec<Associado>,
    pub assembleias: Vec<Assembleia>,
}

fn texto_obrigatorio(v: &Valor, chave: &str, contexto: &str) -> Result<String, String> {
    v.get(chave)
        .and_then(|x| x.texto())
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
        .ok_or_else(|| format!("{contexto}: falta o campo de texto {chave:?}"))
}
fn inteiro(v: &Valor, chave: &str, contexto: &str) -> Result<i64, String> {
    v.get(chave)
        .and_then(|x| x.numero())
        .map(|n| n as i64)
        .ok_or_else(|| format!("{contexto}: falta o campo numérico {chave:?}"))
}

pub fn dados_do_json(v: &Valor) -> Result<Dados, String> {
    let entidade = texto_obrigatorio(v, "entidade", "arquivo")?;
    let referencia = v
        .get("referencia")
        .and_then(|x| x.texto())
        .unwrap_or(REFERENCIA_DEMO)
        .to_string();
    meses_do_ano_mes(&referencia)?;
    let catalogo = v
        .get("beneficios_catalogo")
        .map(|c| c.textos())
        .unwrap_or_default();
    let lista = v
        .get("associados")
        .and_then(|a| a.lista())
        .ok_or("arquivo: falta a lista \"associados\"")?;
    let mut associados = Vec::new();
    for (i, a) in lista.iter().enumerate() {
        let ctx = format!("associado {}", i + 1);
        let categoria = texto_obrigatorio(a, "categoria", &ctx)?;
        if !["efetivo", "aposentado", "dependente", "contribuinte"].contains(&categoria.as_str()) {
            return Err(format!("{ctx}: categoria desconhecida {categoria:?}"));
        }
        let status = a
            .get("status")
            .and_then(|x| x.texto())
            .unwrap_or("ativo")
            .to_string();
        if !["ativo", "licenciado", "desligado"].contains(&status.as_str()) {
            return Err(format!("{ctx}: status desconhecido {status:?}"));
        }
        let admissao = texto_obrigatorio(a, "admissao", &ctx)?;
        meses_do_ano_mes(&admissao)?;
        let ultima = texto_obrigatorio(a, "ultima_contribuicao", &ctx)?;
        meses_do_ano_mes(&ultima)?;
        let mensalidade = inteiro(a, "mensalidade_centavos", &ctx)?;
        if mensalidade < 0 {
            return Err(format!("{ctx}: mensalidade negativa"));
        }
        let beneficios = a
            .get("beneficios_usados")
            .map(|b| b.textos())
            .unwrap_or_default();
        if !catalogo.is_empty() {
            for b in &beneficios {
                if !catalogo.contains(b) {
                    return Err(format!("{ctx}: benefício fora do catálogo: {b:?}"));
                }
            }
        }
        associados.push(Associado {
            nome: texto_obrigatorio(a, "nome", &ctx)?,
            matricula: texto_obrigatorio(a, "matricula", &ctx)?,
            categoria,
            status,
            admissao,
            ultima_contribuicao: ultima,
            mensalidade_centavos: mensalidade,
            beneficios_usados: beneficios,
        });
    }
    let mut matriculas: Vec<&str> = associados.iter().map(|a| a.matricula.as_str()).collect();
    matriculas.sort_unstable();
    if matriculas.windows(2).any(|j| j[0] == j[1]) {
        return Err("matrículas duplicadas na lista de associados".into());
    }
    let mut assembleias = Vec::new();
    if let Some(lista) = v.get("assembleias").and_then(|a| a.lista()) {
        for (i, a) in lista.iter().enumerate() {
            let ctx = format!("assembleia {}", i + 1);
            let quorum = a
                .get("quorum_minimo_pct")
                .and_then(|x| x.numero())
                .ok_or_else(|| format!("{ctx}: falta quorum_minimo_pct"))?;
            if !(0.0..=100.0).contains(&quorum) {
                return Err(format!("{ctx}: quorum_minimo_pct fora de 0–100"));
            }
            let presentes = inteiro(a, "presentes", &ctx)?;
            let favor = inteiro(a, "votos_favor", &ctx)?;
            let contra = inteiro(a, "votos_contra", &ctx)?;
            let abst = a
                .get("abstencoes")
                .and_then(|x| x.numero())
                .map(|n| n as i64)
                .unwrap_or(0);
            if [presentes, favor, contra, abst].iter().any(|n| *n < 0) {
                return Err(format!("{ctx}: contagem negativa"));
            }
            if favor + contra + abst > presentes {
                return Err(format!("{ctx}: votos + abstenções passam dos presentes"));
            }
            assembleias.push(Assembleia {
                titulo: texto_obrigatorio(a, "titulo", &ctx)?,
                data: texto_obrigatorio(a, "data", &ctx)?,
                chamada: a
                    .get("chamada")
                    .and_then(|x| x.texto())
                    .unwrap_or("primeira")
                    .to_string(),
                quorum_minimo_pct: quorum,
                presentes: presentes as usize,
                votos_favor: favor as usize,
                votos_contra: contra as usize,
                abstencoes: abst as usize,
            });
        }
    }
    Ok(Dados {
        entidade,
        referencia,
        beneficios_catalogo: catalogo,
        associados,
        assembleias,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct SituacaoAssociado {
    pub associado: Associado,
    pub meses_atraso: i64,
    pub situacao: String, // em_dia | atraso | inadimplente | licenciado | desligado
    pub elegivel: bool,
    pub valor_em_atraso_centavos: i64,
    pub anos_de_casa: f64,
}
impl SituacaoAssociado {
    pub fn json(&self) -> String {
        let a = &self.associado;
        format!(
            "{{\"nome\":{},\"matricula\":{},\"categoria\":{},\"status\":{},\"admissao\":{},\"ultima_contribuicao\":{},\"mensalidade_centavos\":{},\"beneficios_usados\":{},\"meses_atraso\":{},\"situacao\":{},\"elegivel\":{},\"valor_em_atraso_centavos\":{},\"anos_de_casa\":{}}}",
            escapar(&a.nome), escapar(&a.matricula), escapar(&a.categoria),
            escapar(&a.status), escapar(&a.admissao), escapar(&a.ultima_contribuicao),
            a.mensalidade_centavos, lista_textos(&a.beneficios_usados),
            self.meses_atraso, escapar(&self.situacao), self.elegivel,
            self.valor_em_atraso_centavos, fmt_num(self.anos_de_casa),
        )
    }
}

/// Número JSON sem zeros inúteis: 75.0 -> "75", 78.6 -> "78.6".
pub fn fmt_num(x: f64) -> String {
    if x == x.trunc() {
        format!("{}", x as i64)
    } else {
        format!("{x:.1}")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResultadoAssembleia {
    pub assembleia: Assembleia,
    pub elegiveis: usize,
    pub presentes_pct: f64,
    pub atingiu_quorum: bool,
    pub faltaram_para_quorum: usize,
    pub aprovacao_pct: f64,
    pub resultado: String, // aprovada | rejeitada | sem_quorum
}
impl ResultadoAssembleia {
    pub fn json(&self) -> String {
        let a = &self.assembleia;
        format!(
            "{{\"titulo\":{},\"data\":{},\"chamada\":{},\"quorum_minimo_pct\":{},\"presentes\":{},\"votos_favor\":{},\"votos_contra\":{},\"abstencoes\":{},\"elegiveis\":{},\"presentes_pct\":{},\"atingiu_quorum\":{},\"faltaram_para_quorum\":{},\"aprovacao_pct\":{},\"resultado\":{}}}",
            escapar(&a.titulo), escapar(&a.data), escapar(&a.chamada),
            fmt_num(a.quorum_minimo_pct), a.presentes, a.votos_favor,
            a.votos_contra, a.abstencoes, self.elegiveis,
            fmt_num(self.presentes_pct), self.atingiu_quorum,
            self.faltaram_para_quorum, fmt_num(self.aprovacao_pct),
            escapar(&self.resultado),
        )
    }
}

/// Simulação de quórum isolada (usada pela UI e pela CLI).
pub fn simular_quorum(
    elegiveis: usize,
    presentes: usize,
    quorum_minimo_pct: f64,
    favor: usize,
    contra: usize,
    abstencoes: usize,
) -> Result<ResultadoAssembleia, String> {
    if elegiveis == 0 {
        return Err("sem associados elegíveis".into());
    }
    if presentes > elegiveis {
        return Err("presentes passam dos elegíveis".into());
    }
    if favor + contra + abstencoes > presentes {
        return Err("votos + abstenções passam dos presentes".into());
    }
    if !(0.0..=100.0).contains(&quorum_minimo_pct) {
        return Err("quorum_minimo_pct fora de 0–100".into());
    }
    let presentes_pct = arred1(100.0 * presentes as f64 / elegiveis as f64);
    // mínimo de presentes: menor inteiro que alcança o percentual
    let minimo = (quorum_minimo_pct / 100.0 * elegiveis as f64).ceil() as usize;
    let atingiu = presentes >= minimo;
    let validos = favor + contra;
    let aprovacao = if validos > 0 {
        arred1(100.0 * favor as f64 / validos as f64)
    } else {
        0.0
    };
    let resultado = if !atingiu {
        "sem_quorum"
    } else if favor > contra {
        "aprovada"
    } else {
        "rejeitada"
    };
    Ok(ResultadoAssembleia {
        assembleia: Assembleia {
            titulo: "simulação".into(),
            data: String::new(),
            chamada: "primeira".into(),
            quorum_minimo_pct,
            presentes,
            votos_favor: favor,
            votos_contra: contra,
            abstencoes,
        },
        elegiveis,
        presentes_pct,
        atingiu_quorum: atingiu,
        faltaram_para_quorum: minimo.saturating_sub(presentes),
        aprovacao_pct: aprovacao,
        resultado: resultado.into(),
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct BeneficioUso {
    pub chave: String,
    pub rotulo: String,
    pub associados: usize,
    pub pct_dos_ativos: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Painel {
    pub entidade: String,
    pub referencia: String,
    pub total: usize,
    pub ativos: usize,
    pub em_dia: usize,
    pub em_atraso: usize,
    pub inadimplentes: usize,
    pub licenciados: usize,
    pub desligados: usize,
    pub elegiveis: usize,
    pub adimplencia_pct: f64,
    pub arrecadacao_prevista_centavos: i64,
    pub arrecadacao_realizada_centavos: i64,
    pub valor_em_atraso_centavos: i64,
    pub beneficios: Vec<BeneficioUso>,
    pub usos_totais: usize,
    pub ativos_que_usaram: usize,
    pub uso_pct: f64,
    pub situacoes: Vec<SituacaoAssociado>,
    pub assembleias: Vec<ResultadoAssembleia>,
    pub alertas: Vec<String>,
}

impl Painel {
    pub fn json(&self) -> String {
        let beneficios: Vec<String> = self
            .beneficios
            .iter()
            .map(|b| {
                format!(
                    "{{\"chave\":{},\"rotulo\":{},\"associados\":{},\"pct_dos_ativos\":{}}}",
                    escapar(&b.chave),
                    escapar(&b.rotulo),
                    b.associados,
                    fmt_num(b.pct_dos_ativos)
                )
            })
            .collect();
        let situacoes: Vec<String> = self.situacoes.iter().map(|s| s.json()).collect();
        let assembleias: Vec<String> = self.assembleias.iter().map(|a| a.json()).collect();
        format!(
            "{{\"entidade\":{},\"referencia\":{},\"total\":{},\"ativos\":{},\"em_dia\":{},\"em_atraso\":{},\"inadimplentes\":{},\"licenciados\":{},\"desligados\":{},\"elegiveis\":{},\"adimplencia_pct\":{},\"arrecadacao_prevista_centavos\":{},\"arrecadacao_realizada_centavos\":{},\"valor_em_atraso_centavos\":{},\"beneficios\":[{}],\"usos_totais\":{},\"ativos_que_usaram\":{},\"uso_pct\":{},\"associados\":[{}],\"assembleias\":[{}],\"alertas\":{}}}",
            escapar(&self.entidade), escapar(&self.referencia), self.total,
            self.ativos, self.em_dia, self.em_atraso, self.inadimplentes,
            self.licenciados, self.desligados, self.elegiveis,
            fmt_num(self.adimplencia_pct), self.arrecadacao_prevista_centavos,
            self.arrecadacao_realizada_centavos, self.valor_em_atraso_centavos,
            beneficios.join(","), self.usos_totais, self.ativos_que_usaram,
            fmt_num(self.uso_pct), situacoes.join(","), assembleias.join(","),
            lista_textos(&self.alertas),
        )
    }
}

pub fn analisar(dados: &Dados, referencia: &str) -> Result<Painel, String> {
    let ref_meses = meses_do_ano_mes(referencia)?;
    let mut situacoes = Vec::new();
    for a in &dados.associados {
        let atraso = ref_meses - meses_do_ano_mes(&a.ultima_contribuicao)?;
        if atraso < 0 {
            return Err(format!(
                "{}: última contribuição ({}) depois da referência ({referencia})",
                a.nome, a.ultima_contribuicao
            ));
        }
        let situacao = match a.status.as_str() {
            "licenciado" => "licenciado",
            "desligado" => "desligado",
            _ if atraso == 0 => "em_dia",
            _ if atraso == 1 => "atraso",
            _ => "inadimplente",
        }
        .to_string();
        let elegivel = a.status == "ativo" && atraso <= 1;
        let valor_atraso = if a.status == "ativo" {
            atraso * a.mensalidade_centavos
        } else {
            0
        };
        let anos = arred1((ref_meses - meses_do_ano_mes(&a.admissao)?) as f64 / 12.0);
        situacoes.push(SituacaoAssociado {
            associado: a.clone(),
            meses_atraso: atraso,
            situacao,
            elegivel,
            valor_em_atraso_centavos: valor_atraso,
            anos_de_casa: anos,
        });
    }
    let conta = |s: &str| situacoes.iter().filter(|x| x.situacao == s).count();
    let ativos = situacoes
        .iter()
        .filter(|x| x.associado.status == "ativo")
        .count();
    let em_dia = conta("em_dia");
    let elegiveis = situacoes.iter().filter(|x| x.elegivel).count();
    let prevista: i64 = situacoes
        .iter()
        .filter(|x| x.associado.status == "ativo")
        .map(|x| x.associado.mensalidade_centavos)
        .sum();
    let realizada: i64 = situacoes
        .iter()
        .filter(|x| x.situacao == "em_dia")
        .map(|x| x.associado.mensalidade_centavos)
        .sum();
    let em_atraso_valor: i64 = situacoes.iter().map(|x| x.valor_em_atraso_centavos).sum();

    // benefícios: catálogo (ou o que aparecer), só entre ativos
    let mut chaves = dados.beneficios_catalogo.clone();
    if chaves.is_empty() {
        for s in &situacoes {
            for b in &s.associado.beneficios_usados {
                if !chaves.contains(b) {
                    chaves.push(b.clone());
                }
            }
        }
        chaves.sort();
    }
    let mut beneficios: Vec<BeneficioUso> = chaves
        .iter()
        .map(|chave| {
            let n = situacoes
                .iter()
                .filter(|x| {
                    x.associado.status == "ativo" && x.associado.beneficios_usados.contains(chave)
                })
                .count();
            BeneficioUso {
                chave: chave.clone(),
                rotulo: rotulo_beneficio(chave),
                associados: n,
                pct_dos_ativos: if ativos > 0 {
                    arred1(100.0 * n as f64 / ativos as f64)
                } else {
                    0.0
                },
            }
        })
        .collect();
    beneficios.sort_by(|a, b| b.associados.cmp(&a.associados).then(a.chave.cmp(&b.chave)));
    let usos_totais: usize = beneficios.iter().map(|b| b.associados).sum();
    let ativos_que_usaram = situacoes
        .iter()
        .filter(|x| x.associado.status == "ativo" && !x.associado.beneficios_usados.is_empty())
        .count();

    let mut assembleias = Vec::new();
    for a in &dados.assembleias {
        let mut r = simular_quorum(
            elegiveis,
            a.presentes,
            a.quorum_minimo_pct,
            a.votos_favor,
            a.votos_contra,
            a.abstencoes,
        )
        .map_err(|e| format!("assembleia {:?}: {e}", a.titulo))?;
        r.assembleia = a.clone();
        assembleias.push(r);
    }

    let mut alertas = Vec::new();
    let mut inadimplentes: Vec<&SituacaoAssociado> = situacoes
        .iter()
        .filter(|x| x.situacao == "inadimplente")
        .collect();
    inadimplentes.sort_by(|a, b| b.meses_atraso.cmp(&a.meses_atraso));
    for x in &inadimplentes {
        alertas.push(format!(
            "{} (matrícula {}) está inadimplente há {} meses — {} em atraso",
            x.associado.nome,
            x.associado.matricula,
            x.meses_atraso,
            fmt_reais(x.valor_em_atraso_centavos)
        ));
    }
    for r in &assembleias {
        if !r.atingiu_quorum {
            alertas.push(format!(
                "assembleia {:?} não atingiu o quórum: {} de {} elegíveis ({}%), faltaram {}",
                r.assembleia.titulo,
                r.assembleia.presentes,
                r.elegiveis,
                fmt1(r.presentes_pct),
                r.faltaram_para_quorum
            ));
        }
    }
    for b in &beneficios {
        if b.associados == 0 {
            alertas.push(format!(
                "benefício {:?} sem nenhum uso entre os ativos",
                b.rotulo
            ));
        }
    }

    Ok(Painel {
        entidade: dados.entidade.clone(),
        referencia: referencia.to_string(),
        total: dados.associados.len(),
        ativos,
        em_dia,
        em_atraso: conta("atraso"),
        inadimplentes: conta("inadimplente"),
        licenciados: conta("licenciado"),
        desligados: conta("desligado"),
        elegiveis,
        adimplencia_pct: if ativos > 0 {
            arred1(100.0 * em_dia as f64 / ativos as f64)
        } else {
            0.0
        },
        arrecadacao_prevista_centavos: prevista,
        arrecadacao_realizada_centavos: realizada,
        valor_em_atraso_centavos: em_atraso_valor,
        beneficios,
        usos_totais,
        ativos_que_usaram,
        uso_pct: if ativos > 0 {
            arred1(100.0 * ativos_que_usaram as f64 / ativos as f64)
        } else {
            0.0
        },
        situacoes,
        assembleias,
        alertas,
    })
}

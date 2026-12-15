use ara564::exemplo::{demo_json, ASSOCIACAO_JSON};
use ara564::grafico::grafico_svg;
use ara564::json;
use ara564::nucleo::{
    analisar, dados_do_json, fmt_reais, meses_do_ano_mes, simular_quorum, REFERENCIA_DEMO,
};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

fn painel_demo() -> ara564::nucleo::Painel {
    let dados = dados_do_json(&json::analisar(ASSOCIACAO_JSON).unwrap()).unwrap();
    analisar(&dados, REFERENCIA_DEMO).unwrap()
}

#[test]
fn meses_e_reais() {
    assert_eq!(
        meses_do_ano_mes("2026-12").unwrap() - meses_do_ano_mes("2026-08").unwrap(),
        4
    );
    assert_eq!(
        meses_do_ano_mes("2027-01").unwrap() - meses_do_ano_mes("2026-12").unwrap(),
        1
    );
    assert!(meses_do_ano_mes("12/2026").is_err());
    assert!(meses_do_ano_mes("2026-13").is_err());
    assert_eq!(fmt_reais(65250), "R$ 652,50");
    assert_eq!(fmt_reais(123456), "R$ 1.234,56");
    assert_eq!(fmt_reais(0), "R$ 0,00");
}

#[test]
fn painel_da_demo_associados() {
    let p = painel_demo();
    assert_eq!((p.total, p.ativos), (18, 16));
    assert_eq!((p.em_dia, p.em_atraso, p.inadimplentes), (12, 2, 2));
    assert_eq!((p.licenciados, p.desligados), (1, 1));
    assert_eq!(p.elegiveis, 14);
    assert_eq!(p.adimplencia_pct, 75.0);
    assert_eq!(p.arrecadacao_prevista_centavos, 65250);
    assert_eq!(p.arrecadacao_realizada_centavos, 49500);
    assert_eq!(p.valor_em_atraso_centavos, 38250);
    let maria = &p.situacoes[0];
    assert_eq!(maria.situacao, "em_dia");
    assert!(maria.elegivel);
    assert_eq!(maria.anos_de_casa, 7.8);
    let eduardo = p
        .situacoes
        .iter()
        .find(|s| s.associado.matricula == "1014")
        .unwrap();
    assert_eq!(eduardo.situacao, "inadimplente");
    assert_eq!(eduardo.meses_atraso, 4);
    assert_eq!(eduardo.valor_em_atraso_centavos, 18000);
    assert!(!eduardo.elegivel);
}

#[test]
fn beneficios_da_demo() {
    let p = painel_demo();
    let ranking: Vec<(&str, usize)> = p
        .beneficios
        .iter()
        .map(|b| (b.chave.as_str(), b.associados))
        .collect();
    assert_eq!(
        ranking,
        vec![
            ("clube", 7),
            ("cursos", 7),
            ("convenio_saude", 6),
            ("juridico", 4),
            ("auxilio_funeral", 1),
        ]
    );
    assert_eq!(p.beneficios[0].pct_dos_ativos, 43.8);
    assert_eq!(p.usos_totais, 25);
    assert_eq!(p.ativos_que_usaram, 14);
    assert_eq!(p.uso_pct, 87.5);
}

#[test]
fn assembleias_da_demo() {
    let p = painel_demo();
    assert_eq!(p.assembleias.len(), 3);
    let orcamento = &p.assembleias[0];
    assert_eq!(orcamento.presentes_pct, 78.6);
    assert!(orcamento.atingiu_quorum);
    assert_eq!(orcamento.aprovacao_pct, 80.0);
    assert_eq!(orcamento.resultado, "aprovada");
    let estatuto = &p.assembleias[1];
    assert_eq!(estatuto.presentes_pct, 50.0);
    assert!(!estatuto.atingiu_quorum);
    assert_eq!(estatuto.faltaram_para_quorum, 3);
    assert_eq!(estatuto.resultado, "sem_quorum");
    let convenio = &p.assembleias[2];
    assert_eq!(convenio.presentes_pct, 42.9);
    assert_eq!(convenio.resultado, "aprovada");
    assert_eq!(convenio.aprovacao_pct, 83.3);
    // 2 inadimplentes + 1 assembleia sem quórum
    assert_eq!(p.alertas.len(), 3);
    assert!(p.alertas[0].contains("Eduardo Martins"));
}

#[test]
fn quorum_limites_e_erros() {
    // exatamente no mínimo: 7 de 14 = 50%
    let r = simular_quorum(14, 7, 50.0, 4, 3, 0).unwrap();
    assert!(r.atingiu_quorum);
    assert_eq!(r.resultado, "aprovada");
    // empate com quórum = rejeitada
    let r = simular_quorum(14, 8, 50.0, 4, 4, 0).unwrap();
    assert_eq!(r.resultado, "rejeitada");
    assert_eq!(r.aprovacao_pct, 50.0);
    assert!(simular_quorum(14, 15, 50.0, 1, 0, 0).is_err());
    assert!(simular_quorum(14, 5, 50.0, 4, 3, 0).is_err());
    assert!(simular_quorum(0, 0, 50.0, 0, 0, 0).is_err());
    assert!(simular_quorum(14, 5, 120.0, 1, 0, 0).is_err());
}

#[test]
fn dados_invalidos_sao_erro() {
    let base = |associados: &str| {
        json::analisar(&format!(
            "{{\"entidade\":\"X\",\"referencia\":\"2026-12\",\"beneficios_catalogo\":[\"clube\"],\"associados\":[{associados}],\"assembleias\":[]}}"
        ))
        .unwrap()
    };
    let um = r#"{"nome":"Ana","matricula":"1","categoria":"efetivo","status":"ativo","admissao":"2020-01","ultima_contribuicao":"2026-12","mensalidade_centavos":4500,"beneficios_usados":["clube"]}"#;
    // matrícula duplicada
    assert!(dados_do_json(&base(&format!("{um},{um}"))).is_err());
    // benefício fora do catálogo
    let fora = um.replace("\"clube\"", "\"piscina\"");
    assert!(dados_do_json(&base(&fora)).is_err());
    // categoria desconhecida
    let cat = um.replace("efetivo", "honorario");
    assert!(dados_do_json(&base(&cat)).is_err());
    // última contribuição depois da referência
    let futura = um.replace("2026-12", "2027-02");
    let dados = dados_do_json(&base(&futura)).unwrap();
    assert!(analisar(&dados, "2026-12").is_err());
    // votos acima dos presentes
    let v = json::analisar(
        r#"{"entidade":"X","referencia":"2026-12","associados":[],"assembleias":[{"titulo":"A","data":"2026-12-01","quorum_minimo_pct":50,"presentes":3,"votos_favor":3,"votos_contra":1}]}"#,
    )
    .unwrap();
    assert!(dados_do_json(&v).is_err());
}

#[test]
fn json_parser_e_escape() {
    let v = json::analisar(r#"{"a":[1,2.5,"xç\n",true,null],"b":{"c":"d"}}"#).unwrap();
    assert_eq!(v.get("b").unwrap().get("c").unwrap().texto(), Some("d"));
    assert_eq!(json::escapar("a\"b\nç"), "\"a\\\"b\\nç\"");
    assert!(json::analisar("{invalido").is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(demo_json(), demo_json());
    assert!(demo_json().contains("\"adimplencia_pct\":75"));
    assert!(demo_json().contains("\"elegiveis\":14"));
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    let asset = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg"))
        .unwrap();
    assert_eq!(svg, asset);
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

fn post(porta: u16, rota: &str, corpo: &str) -> String {
    requisicao(
        porta,
        &format!(
            "POST {rota} HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            corpo.len(),
            corpo
        ),
    )
}

#[test]
fn servidor_health_demo_e_post() {
    let porta = 15640;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara564"))
        .args(["serve", &porta.to_string()])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let _servidor = Servidor(filho);
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            health = requisicao(
                porta,
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("200 OK"), "health: {health}");
    assert!(
        health.contains("{\"ok\":true,\"agente\":\"ara564\",\"porta\":5640}"),
        "health: {health}"
    );

    let pagina = requisicao(
        porta,
        "GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(pagina.contains("CARTEIRA DE ASSOCIADO"));
    assert!(pagina.contains("Simulador de quórum"));

    let demo = requisicao(
        porta,
        "GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(demo.contains("\"inadimplentes\":2"));

    let painel = post(porta, "/api/painel", ASSOCIACAO_JSON);
    assert!(
        painel.contains("\"adimplencia_pct\":75"),
        "painel: {painel}"
    );
    assert!(painel.contains("\"resultado\":\"sem_quorum\""));

    let quorum = post(
        porta,
        "/api/quorum",
        r#"{"elegiveis":14,"presentes":7,"quorum_minimo_pct":66.7,"votos_favor":6,"votos_contra":1,"abstencoes":0}"#,
    );
    assert!(
        quorum.contains("\"resultado\":\"sem_quorum\""),
        "quorum: {quorum}"
    );
    assert!(quorum.contains("\"faltaram_para_quorum\":3"));

    let invalido = post(porta, "/api/painel", "{\"entidade\":\"X\"}");
    assert!(invalido.contains("400"), "invalido: {invalido}");

    let nada = requisicao(
        porta,
        "GET /api/nada HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(nada.contains("404"));
}

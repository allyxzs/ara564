//! Dados da demo = `exemplo/associacao.json` (embutido na compilação),
//! para a demonstração ser determinística e 100% offline.

use crate::json;
use crate::nucleo::{analisar, dados_do_json, REFERENCIA_DEMO};

pub const ASSOCIACAO_JSON: &str = include_str!("../exemplo/associacao.json");

/// JSON completo da demo: o painel inteiro da entidade fictícia.
pub fn demo_json() -> String {
    let dados = dados_do_json(&json::analisar(ASSOCIACAO_JSON).expect("exemplo válido"))
        .expect("dados da demo");
    analisar(&dados, REFERENCIA_DEMO)
        .expect("painel da demo")
        .json()
}

//! Gráfico SVG do uso dos benefícios coletivos da demo, gerado pelo
//! próprio código do agente (determinístico byte a byte).

use crate::json;
use crate::nucleo::{analisar, dados_do_json, fmt1, REFERENCIA_DEMO};

pub fn grafico_svg() -> String {
    let dados =
        dados_do_json(&json::analisar(crate::exemplo::ASSOCIACAO_JSON).expect("exemplo válido"))
            .expect("dados da demo");
    let painel = analisar(&dados, REFERENCIA_DEMO).expect("painel da demo");
    let maior = painel
        .beneficios
        .iter()
        .map(|b| b.associados)
        .max()
        .unwrap_or(1)
        .max(1);
    let cores = ["#1d5c3f", "#2e7d54", "#b8860b", "#274e7d", "#8c2f2f"];
    let mut svg = String::new();
    svg.push_str(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"380\" \
         viewBox=\"0 0 820 380\">\n",
    );
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#f7f2df\"/>\n");
    svg.push_str(
        "<rect x=\"10\" y=\"10\" width=\"800\" height=\"360\" fill=\"none\" \
         stroke=\"#1d5c3f\" stroke-width=\"3\"/>\n",
    );
    svg.push_str(
        "<rect x=\"18\" y=\"18\" width=\"784\" height=\"344\" fill=\"none\" \
         stroke=\"#b8860b\" stroke-width=\"1\" stroke-dasharray=\"5 4\"/>\n",
    );
    svg.push_str(
        "<text x=\"410\" y=\"48\" text-anchor=\"middle\" \
         font-family=\"Georgia,serif\" font-size=\"22\" font-weight=\"bold\" \
         fill=\"#173d2a\">ARA 564 Sindicatos &amp; Associações — benefícios usados</text>\n",
    );
    svg.push_str(&format!(
        "<text x=\"410\" y=\"72\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"13\" fill=\"#5c5a3a\">{} associados ativos · {} em dia ({}%) · \
         {} usos de benefícios · gerado pelo próprio código</text>\n",
        painel.ativos,
        painel.em_dia,
        fmt1(painel.adimplencia_pct),
        painel.usos_totais
    ));
    for (i, b) in painel.beneficios.iter().enumerate() {
        let y = 100 + i * 50;
        let largura = 430.0 * b.associados as f64 / maior as f64;
        svg.push_str(&format!(
            "<text x=\"232\" y=\"{}\" text-anchor=\"end\" font-family=\"Georgia,serif\" \
             font-size=\"16\" fill=\"#173d2a\">{}</text>\n",
            y + 22,
            b.rotulo
        ));
        svg.push_str(&format!(
            "<rect x=\"244\" y=\"{y}\" width=\"{largura:.1}\" height=\"32\" rx=\"4\" \
             fill=\"{}\"/>\n",
            cores[i % cores.len()]
        ));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"16\" \
             font-weight=\"bold\" fill=\"#173d2a\">{} ({}%)</text>\n",
            254.0 + largura,
            y + 22,
            b.associados,
            fmt1(b.pct_dos_ativos)
        ));
    }
    svg.push_str(&format!(
        "<text x=\"410\" y=\"356\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"12\" fill=\"#5c5a3a\">quantos associados ativos usaram cada benefício \
         · referência {}</text>\n",
        painel.referencia
    ));
    svg.push_str("</svg>\n");
    svg
}

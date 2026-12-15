//! UI-objeto do ARA 564: uma carteira de associado plastificada e
//! carimbada — frente com foto, campos datilografados, selo dourado,
//! código de barras e o carimbo de tinta (EM DIA / INADIMPLENTE);
//! verso com os carimbos dos benefícios usados. Servidor HTTP mínimo
//! só com stdlib, apenas em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::demo_json;
use crate::json::{self, escapar};
use crate::nucleo::{analisar, dados_do_json, simular_quorum};

pub const PORTA_PADRAO: u16 = 5640;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 564 — Sindicatos &amp; Associações · carteira de associado</title>
<style>
*{box-sizing:border-box}
body{margin:0;min-height:100vh;padding:28px 14px 46px;color:#f2ecd8;
font-family:Georgia,'Times New Roman',serif;
background:radial-gradient(ellipse at 50% 18%,#33523f,#1c2f24 78%)}
h1{text-align:center;margin:0;font-size:30px;letter-spacing:1px}
.sub{text-align:center;margin:6px 0 22px;font-style:italic;color:#cfd8bd}
.carteira{max-width:780px;margin:0 auto;position:relative;color:#24301f;
background:linear-gradient(160deg,#fbf6e3,#f1e8c8 70%,#e9ddb4);
border-radius:22px;padding:0 0 18px;overflow:hidden;
box-shadow:0 22px 48px rgba(0,0,0,.55),inset 0 0 0 2px #c9b978,
inset 0 0 60px rgba(184,134,11,.18)}
.carteira:before{content:"";position:absolute;inset:10px;border:2px solid #1d5c3f;
border-radius:16px;pointer-events:none}
.carteira:after{content:"";position:absolute;inset:16px;
border:1px dashed #b8860b;border-radius:13px;pointer-events:none}
.faixa{background:linear-gradient(#1d5c3f,#16452f);color:#f7f2df;
padding:16px 34px 12px;display:flex;justify-content:space-between;
align-items:center;gap:16px}
.faixa .ent{font-variant:small-caps;letter-spacing:2px;font-weight:bold;font-size:19px}
.faixa .tipo{font-size:12px;letter-spacing:4px;color:#e8d98f}
.selo{flex:none;width:74px;height:74px;border-radius:50%;text-align:center;
background:radial-gradient(circle at 35% 30%,#f4dc8a,#c49a2c 65%,#96700f);
border:3px dashed #7a5c08;color:#5c4504;font-weight:bold;font-size:11px;
display:flex;flex-direction:column;justify-content:center;transform:rotate(8deg);
box-shadow:0 3px 8px rgba(0,0,0,.35)}
.selo b{font-size:20px;line-height:1}
.corpo{display:flex;gap:26px;padding:24px 38px 6px;position:relative;z-index:1}
.foto{flex:none;width:138px;height:172px;background:#dfe4d2;
border:2px solid #8a9a72;border-radius:6px;position:relative;overflow:hidden}
.foto:before{content:"";position:absolute;left:50%;top:26px;width:56px;height:56px;
margin-left:-28px;border-radius:50%;background:#7d8f66}
.foto:after{content:"";position:absolute;left:50%;top:92px;width:104px;height:80px;
margin-left:-52px;border-radius:52px 52px 0 0;background:#5d7050}
.foto span{position:absolute;left:0;right:0;bottom:4px;text-align:center;
font-size:10px;letter-spacing:2px;color:#44543a;z-index:1}
.campos{flex:1;font-family:'Courier New',monospace}
.campo{border-bottom:1px dotted #9aa583;padding:5px 2px;font-size:15px}
.campo small{display:block;font-family:Georgia,serif;font-size:10px;
letter-spacing:3px;color:#6d7a55;text-transform:uppercase}
.campo .nome{font-size:21px;font-weight:bold;letter-spacing:1px}
.carimbo{position:absolute;right:44px;bottom:64px;z-index:2;pointer-events:none;
font-family:'Courier New',monospace;font-weight:bold;font-size:24px;
letter-spacing:3px;padding:4px 16px;border:4px double currentColor;
border-radius:6px;transform:rotate(-9deg);opacity:.88;
text-shadow:0 0 1px currentColor}
.carimbo.verde{color:#1d6b45}.carimbo.vermelho{color:#a52a21}
.carimbo.azul{color:#274e7d}.carimbo.cinza{color:#5c5c50}
.rodape-cartao{display:flex;justify-content:space-between;align-items:flex-end;
padding:10px 38px 0;position:relative;z-index:1}
.barras{width:210px;height:38px;
background:repeating-linear-gradient(90deg,#24301f 0 2px,transparent 2px 5px,
#24301f 5px 9px,transparent 9px 12px,#24301f 12px 13px,transparent 13px 17px)}
.matricula{font-family:'Courier New',monospace;font-size:13px;letter-spacing:2px}
.assinatura{font-style:italic;font-size:19px;color:#33415e;
border-bottom:1px solid #9aa583;padding:0 26px 2px;transform:rotate(-2deg)}
.verso{display:none;padding:26px 38px 4px;position:relative;z-index:1}
.carteira.virada .frente{display:none}
.carteira.virada .verso{display:block}
.verso h2{margin:0 0 14px;font-variant:small-caps;letter-spacing:3px;
font-size:18px;color:#16452f}
.carimbos{display:flex;flex-wrap:wrap;gap:16px;min-height:118px}
.selo-beneficio{width:112px;height:112px;border-radius:50%;text-align:center;
border:3px double currentColor;display:flex;flex-direction:column;
justify-content:center;padding:8px;font-family:'Courier New',monospace;
font-weight:bold;font-size:13px;letter-spacing:1px;opacity:.9}
.selo-beneficio small{font-size:10px;letter-spacing:2px}
.sb0{color:#1d6b45;transform:rotate(-7deg)}.sb1{color:#274e7d;transform:rotate(5deg)}
.sb2{color:#8c5a10;transform:rotate(-3deg)}.sb3{color:#7d274e;transform:rotate(8deg)}
.sb4{color:#a52a21;transform:rotate(-6deg)}
.sem-uso{font-style:italic;color:#6d7a55}
.controles{max-width:780px;margin:18px auto 0;text-align:center}
button{font:inherit;cursor:pointer}
.virar{background:#e8d98f;color:#3d3205;border:2px solid #96700f;border-radius:22px;
padding:9px 24px;font-weight:bold;box-shadow:0 4px 10px rgba(0,0,0,.4)}
.fichario{max-width:780px;margin:16px auto 0;display:flex;flex-wrap:wrap;
gap:7px;justify-content:center}
.ficha{background:rgba(247,242,223,.12);color:#f2ecd8;border:1px solid #8fa583;
border-radius:14px;padding:5px 13px;font-size:13px}
.ficha.ativa{background:#f7f2df;color:#16452f;font-weight:bold}
.ficha .ponto{display:inline-block;width:8px;height:8px;border-radius:50%;
margin-right:6px}
.ata{max-width:780px;margin:26px auto 0;color:#24301f;border-radius:4px;
background:repeating-linear-gradient(#fdfaf0 0 29px,#e3ddc4 29px 30px);
padding:22px 34px 24px;box-shadow:0 14px 34px rgba(0,0,0,.45);
border-left:6px double #a52a21}
.ata h2{margin:14px 0 10px;font-variant:small-caps;letter-spacing:2px;
font-size:19px;color:#16452f}
.ata h2:first-child{margin-top:0}
.linha{display:flex;justify-content:space-between;gap:14px;padding:4px 2px;
border-bottom:1px dashed #c4bd9d;font-size:15px}
.barra{background:#e7e0c2;border:1px solid #b8b083;height:17px;border-radius:8px;
overflow:hidden;flex:1}.barra i{display:block;height:100%;background:#1d5c3f}
.beneficio{display:flex;align-items:center;gap:12px;padding:5px 2px;font-size:15px}
.beneficio .quem{width:210px}.beneficio b{width:92px;text-align:right}
table{width:100%;border-collapse:collapse;font-size:14px}
td,th{padding:6px 7px;border-bottom:1px dashed #c4bd9d;text-align:left}
.resultado{font-family:'Courier New',monospace;font-weight:bold;letter-spacing:1px}
.ok{color:#1d6b45}.ruim{color:#a52a21}
.alerta{color:#a52a21;font-size:15px;padding:4px 2px;
border-bottom:1px dashed #c4bd9d}
.simulador{display:grid;grid-template-columns:1fr 1fr;gap:8px 30px;font-size:15px}
.simulador label{display:block}
.simulador input{width:100%;accent-color:#1d5c3f}
.veredito{text-align:center;margin-top:14px;min-height:52px}
.veredito .carimbo{position:static;display:inline-block}
.rodape{text-align:center;color:#b9c4a4;margin-top:22px;font-size:13px;
font-style:italic}
@media(max-width:640px){.corpo{flex-direction:column}.simulador{grid-template-columns:1fr}
.carimbo{right:20px;bottom:110px}}
</style></head><body>
<h1>ARA 564 — Sindicatos &amp; Associações</h1>
<p class="sub">associados, assembleias e benefícios coletivos · 100% local</p>
<div class="carteira" id="carteira"><div id="cartao">tirando a carteira do bolso…</div></div>
<div class="controles"><button class="virar" id="virar">virar a carteira ↻</button></div>
<div class="fichario" id="fichario"></div>
<div class="ata" id="ata">abrindo o livro de atas…</div>
<p class="rodape">os dados são os da sua entidade, guardados nesta máquina —
nenhuma nuvem, nenhum cadastro externo</p>
<script>
let dados=null, atual=0;
const $=id=>document.getElementById(id);
const esc=s=>String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");
const pct=v=>String(v).replace(".",",")+"%";
const reais=c=>"R$ "+(c/100).toFixed(2).replace(".",",");
const CARIMBOS={em_dia:["EM DIA","verde"],atraso:["1 MÊS DE ATRASO","azul"],
inadimplente:["INADIMPLENTE","vermelho"],licenciado:["LICENCIADO","cinza"],
desligado:["DESLIGADO","cinza"]};
const CORES={em_dia:"#3fae6a",atraso:"#5b84b8",inadimplente:"#d05a4e",
licenciado:"#9a9a8c",desligado:"#9a9a8c"};
async function carregar(){
  dados=await (await fetch("/api/demo")).json();
  montarFichario(); mostrarCartao(); mostrarAta(); simular();
}
function montarFichario(){
  $("fichario").innerHTML=dados.associados.map((a,i)=>
    `<button class="ficha ${i===atual?"ativa":""}" data-i="${i}">
     <span class="ponto" style="background:${CORES[a.situacao]}"></span>${
     esc(a.nome.split(" ")[0])} ${esc(a.matricula)}</button>`).join("");
  document.querySelectorAll(".ficha").forEach(b=>b.onclick=()=>{
    atual=+b.dataset.i; montarFichario(); mostrarCartao();});
}
function mostrarCartao(){
  const a=dados.associados[atual];
  const [texto,cor]=CARIMBOS[a.situacao];
  const rotulos={juridico:"jurídico",clube:"clube",convenio_saude:"convênio de saúde",
    cursos:"cursos",auxilio_funeral:"auxílio funeral"};
  $("cartao").innerHTML=`
  <div class="faixa"><div><div class="ent">${esc(dados.entidade)}</div>
    <div class="tipo">CARTEIRA DE ASSOCIADO</div></div>
    <div class="selo"><span>ARA</span><b>564</b><span>desde ${esc(a.admissao.slice(0,4))}</span></div></div>
  <div class="frente"><div class="corpo">
    <div class="foto"><span>3 × 4</span></div>
    <div class="campos">
      <div class="campo"><small>nome do associado</small>
        <span class="nome">${esc(a.nome.toUpperCase())}</span></div>
      <div class="campo"><small>categoria</small>${esc(a.categoria)} ·
        ${String(a.anos_de_casa).replace(".",",")} anos de casa</div>
      <div class="campo"><small>mensalidade</small>${reais(a.mensalidade_centavos)}</div>
      <div class="campo"><small>última contribuição</small>${esc(a.ultima_contribuicao)}${
        a.meses_atraso?` (${a.meses_atraso} ${a.meses_atraso===1?"mês":"meses"} atrás)`:""}</div>
      <div class="campo"><small>direito a voto na assembleia</small>${
        a.elegivel?"sim — elegível":"não nesta referência"}</div>
    </div></div>
    <div class="carimbo ${cor}">${texto}</div>
    <div class="rodape-cartao">
      <div><div class="barras"></div>
        <div class="matricula">MATRÍCULA ${esc(a.matricula)} · REF ${esc(dados.referencia)}</div></div>
      <div class="assinatura">${esc(a.nome.split(" ")[0])} ${esc(a.nome.split(" ").slice(-1)[0])}</div>
    </div></div>
  <div class="verso"><h2>Benefícios usados — carimbos do verso</h2>
    <div class="carimbos">${a.beneficios_usados.length
      ? a.beneficios_usados.map((b,i)=>
        `<div class="selo-beneficio sb${i%5}"><small>BENEFÍCIO</small>${
          esc((rotulos[b]||b).toUpperCase())}<small>UTILIZADO</small></div>`).join("")
      : `<p class="sem-uso">nenhum carimbo ainda — o verso está em branco.</p>`}
    </div>
    <p class="sem-uso">carimbo de benefício é registro de uso, não promessa:
    confira as regras de cada convênio no estatuto da entidade.</p></div>`;
}
function mostrarAta(){
  const d=dados;
  $("ata").innerHTML=`
  <h2>Livro de atas — painel de ${esc(d.referencia)}</h2>
  <div class="linha"><span>associados ativos</span><b>${d.ativos} de ${d.total}</b></div>
  <div class="linha"><span>em dia / atraso de 1 mês / inadimplentes</span>
    <b>${d.em_dia} / ${d.em_atraso} / ${d.inadimplentes}</b></div>
  <div class="linha"><span>adimplência dos ativos</span><b>${pct(d.adimplencia_pct)}</b></div>
  <div class="linha"><span>elegíveis para assembleia</span><b>${d.elegiveis}</b></div>
  <div class="linha"><span>arrecadação do mês (realizada / prevista)</span>
    <b>${reais(d.arrecadacao_realizada_centavos)} / ${reais(d.arrecadacao_prevista_centavos)}</b></div>
  <div class="linha"><span>valor total em atraso</span>
    <b>${reais(d.valor_em_atraso_centavos)}</b></div>
  <h2>Benefícios coletivos usados</h2>
  ${d.beneficios.map(b=>`<div class="beneficio"><span class="quem">${esc(b.rotulo)}</span>
    <span class="barra"><i style="width:${b.pct_dos_ativos}%"></i></span>
    <b>${b.associados} (${pct(b.pct_dos_ativos)})</b></div>`).join("")}
  <div class="linha"><span>ativos que usaram ao menos um benefício</span>
    <b>${d.ativos_que_usaram} (${pct(d.uso_pct)}) · ${d.usos_totais} usos</b></div>
  <h2>Assembleias e quórum</h2>
  <table><tr><th>assembleia</th><th>presentes</th><th>quórum mín.</th>
  <th>votos</th><th>resultado</th></tr>
  ${d.assembleias.map(a=>`<tr><td>${esc(a.titulo)}<br><small>${esc(a.data)} ·
    ${esc(a.chamada)} chamada</small></td>
    <td>${a.presentes}/${a.elegiveis} (${pct(a.presentes_pct)})</td>
    <td>${pct(a.quorum_minimo_pct)}</td>
    <td>${a.votos_favor} a favor · ${a.votos_contra} contra · ${a.abstencoes} abst.</td>
    <td class="resultado ${a.resultado==="aprovada"?"ok":"ruim"}">${
      a.resultado.replace("_"," ").toUpperCase()}</td></tr>`).join("")}</table>
  <h2>Alertas da secretaria</h2>
  ${d.alertas.length?d.alertas.map(a=>`<div class="alerta">✎ ${esc(a)}</div>`).join("")
    :"<p>nenhum alerta — secretaria em dia.</p>"}
  <h2>Simulador de quórum</h2>
  <div class="simulador">
    <label>presentes: <b id="v-presentes"></b> de ${d.elegiveis} elegíveis
      <input type="range" id="s-presentes" min="0" max="${d.elegiveis}" value="11"></label>
    <label>quórum mínimo do estatuto: <b id="v-quorum"></b>
      <input type="range" id="s-quorum" min="0" max="100" step="0.1" value="50"></label>
    <label>votos a favor: <b id="v-favor"></b>
      <input type="range" id="s-favor" min="0" max="${d.elegiveis}" value="8"></label>
    <label>votos contra: <b id="v-contra"></b>
      <input type="range" id="s-contra" min="0" max="${d.elegiveis}" value="2"></label>
  </div>
  <div class="veredito" id="veredito"></div>`;
  ["presentes","quorum","favor","contra"].forEach(k=>
    $("s-"+k).oninput=simular);
}
async function simular(){
  if(!$("s-presentes"))return;
  const corpo={elegiveis:dados.elegiveis,
    presentes:+$("s-presentes").value,quorum_minimo_pct:+$("s-quorum").value,
    votos_favor:+$("s-favor").value,votos_contra:+$("s-contra").value,
    abstencoes:Math.max(0,+$("s-presentes").value-+$("s-favor").value-+$("s-contra").value)};
  $("v-presentes").textContent=corpo.presentes;
  $("v-quorum").textContent=pct(corpo.quorum_minimo_pct);
  $("v-favor").textContent=corpo.votos_favor;
  $("v-contra").textContent=corpo.votos_contra;
  const r=await (await fetch("/api/quorum",{method:"POST",
    headers:{"Content-Type":"application/json"},
    body:JSON.stringify(corpo)})).json();
  if(r.erro){$("veredito").innerHTML=
    `<span class="carimbo vermelho">${esc(r.erro).toUpperCase()}</span>`;return;}
  const [texto,cor]=r.resultado==="aprovada"?["APROVADA","verde"]
    :r.resultado==="rejeitada"?["REJEITADA","azul"]:["SEM QUÓRUM","vermelho"];
  $("veredito").innerHTML=`<span class="carimbo ${cor}">${texto}</span>
   <div>${r.presentes}/${r.elegiveis} presentes (${pct(r.presentes_pct)}) ·
   aprovação de ${pct(r.aprovacao_pct)} dos votos válidos${
   r.faltaram_para_quorum?` · faltaram ${r.faltaram_para_quorum} para o quórum`:""}</div>`;
}
$("virar").onclick=()=>$("carteira").classList.toggle("virada");
carregar();
</script></body></html>
"##;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = if codigo == 200 {
        "200 OK"
    } else if codigo == 404 {
        "404 Not Found"
    } else {
        "400 Bad Request"
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn erro_json(stream: &mut std::net::TcpStream, e: &str) {
    responder(
        stream,
        400,
        "application/json; charset=utf-8",
        &format!("{{\"erro\":{}}}", escapar(e)),
    );
}

fn tratar(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    let mut corpo_inicio = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if corpo_inicio.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        corpo_inicio = Some(pos + 4);
                        let cabecalhos = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(inicio) = corpo_inicio {
                    if buf.len() >= inicio + tamanho_corpo {
                        break;
                    }
                }
                if buf.len() > 2_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf);
    let mut partes = texto.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes
        .next()
        .unwrap_or("/")
        .split('?')
        .next()
        .unwrap_or("/");
    let corpo = corpo_inicio.map(|i| &texto[i..]).unwrap_or("");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara564\",\"porta\":5640}",
        ),
        ("GET", "/api/demo") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &demo_json(),
        ),
        ("POST", "/api/painel") => {
            let resultado = json::analisar(corpo).and_then(|v| {
                let referencia = v
                    .get("referencia")
                    .and_then(|x| x.texto())
                    .map(str::to_string);
                let dados = dados_do_json(&v)?;
                let referencia = referencia.unwrap_or_else(|| dados.referencia.clone());
                analisar(&dados, &referencia)
            });
            match resultado {
                Ok(painel) => responder(
                    &mut stream,
                    200,
                    "application/json; charset=utf-8",
                    &painel.json(),
                ),
                Err(e) => erro_json(&mut stream, &e),
            }
        }
        ("POST", "/api/quorum") => match json::analisar(corpo) {
            Ok(v) => {
                let num = |chave: &str| v.get(chave).and_then(|x| x.numero()).unwrap_or(0.0);
                match simular_quorum(
                    num("elegiveis") as usize,
                    num("presentes") as usize,
                    num("quorum_minimo_pct"),
                    num("votos_favor") as usize,
                    num("votos_contra") as usize,
                    num("abstencoes") as usize,
                ) {
                    Ok(r) => responder(
                        &mut stream,
                        200,
                        "application/json; charset=utf-8",
                        &r.json(),
                    ),
                    Err(e) => erro_json(&mut stream, &e),
                }
            }
            Err(e) => erro_json(&mut stream, &e),
        },
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 564 Sindicatos & Associações em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(stream) => {
                std::thread::spawn(move || tratar(stream));
            }
            Err(_) => break,
        }
    }
    Ok(())
}

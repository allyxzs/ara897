//! UI-objeto do ARA 897: galeria branca minimalista — parede branca,
//! uma cadeira no centro, relógio de parede e os atos como fichas
//! pregadas na parede. Ajustar duração/consentimento recalcula via API.

use crate::nucleo;
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 897 · Performance Art — galeria branca</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#e9e9e7;color:#111;
font-family:Georgia,'Times New Roman',serif;padding:18px}
.galeria{max-width:1060px;margin:0 auto;background:#fdfdfc;border:1px solid #cfcfc9;
box-shadow:0 18px 40px #0002;padding:26px 30px 0;position:relative;overflow:hidden}
.placa{display:flex;justify-content:space-between;align-items:baseline;gap:16px;flex-wrap:wrap}
.placa h1{margin:0;font-size:27px;font-weight:normal;letter-spacing:.5px}
.placa .sub{color:#666;font-style:italic;font-size:14px}
.parede{position:relative;margin-top:8px;min-height:330px}
.relogio{position:absolute;right:26px;top:6px;width:132px;height:132px}
.cadeira{position:absolute;left:50%;bottom:44px;transform:translateX(-50%);width:150px}
.chao{position:absolute;left:-30px;right:-30px;bottom:0;height:44px;
background:linear-gradient(180deg,#efefec,#e2e2de);border-top:2px solid #d8d8d2}
.fichas{display:flex;gap:14px;flex-wrap:wrap;max-width:700px;padding:18px 0 70px}
.ficha{background:#fff;border:1px solid #d9d9d3;width:204px;padding:12px 13px 11px;
box-shadow:0 6px 14px #0001;position:relative}
.ficha:before{content:"";position:absolute;top:-6px;left:50%;width:11px;height:11px;
border-radius:50%;background:#c8102e;box-shadow:inset -2px -2px 3px #0006}
.ficha:nth-child(odd){transform:rotate(-.7deg)}.ficha:nth-child(even){transform:rotate(.6deg)}
.ficha h3{margin:2px 0 4px;font-size:16px;font-weight:normal}
.ficha .hora{font-size:13px;color:#c8102e;letter-spacing:.4px}
.ficha p{font-size:12.5px;color:#444;line-height:1.45;margin:6px 0;min-height:54px}
.ficha label{display:block;font-size:12px;color:#555;margin-top:7px}
.ficha input[type=number]{width:58px;font:inherit;padding:3px 5px;border:1px solid #bbb}
.ficha select{font:inherit;font-size:12.5px;padding:3px;border:1px solid #bbb;background:#fff}
.etiqueta{border-top:1px solid #ddd;padding:14px 2px;font-size:15px;line-height:1.55}
.etiqueta .erro{color:#c8102e}.etiqueta .alerta{color:#8a6d00}
.controles{display:flex;gap:16px;flex-wrap:wrap;align-items:end;padding:4px 2px 20px}
.controles label{font-size:13px;color:#555;display:flex;flex-direction:column;gap:4px}
.controles input{font:inherit;padding:6px;border:1px solid #bbb;background:#fff}
button{background:#111;color:#fff;border:0;padding:11px 20px;font:inherit;cursor:pointer;
letter-spacing:1px}
button:hover{background:#c8102e}
.rodape{color:#777;font-size:13px;font-style:italic;padding:0 2px 22px;line-height:1.5}
</style></head><body>
<div class="galeria">
 <div class="placa"><h1 id="titulo">Performance Art · ARA 897</h1>
 <span class="sub">galeria branca · 127.0.0.1:8970 · a ação, o relógio e o registro</span></div>
 <div class="parede">
  <svg class="relogio" viewBox="0 0 132 132" aria-label="relógio de parede">
   <circle cx="66" cy="66" r="62" fill="#fff" stroke="#111" stroke-width="5"/>
   <g stroke="#111" stroke-width="3">
    <line x1="66" y1="10" x2="66" y2="20"/><line x1="66" y1="112" x2="66" y2="122"/>
    <line x1="10" y1="66" x2="20" y2="66"/><line x1="112" y1="66" x2="122" y2="66"/></g>
   <line id="ponteiro-hora" x1="66" y1="66" x2="66" y2="34" stroke="#111" stroke-width="6" stroke-linecap="round"/>
   <line id="ponteiro-min" x1="66" y1="66" x2="66" y2="18" stroke="#c8102e" stroke-width="4" stroke-linecap="round"/>
   <circle cx="66" cy="66" r="5" fill="#111"/>
  </svg>
  <div class="fichas" id="fichas"></div>
  <svg class="cadeira" viewBox="0 0 150 170" aria-label="cadeira vazia no centro da galeria">
   <g stroke="#111" stroke-width="6" fill="none" stroke-linecap="round">
    <path d="M38 12 V92"/><path d="M112 12 V92"/>
    <path d="M38 34 H112"/><path d="M38 58 H112"/>
    <path d="M26 96 H124"/><path d="M34 96 L28 162"/><path d="M116 96 L122 162"/>
    <path d="M31 132 H119" stroke-width="4"/></g>
  </svg>
  <div class="chao"></div>
 </div>
 <div class="etiqueta" id="etiqueta">abrindo a galeria…</div>
 <div class="controles">
  <label>início <input id="inicio" type="time" value="19:00"></label>
  <label>pausa entre atos (min) <input id="pausa" type="number" min="0" max="60" value="5" style="width:76px"></label>
  <button id="recalcular">RECALCULAR O SCORE</button>
 </div>
 <div class="rodape">Cada ficha é um ato: mude a duração, o registro ou o consentimento e recalcule — o relógio da parede passa a marcar o fim previsto, e foto/vídeo do público sem consentimento aparece como erro na etiqueta. Registro de pessoas só com autorização; esta página organiza a ação, não substitui as regras do espaço nem orientação de segurança.</div>
</div>
<script>
const $=id=>document.getElementById(id);
let score=null;
function desenhar(dados){
  score=dados.score; const a=dados.analise;
  $("titulo").textContent=score.titulo+" · ARA 897";
  $("inicio").value=score.inicio; $("pausa").value=score.pausa_min;
  $("fichas").innerHTML=score.atos.map((ato,i)=>{
    const item=a.cronograma[i]||{inicio:"--:--",fim:"--:--"};
    const regs=["foto","video","relato","audio","nenhum"].map(r=>
      `<option value="${r}" ${r===ato.registro?"selected":""}>${r}</option>`).join("");
    return `<div class="ficha"><div class="hora">${item.inicio}–${item.fim}</div>
     <h3>${i+1}. ${ato.titulo}</h3><p>${ato.instrucao}</p>
     <label>duração (min) <input type="number" min="0" max="600" id="dur-${i}" value="${ato.duracao_min}"></label>
     <label>registro <select id="reg-${i}">${regs}</select> de ${ato.alvo_registro}</label>
     <label><input type="checkbox" id="cons-${i}" ${ato.consentimento_obtido?"checked":""}>
      consentimento obtido</label></div>`;
  }).join("");
  const [h,m]=a.fim.split(":").map(Number);
  $("ponteiro-hora").setAttribute("transform",`rotate(${((h%12)+m/60)*30} 66 66)`);
  $("ponteiro-min").setAttribute("transform",`rotate(${m*6} 66 66)`);
  let txt=`<b>${score.titulo}</b> — ${score.atos.length} atos, ${a.total_min} min no total `+
    `(${a.total_atos_min} de atos + ${a.total_pausas_min} de pausas), das ${score.inicio} às <b>${a.fim}</b>.`;
  if(a.erros.length) txt+=`<div class="erro">Erros: ${a.erros.join(" · ")}</div>`;
  if(a.alertas.length) txt+=`<div class="alerta">Alertas: ${a.alertas.join(" · ")}</div>`;
  if(!a.erros.length&&!a.alertas.length) txt+=` Sem erros nem alertas: score pronto para a parede.`;
  $("etiqueta").innerHTML=txt;
}
async function recalcular(){
  score.inicio=$("inicio").value||"19:00";
  score.pausa_min=+$("pausa").value||0;
  score.atos.forEach((ato,i)=>{
    ato.duracao_min=+$("dur-"+i).value||0;
    ato.registro=$("reg-"+i).value;
    ato.consentimento_obtido=$("cons-"+i).checked;
  });
  const r=await fetch("/api/roteiro",{method:"POST",
    headers:{"Content-Type":"application/json"},body:JSON.stringify(score)});
  desenhar(await r.json());
}
$("recalcular").onclick=recalcular;
(async()=>{ desenhar(await (await fetch("/api/demo")).json()); })();
</script></body></html>
"##;

/// Roteador puro (testável sem socket): (status, tipo, corpo).
pub fn tratar(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara897\",\"porta\":8970}".into(),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            nucleo::analise_json(&nucleo::demo()),
        ),
        ("POST", "/api/roteiro") => match nucleo::score_de_json(corpo) {
            Ok(s) => (200, "application/json; charset=utf-8", nucleo::analise_json(&s)),
            Err(e) => (400, "application/json; charset=utf-8",
                       format!("{{\"erro\":\"{}\"}}", nucleo::escapar_json(&e))),
        },
        _ => (404, "application/json; charset=utf-8",
              "{\"erro\":\"rota não encontrada\"}".into()),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 897 Performance Art em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        let mut fluxo = match fluxo { Ok(f) => f, Err(_) => continue };
        std::thread::spawn(move || {
            let mut dados: Vec<u8> = Vec::new();
            let mut buf = [0u8; 8192];
            // lê cabeçalhos e depois o corpo conforme Content-Length
            let (metodo, caminho, corpo) = loop {
                match fluxo.read(&mut buf) {
                    Ok(0) | Err(_) => break (String::new(), String::new(), String::new()),
                    Ok(n) => dados.extend_from_slice(&buf[..n]),
                }
                let texto = String::from_utf8_lossy(&dados).to_string();
                if let Some(pos) = texto.find("\r\n\r\n") {
                    let cab = &texto[..pos];
                    let tamanho: usize = cab.lines()
                        .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok()))
                        .unwrap_or(0);
                    if texto.len() - (pos + 4) >= tamanho {
                        let primeira = cab.lines().next().unwrap_or("");
                        let mut partes = primeira.split_whitespace();
                        let metodo = partes.next().unwrap_or("GET").to_string();
                        let caminho = partes.next().unwrap_or("/")
                            .split('?').next().unwrap_or("/").to_string();
                        break (metodo, caminho, texto[pos + 4..pos + 4 + tamanho].to_string());
                    }
                }
                if dados.len() > 1_048_576 { break (String::new(), String::new(), String::new()); }
            };
            if metodo.is_empty() { return; }
            let (status, tipo, resposta) = tratar(&metodo, &caminho, &corpo);
            let cabecalho = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                resposta.len());
            let _ = fluxo.write_all(cabecalho.as_bytes());
            let _ = fluxo.write_all(resposta.as_bytes());
        });
    }
    Ok(())
}

//! Núcleo do ARA 897 — Performance Art.
//! Score/roteiro de ações conceituais: atos com instrução, duração,
//! participantes, tipo de registro, consentimento e risco.
//! Parser JSON mínimo próprio (sem crates) + análise determinística.

#[derive(Debug, Clone, PartialEq)]
pub struct Ato {
    pub titulo: String,
    pub instrucao: String,
    pub duracao_min: u32,
    pub participantes: u32,
    /// "foto" | "video" | "relato" | "audio" | "nenhum"
    pub registro: String,
    /// quem/o que é registrado: "publico" | "performer" | "espaco"
    pub alvo_registro: String,
    pub consentimento_necessario: bool,
    pub consentimento_obtido: bool,
    /// "baixo" | "medio" | "alto"
    pub risco: String,
    pub plano_seguranca: String,
    pub observacoes: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Score {
    pub titulo: String,
    pub artista: String,
    pub data_referencia: String,
    /// "HH:MM"
    pub inicio: String,
    pub pausa_min: u32,
    pub atos: Vec<Ato>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemCronograma {
    pub ato: String,
    pub inicio: String,
    pub fim: String,
    pub duracao_min: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub total_atos_min: u32,
    pub total_pausas_min: u32,
    pub total_min: u32,
    pub fim: String,
    pub cronograma: Vec<ItemCronograma>,
    pub erros: Vec<String>,
    pub alertas: Vec<String>,
    pub checklist: Vec<String>,
}

fn ato(t: &str, i: &str, d: u32, p: u32, r: &str, alvo: &str, cn: bool, co: bool,
       risco: &str, plano: &str, obs: &str) -> Ato {
    Ato { titulo: t.into(), instrucao: i.into(), duracao_min: d, participantes: p,
          registro: r.into(), alvo_registro: alvo.into(),
          consentimento_necessario: cn, consentimento_obtido: co,
          risco: risco.into(), plano_seguranca: plano.into(), observacoes: obs.into() }
}

/// Demo determinística, dados fictícios fixos, data de referência fixa.
pub fn demo() -> Score {
    Score {
        titulo: "Cadeira vazia, relógio cheio".into(),
        artista: "Artista fictícia da demonstração".into(),
        data_referencia: "2026-12-16".into(),
        inicio: "19:00".into(),
        pausa_min: 5,
        atos: vec![
            ato("A cadeira espera",
                "Colocar uma cadeira no centro da galeria branca e sair. O público entra e encontra só a cadeira e o relógio.",
                10, 1, "foto", "espaco", false, false, "baixo",
                "Cadeira estável, passagem livre ao redor.", "Foto da sala vazia antes da entrada."),
            ato("Sentar sem pressa",
                "A performer senta-se e olha para quem entra, sem falar. Quem quiser pode sentar-se na segunda cadeira.",
                15, 2, "video", "performer", true, true, "baixo",
                "Saída desobstruída; encerrar se alguém se sentir mal.", "Câmera fixa só na performer."),
            ato("O minuto emprestado",
                "Convidar uma pessoa do público a contar, em voz alta, o que fez no último minuto. Só grava quem aceitar por escrito.",
                20, 3, "audio", "publico", true, true, "medio",
                "Microfone sem fio; a pessoa pode parar a qualquer momento.", "Termo de consentimento assinado antes."),
            ato("Retrato de costas",
                "Fotografar apenas as costas de quem aceitar participar, diante da parede branca.",
                10, 4, "foto", "publico", true, true, "baixo",
                "Sem flash; fila fora da área de passagem.", "Nenhum rosto identificável."),
            ato("Relato final",
                "Apagar a luz da sala por um minuto e ler, no escuro, o relato escrito durante a ação.",
                5, 1, "relato", "performer", false, false, "medio",
                "Luz de emergência acesa e equipe na porta.", "Relato arquivado com o score."),
        ],
    }
}

pub fn minutos_de(hora: &str) -> Option<u32> {
    let (h, m) = hora.split_once(':')?;
    let h: u32 = h.trim().parse().ok()?;
    let m: u32 = m.trim().parse().ok()?;
    if h > 23 || m > 59 { return None; }
    Some(h * 60 + m)
}

pub fn hora_de(minutos: u32) -> String {
    format!("{:02}:{:02}", (minutos / 60) % 24, minutos % 60)
}

const REGISTROS: [&str; 5] = ["foto", "video", "relato", "audio", "nenhum"];
const RISCOS: [&str; 3] = ["baixo", "medio", "alto"];

pub fn analisar(s: &Score) -> Analise {
    let mut erros = Vec::new();
    let mut alertas = Vec::new();
    if s.titulo.trim().is_empty() { erros.push("score sem título".into()); }
    if s.atos.is_empty() { erros.push("score sem nenhum ato".into()); }
    let inicio_min = match minutos_de(&s.inicio) {
        Some(v) => v,
        None => { erros.push(format!("hora de início inválida: {:?}", s.inicio)); 0 }
    };
    let mut relogio = inicio_min;
    let mut cronograma = Vec::new();
    let mut total_atos = 0u32;
    for (i, a) in s.atos.iter().enumerate() {
        let nome = if a.titulo.trim().is_empty() { format!("ato {}", i + 1) } else { a.titulo.clone() };
        if a.titulo.trim().is_empty() { erros.push(format!("ato {} sem título", i + 1)); }
        if a.instrucao.trim().is_empty() {
            erros.push(format!("{nome}: ato sem instrução (o score precisa dizer a ação)"));
        }
        if a.duracao_min == 0 { erros.push(format!("{nome}: duração zero")); }
        if a.duracao_min > 120 {
            alertas.push(format!("{nome}: {} min é muito longo — preveja água, pausa e saída para performer e público", a.duracao_min));
        }
        if a.participantes == 0 { erros.push(format!("{nome}: nenhum participante indicado")); }
        if !REGISTROS.contains(&a.registro.as_str()) {
            erros.push(format!("{nome}: registro desconhecido {:?} (use foto, video, relato, audio ou nenhum)", a.registro));
        }
        if !RISCOS.contains(&a.risco.as_str()) {
            erros.push(format!("{nome}: risco desconhecido {:?} (use baixo, medio ou alto)", a.risco));
        }
        let imagem_publico = (a.registro == "foto" || a.registro == "video")
            && a.alvo_registro == "publico";
        if imagem_publico && !a.consentimento_obtido {
            erros.push(format!("{nome}: {} do público sem consentimento obtido — não registre pessoas identificáveis sem autorização", a.registro));
        } else if a.consentimento_necessario && !a.consentimento_obtido {
            alertas.push(format!("{nome}: consentimento necessário ainda não obtido"));
        }
        if a.risco == "alto" && a.plano_seguranca.trim().is_empty() {
            erros.push(format!("{nome}: risco alto sem plano de segurança"));
        } else if a.risco == "medio" && a.plano_seguranca.trim().is_empty() {
            alertas.push(format!("{nome}: risco médio sem plano de segurança descrito"));
        }
        if a.registro == "nenhum" {
            alertas.push(format!("{nome}: sem registro previsto — a ação some; considere ao menos um relato escrito"));
        }
        total_atos += a.duracao_min;
        let ini = relogio;
        relogio += a.duracao_min;
        cronograma.push(ItemCronograma { ato: nome, inicio: hora_de(ini),
                                         fim: hora_de(relogio), duracao_min: a.duracao_min });
        if i + 1 < s.atos.len() { relogio += s.pausa_min; }
    }
    let pausas = if s.atos.len() > 1 { s.pausa_min * (s.atos.len() as u32 - 1) } else { 0 };
    let total = total_atos + pausas;
    if total > 240 {
        alertas.push(format!("duração total de {total} min passa de 4 h — revise fôlego, equipe e licenças do espaço"));
    }
    if s.pausa_min == 0 && s.atos.len() > 2 {
        alertas.push("sem pausa entre atos: troca de registro e respiro do público ficam apertados".into());
    }
    Analise { total_atos_min: total_atos, total_pausas_min: pausas, total_min: total,
              fim: hora_de(inicio_min + total), cronograma, erros, alertas,
              checklist: checklist(s) }
}

pub fn checklist(s: &Score) -> Vec<String> {
    let mut c = vec![
        "Score impresso e relógio/cronômetro conferidos com a equipe".to_string(),
        "Saídas livres, passagem acessível e ponto de apoio identificado".to_string(),
    ];
    if s.atos.iter().any(|a| a.consentimento_necessario) {
        c.push("Termos de consentimento impressos e caneta na entrada".into());
    }
    for reg in ["foto", "video", "audio"] {
        if s.atos.iter().any(|a| a.registro == reg) {
            c.push(match reg {
                "foto" => "Câmera fotográfica: bateria, cartão e enquadramento testados".into(),
                "video" => "Câmera de vídeo: tripé, bateria e armazenamento testados".into(),
                _ => "Gravador de áudio: nível testado e pilhas/bateria reservas".into(),
            });
        }
    }
    if s.atos.iter().any(|a| a.registro == "relato") {
        c.push("Caderno e caneta para o relato escrito durante a ação".into());
    }
    if s.atos.iter().any(|a| a.risco == "alto" || a.risco == "medio") {
        c.push("Planos de segurança dos atos de risco médio/alto lidos com a equipe".into());
    }
    c.push("Ficha de registro preenchida ao fim e arquivada com o score".into());
    c
}

/// Ficha de registro em Markdown — o documento que fica depois da ação.
pub fn ficha_markdown(s: &Score) -> String {
    let a = analisar(s);
    let mut m = String::new();
    m.push_str(&format!("# Ficha de registro — {}\n\n", s.titulo));
    m.push_str(&format!("- **Artista:** {}\n- **Data de referência:** {}\n- **Início:** {} · **Fim previsto:** {} ({} min no total: {} de atos + {} de pausas)\n\n",
        s.artista, s.data_referencia, s.inicio, a.fim, a.total_min, a.total_atos_min, a.total_pausas_min));
    m.push_str("## Cronograma e registro\n\n| Horário | Ato | Duração | Registro | Alvo | Consentimento |\n|---|---|---|---|---|---|\n");
    for (item, ato) in a.cronograma.iter().zip(&s.atos) {
        let cons = if ato.consentimento_obtido { "obtido" }
                   else if ato.consentimento_necessario { "**pendente**" } else { "não necessário" };
        m.push_str(&format!("| {}–{} | {} | {} min | {} | {} | {} |\n",
            item.inicio, item.fim, ato.titulo, ato.duracao_min, ato.registro, ato.alvo_registro, cons));
    }
    m.push_str("\n## Instruções (score)\n\n");
    for (i, ato) in s.atos.iter().enumerate() {
        m.push_str(&format!("{}. **{}** — {}\n", i + 1, ato.titulo, ato.instrucao));
        if !ato.plano_seguranca.trim().is_empty() {
            m.push_str(&format!("   - Segurança (risco {}): {}\n", ato.risco, ato.plano_seguranca));
        }
        if !ato.observacoes.trim().is_empty() {
            m.push_str(&format!("   - Observações: {}\n", ato.observacoes));
        }
    }
    if !a.erros.is_empty() {
        m.push_str("\n## Erros a corrigir antes de apresentar\n\n");
        for e in &a.erros { m.push_str(&format!("- {e}\n")); }
    }
    if !a.alertas.is_empty() {
        m.push_str("\n## Alertas\n\n");
        for e in &a.alertas { m.push_str(&format!("- {e}\n")); }
    }
    m.push_str("\n## Checklist de produção e documentação\n\n");
    for item in &a.checklist { m.push_str(&format!("- [ ] {item}\n")); }
    m.push_str("\n> Registro de imagem/voz do público só com consentimento. Esta ficha organiza a ação; ela não substitui as regras do espaço, licenças nem orientação de segurança profissional.\n");
    m
}

// ---------- JSON mínimo próprio ----------

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self { Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v), _ => None }
    }
    pub fn texto(&self) -> Option<&str> {
        match self { Valor::Texto(s) => Some(s), _ => None }
    }
    pub fn numero(&self) -> Option<f64> {
        match self { Valor::Num(n) => Some(*n), _ => None }
    }
    pub fn booleano(&self) -> Option<bool> {
        match self { Valor::Bool(b) => Some(*b), _ => None }
    }
    pub fn lista(&self) -> Option<&Vec<Valor>> {
        match self { Valor::Lista(l) => Some(l), _ => None }
    }
}

struct Parser<'a> { bytes: &'a [u8], pos: usize }

impl<'a> Parser<'a> {
    fn pular_espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() { self.pos += 1; }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.pular_espacos();
        self.bytes.get(self.pos).copied().ok_or_else(|| "JSON terminou de repente".to_string())
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar()? == b { self.pos += 1; Ok(()) }
        else { Err(format!("esperava {:?} na posição {}", b as char, self.pos)) }
    }
    fn literal(&mut self, lit: &str, v: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len(); Ok(v)
        } else { Err(format!("literal inválido na posição {}", self.pos)) }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut s = String::new();
        loop {
            let b = *self.bytes.get(self.pos).ok_or("texto sem fechar")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(s),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => s.push('"'), b'\\' => s.push('\\'), b'/' => s.push('/'),
                        b'n' => s.push('\n'), b't' => s.push('\t'), b'r' => s.push('\r'),
                        b'b' => s.push('\u{0008}'), b'f' => s.push('\u{000c}'),
                        b'u' => {
                            let hex = |p: &mut Self| -> Result<u32, String> {
                                let trecho = p.bytes.get(p.pos..p.pos + 4).ok_or("\\u incompleto")?;
                                let txt = std::str::from_utf8(trecho).map_err(|_| "\\u inválido")?;
                                p.pos += 4;
                                u32::from_str_radix(txt, 16).map_err(|_| "\\u inválido".to_string())
                            };
                            let mut cp = hex(self)?;
                            if (0xD800..0xDC00).contains(&cp)
                                && self.bytes.get(self.pos..self.pos + 2) == Some(b"\\u") {
                                self.pos += 2;
                                let baixo = hex(self)?;
                                cp = 0x10000 + ((cp - 0xD800) << 10) + baixo.saturating_sub(0xDC00);
                            }
                            s.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                        }
                        _ => return Err(format!("escape inválido: \\{}", e as char)),
                    }
                }
                _ => {
                    // reconstrói o caractere UTF-8 a partir do byte inicial
                    let inicio = self.pos - 1;
                    let extra = if b >= 0xF0 { 3 } else if b >= 0xE0 { 2 } else if b >= 0xC0 { 1 } else { 0 };
                    let fim = (inicio + 1 + extra).min(self.bytes.len());
                    s.push_str(&String::from_utf8_lossy(&self.bytes[inicio..fim]));
                    self.pos = fim;
                }
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
            self.pos += 1;
        }
        std::str::from_utf8(&self.bytes[inicio..self.pos]).unwrap_or("")
            .parse::<f64>().map(Valor::Num)
            .map_err(|_| format!("número inválido na posição {inicio}"))
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut pares = Vec::new();
                if self.espiar()? == b'}' { self.pos += 1; return Ok(Valor::Objeto(pares)); }
                loop {
                    let chave = self.texto()?;
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    match self.espiar()? {
                        b',' => { self.pos += 1; }
                        b'}' => { self.pos += 1; return Ok(Valor::Objeto(pares)); }
                        outro => return Err(format!("esperava , ou }} e achei {:?} na posição {}", outro as char, self.pos)),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                if self.espiar()? == b']' { self.pos += 1; return Ok(Valor::Lista(itens)); }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar()? {
                        b',' => { self.pos += 1; }
                        b']' => { self.pos += 1; return Ok(Valor::Lista(itens)); }
                        outro => return Err(format!("esperava , ou ] e achei {:?} na posição {}", outro as char, self.pos)),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.texto()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
}

pub fn parse_json(texto: &str) -> Result<Valor, String> {
    let mut p = Parser { bytes: texto.as_bytes(), pos: 0 };
    let v = p.valor()?;
    p.pular_espacos();
    if p.pos != texto.len() {
        return Err(format!("sobrou conteúdo depois do JSON na posição {}", p.pos));
    }
    Ok(v)
}

fn campo_texto(v: &Valor, chave: &str, padrao: &str) -> String {
    v.get(chave).and_then(|x| x.texto()).unwrap_or(padrao).to_string()
}
fn campo_u32(v: &Valor, chave: &str, padrao: u32) -> u32 {
    v.get(chave).and_then(|x| x.numero()).map(|n| if n < 0.0 { 0 } else { n.round() as u32 }).unwrap_or(padrao)
}
fn campo_bool(v: &Valor, chave: &str) -> bool {
    v.get(chave).and_then(|x| x.booleano()).unwrap_or(false)
}

pub fn score_de_json(texto: &str) -> Result<Score, String> {
    let v = parse_json(texto)?;
    // aceita tanto o score direto quanto {"score": {...}}
    let raiz = v.get("score").unwrap_or(&v);
    let atos_v = raiz.get("atos").and_then(|a| a.lista())
        .ok_or("campo \"atos\" (lista) é obrigatório")?;
    let mut atos = Vec::new();
    for a in atos_v {
        atos.push(Ato {
            titulo: campo_texto(a, "titulo", ""),
            instrucao: campo_texto(a, "instrucao", ""),
            duracao_min: campo_u32(a, "duracao_min", 0),
            participantes: campo_u32(a, "participantes", 1),
            registro: campo_texto(a, "registro", "nenhum"),
            alvo_registro: campo_texto(a, "alvo_registro", "performer"),
            consentimento_necessario: campo_bool(a, "consentimento_necessario"),
            consentimento_obtido: campo_bool(a, "consentimento_obtido"),
            risco: campo_texto(a, "risco", "baixo"),
            plano_seguranca: campo_texto(a, "plano_seguranca", ""),
            observacoes: campo_texto(a, "observacoes", ""),
        });
    }
    Ok(Score {
        titulo: campo_texto(raiz, "titulo", ""),
        artista: campo_texto(raiz, "artista", ""),
        data_referencia: campo_texto(raiz, "data_referencia", ""),
        inicio: campo_texto(raiz, "inicio", "19:00"),
        pausa_min: campo_u32(raiz, "pausa_min", 0),
        atos,
    })
}

pub fn escapar_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn lista_json(itens: &[String]) -> String {
    let partes: Vec<String> = itens.iter().map(|i| format!("\"{}\"", escapar_json(i))).collect();
    format!("[{}]", partes.join(","))
}

pub fn score_json(s: &Score) -> String {
    let atos: Vec<String> = s.atos.iter().map(|a| format!(
        "{{\"titulo\":\"{}\",\"instrucao\":\"{}\",\"duracao_min\":{},\"participantes\":{},\"registro\":\"{}\",\"alvo_registro\":\"{}\",\"consentimento_necessario\":{},\"consentimento_obtido\":{},\"risco\":\"{}\",\"plano_seguranca\":\"{}\",\"observacoes\":\"{}\"}}",
        escapar_json(&a.titulo), escapar_json(&a.instrucao), a.duracao_min, a.participantes,
        escapar_json(&a.registro), escapar_json(&a.alvo_registro),
        a.consentimento_necessario, a.consentimento_obtido,
        escapar_json(&a.risco), escapar_json(&a.plano_seguranca), escapar_json(&a.observacoes),
    )).collect();
    format!("{{\"titulo\":\"{}\",\"artista\":\"{}\",\"data_referencia\":\"{}\",\"inicio\":\"{}\",\"pausa_min\":{},\"atos\":[{}]}}",
        escapar_json(&s.titulo), escapar_json(&s.artista), escapar_json(&s.data_referencia),
        escapar_json(&s.inicio), s.pausa_min, atos.join(","))
}

pub fn analise_json(s: &Score) -> String {
    let a = analisar(s);
    let crono: Vec<String> = a.cronograma.iter().map(|i| format!(
        "{{\"ato\":\"{}\",\"inicio\":\"{}\",\"fim\":\"{}\",\"duracao_min\":{}}}",
        escapar_json(&i.ato), i.inicio, i.fim, i.duracao_min)).collect();
    format!("{{\"score\":{},\"analise\":{{\"total_atos_min\":{},\"total_pausas_min\":{},\"total_min\":{},\"fim\":\"{}\",\"cronograma\":[{}],\"erros\":{},\"alertas\":{},\"checklist\":{}}}}}",
        score_json(s), a.total_atos_min, a.total_pausas_min, a.total_min, a.fim,
        crono.join(","), lista_json(&a.erros), lista_json(&a.alertas), lista_json(&a.checklist))
}

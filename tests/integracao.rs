use ara897::{grafico, nucleo, web};

#[test]
fn demo_deterministica_e_valida() {
    let s = nucleo::demo();
    let a = nucleo::analisar(&s);
    assert_eq!(s.atos.len(), 5);
    assert_eq!(a.total_atos_min, 60);
    assert_eq!(a.total_pausas_min, 20);
    assert_eq!(a.total_min, 80);
    assert_eq!(a.fim, "20:20");
    assert!(a.erros.is_empty(), "erros: {:?}", a.erros);
    assert_eq!(nucleo::analise_json(&s), nucleo::analise_json(&nucleo::demo()));
}

#[test]
fn cronograma_respeita_pausas() {
    let a = nucleo::analisar(&nucleo::demo());
    assert_eq!(a.cronograma[0].inicio, "19:00");
    assert_eq!(a.cronograma[0].fim, "19:10");
    assert_eq!(a.cronograma[1].inicio, "19:15");
    assert_eq!(a.cronograma[4].fim, "20:20");
}

#[test]
fn foto_do_publico_sem_consentimento_e_erro() {
    let mut s = nucleo::demo();
    s.atos[3].consentimento_obtido = false; // foto do público
    let a = nucleo::analisar(&s);
    assert!(a.erros.iter().any(|e| e.contains("sem consentimento")), "{:?}", a.erros);
}

#[test]
fn validacoes_de_ato() {
    let mut s = nucleo::demo();
    s.atos[0].instrucao = "  ".into();
    s.atos[1].duracao_min = 0;
    s.atos[2].risco = "alto".into();
    s.atos[2].plano_seguranca = String::new();
    s.atos[4].registro = "holograma".into();
    let a = nucleo::analisar(&s);
    assert!(a.erros.iter().any(|e| e.contains("sem instrução")));
    assert!(a.erros.iter().any(|e| e.contains("duração zero")));
    assert!(a.erros.iter().any(|e| e.contains("risco alto sem plano")));
    assert!(a.erros.iter().any(|e| e.contains("registro desconhecido")));
}

#[test]
fn alertas_sem_registro_e_consentimento_pendente() {
    let mut s = nucleo::demo();
    s.atos[0].registro = "nenhum".into();
    s.atos[2].consentimento_obtido = false; // áudio do público: alerta, não erro de imagem
    let a = nucleo::analisar(&s);
    assert!(a.alertas.iter().any(|e| e.contains("sem registro")));
    assert!(a.alertas.iter().any(|e| e.contains("consentimento necessário")));
}

#[test]
fn parser_json_proprio() {
    let v = nucleo::parse_json(r#"{"a":[1,2.5,true,null,"çã\u00e9 \"x\""],"b":{"c":-3}}"#).unwrap();
    assert_eq!(v.get("a").unwrap().lista().unwrap().len(), 5);
    assert_eq!(v.get("a").unwrap().lista().unwrap()[4].texto().unwrap(), "çãé \"x\"");
    assert_eq!(v.get("b").unwrap().get("c").unwrap().numero().unwrap(), -3.0);
    assert!(nucleo::parse_json("{quebrado").is_err());
    assert!(nucleo::parse_json("{} sobra").is_err());
}

#[test]
fn score_round_trip_json() {
    let s = nucleo::demo();
    let volta = nucleo::score_de_json(&nucleo::score_json(&s)).unwrap();
    assert_eq!(volta, s);
    // também aceita o envelope {"score": {...}} devolvido pela API
    let volta2 = nucleo::score_de_json(&nucleo::analise_json(&s)).unwrap();
    assert_eq!(volta2, s);
}

#[test]
fn exemplo_do_repositorio_e_valido() {
    let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/performance.json");
    let texto = std::fs::read_to_string(caminho).unwrap();
    let s = nucleo::score_de_json(&texto).unwrap();
    let a = nucleo::analisar(&s);
    assert_eq!(s.atos.len(), 4);
    assert_eq!(a.total_min, 57);
    assert_eq!(a.fim, "19:27");
    assert!(a.erros.is_empty(), "erros: {:?}", a.erros);
}

#[test]
fn ficha_markdown_completa() {
    let f = nucleo::ficha_markdown(&nucleo::demo());
    assert!(f.contains("# Ficha de registro — Cadeira vazia, relógio cheio"));
    assert!(f.contains("19:00–19:10"));
    assert!(f.contains("Checklist de produção"));
    assert!(f.contains("só com consentimento"));
}

#[test]
fn grafico_deterministico() {
    let g1 = grafico::grafico_svg();
    assert_eq!(g1, grafico::grafico_svg());
    assert!(g1.contains("linha do tempo"));
    assert!(g1.contains("20:20 fim"));
    assert!(g1.starts_with("<svg"));
}

#[test]
fn horas() {
    assert_eq!(nucleo::minutos_de("19:00"), Some(1140));
    assert_eq!(nucleo::minutos_de("25:00"), None);
    assert_eq!(nucleo::hora_de(1140 + 80), "20:20");
    assert_eq!(nucleo::hora_de(24 * 60 + 5), "00:05");
}

#[test]
fn api_health_demo_e_roteiro() {
    let (status, _, corpo) = web::tratar("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara897\",\"porta\":8970}");
    let (status, _, corpo) = web::tratar("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"total_min\":80"));
    // POST com consentimento retirado da foto do público → erro na análise
    let mut s = nucleo::demo();
    s.atos[3].consentimento_obtido = false;
    let (status, _, corpo) = web::tratar("POST", "/api/roteiro", &nucleo::score_json(&s));
    assert_eq!(status, 200);
    assert!(corpo.contains("sem consentimento"));
    let (status, _, _) = web::tratar("POST", "/api/roteiro", "{oops");
    assert_eq!(status, 400);
    let (status, tipo, pagina) = web::tratar("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.contains("text/html"));
    assert!(pagina.contains("galeria branca"));
    assert!(pagina.contains("ponteiro-min"));
    assert!(pagina.contains("/api/roteiro"));
    let (status, _, _) = web::tratar("GET", "/nada", "");
    assert_eq!(status, 404);
}

use ara897::{grafico, nucleo, web, PORTA, VERSAO};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 897 Performance Art — a ação, o relógio e o registro, na sua máquina.

Uso:
  ara897 demo [--json]                 demonstração determinística (score fictício)
  ara897 roteiro [arquivo.json]        analisa o score (padrão: exemplo/performance.json)
  ara897 ficha [arquivo.json]          ficha de registro em Markdown
  ara897 grafico [arquivo.svg]         linha do tempo SVG da demo
  ara897 serve [--porta 8970]          galeria branca em 127.0.0.1:8970
  ara897 --version | --help
";

fn ler_score(caminho: Option<&String>) -> Result<nucleo::Score, String> {
    let padrao = "exemplo/performance.json".to_string();
    let arquivo = caminho.unwrap_or(&padrao);
    let texto = std::fs::read_to_string(arquivo)
        .map_err(|e| format!("não consegui ler {arquivo}: {e}"))?;
    nucleo::score_de_json(&texto)
}

fn imprimir(s: &nucleo::Score) -> bool {
    let a = nucleo::analisar(s);
    println!("{} — {}", s.titulo, s.artista);
    println!("Data de referência {} · início {} · fim {} · {} min ({} de atos + {} de pausas)",
        s.data_referencia, s.inicio, a.fim, a.total_min, a.total_atos_min, a.total_pausas_min);
    for (item, ato) in a.cronograma.iter().zip(&s.atos) {
        println!("  {}–{}  {} ({} min · registro {} de {} · risco {})",
            item.inicio, item.fim, ato.titulo, ato.duracao_min,
            ato.registro, ato.alvo_registro, ato.risco);
    }
    for e in &a.erros { println!("  ERRO: {e}"); }
    for e in &a.alertas { println!("  alerta: {e}"); }
    if a.erros.is_empty() && a.alertas.is_empty() {
        println!("  sem erros nem alertas — score pronto para a parede.");
    }
    println!("Checklist ({} itens):", a.checklist.len());
    for item in &a.checklist { println!("  [ ] {item}"); }
    a.erros.is_empty()
}

fn rodar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => {
            let s = nucleo::demo();
            if args.iter().any(|a| a == "--json") {
                println!("{}", nucleo::analise_json(&s));
            } else {
                println!("ARA 897 · Performance Art — demo determinística");
                imprimir(&s);
            }
        }
        Some("roteiro") => {
            let s = ler_score(args.get(1))?;
            if !imprimir(&s) {
                return Err("score com erros — corrija antes de apresentar".into());
            }
        }
        Some("ficha") => {
            let s = match args.get(1) {
                Some(_) => ler_score(args.get(1))?,
                None => nucleo::demo(),
            };
            print!("{}", nucleo::ficha_markdown(&s));
        }
        Some("grafico") => {
            let arquivo = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            if let Some(pasta) = std::path::Path::new(&arquivo).parent() {
                if !pasta.as_os_str().is_empty() {
                    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(&arquivo, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico escrito em {arquivo}");
        }
        Some("serve") => {
            let porta: u16 = args.windows(2).find(|p| p[0] == "--porta")
                .map(|p| p[1].parse().map_err(|_| "porta inválida".to_string()))
                .transpose()?
                .unwrap_or(PORTA);
            web::servir(porta).map_err(|e| e.to_string())?;
        }
        Some("--version") | Some("-V") => println!("ara897 {VERSAO}"),
        Some("--help") | Some("-h") => print!("{AJUDA}"),
        Some(outro) => return Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}

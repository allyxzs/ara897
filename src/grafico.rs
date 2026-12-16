//! grafico.svg — linha do tempo dos atos da demo, gerada pelo próprio
//! código, determinística byte a byte (make check faz diff).

use crate::nucleo::{analisar, demo};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

const CORES: [&str; 5] = ["#111111", "#8a8a8a", "#c8102e", "#444444", "#b5b5b5"];

pub fn grafico_svg() -> String {
    let s = demo();
    let a = analisar(&s);
    let (larg, alt) = (960, 300);
    let (x0, x1, y) = (60.0f64, 900.0f64, 150.0f64);
    let total = a.total_min.max(1) as f64;
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{larg}\" height=\"{alt}\" viewBox=\"0 0 {larg} {alt}\">\n"));
    svg.push_str("<rect width=\"960\" height=\"300\" fill=\"#ffffff\"/>\n");
    svg.push_str(&format!(
        "<text x=\"60\" y=\"48\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#111111\">{} — linha do tempo</text>\n",
        esc(&s.titulo)));
    svg.push_str(&format!(
        "<text x=\"60\" y=\"74\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#555555\">ARA 897 Performance Art · {} · início {} · fim {} · {} min ({} de atos + {} de pausas)</text>\n",
        s.data_referencia, s.inicio, a.fim, a.total_min, a.total_atos_min, a.total_pausas_min));
    // eixo do relógio da parede
    svg.push_str(&format!(
        "<line x1=\"{x0}\" y1=\"{y}\" x2=\"{x1}\" y2=\"{y}\" stroke=\"#111111\" stroke-width=\"2\"/>\n"));
    let mut acumulado = 0u32;
    for (i, item) in a.cronograma.iter().enumerate() {
        let ini = x0 + (x1 - x0) * acumulado as f64 / total;
        let fim = x0 + (x1 - x0) * (acumulado + item.duracao_min) as f64 / total;
        let cor = CORES[i % CORES.len()];
        let acima = i % 2 == 0;
        let (y_caixa, y_texto) = if acima { (y - 58.0, y - 66.0) } else { (y + 14.0, y + 66.0) };
        svg.push_str(&format!(
            "<rect x=\"{ini:.1}\" y=\"{y_caixa:.1}\" width=\"{:.1}\" height=\"44\" fill=\"{cor}\" opacity=\"0.92\"/>\n",
            (fim - ini).max(2.0)));
        svg.push_str(&format!(
            "<circle cx=\"{ini:.1}\" cy=\"{y}\" r=\"5\" fill=\"#ffffff\" stroke=\"#111111\" stroke-width=\"2\"/>\n"));
        svg.push_str(&format!(
            "<text x=\"{ini:.1}\" y=\"{y_texto:.1}\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#111111\">{} {}</text>\n",
            item.inicio, esc(&item.ato)));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Georgia,serif\" font-size=\"12\" fill=\"#ffffff\">{} min</text>\n",
            ini + 6.0, y_caixa + 27.0, item.duracao_min));
        acumulado += item.duracao_min;
        if i + 1 < a.cronograma.len() {
            let p_ini = x0 + (x1 - x0) * acumulado as f64 / total;
            acumulado += s.pausa_min;
            let p_fim = x0 + (x1 - x0) * acumulado as f64 / total;
            svg.push_str(&format!(
                "<rect x=\"{p_ini:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"10\" fill=\"#e6e6e6\" stroke=\"#bbbbbb\" stroke-dasharray=\"3 2\"/>\n",
                y - 5.0, (p_fim - p_ini).max(1.0)));
        }
    }
    svg.push_str(&format!(
        "<circle cx=\"{x1}\" cy=\"{y}\" r=\"5\" fill=\"#c8102e\"/>\n"));
    svg.push_str(&format!(
        "<text x=\"{x1}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#c8102e\" text-anchor=\"end\">{} fim</text>\n",
        y + 92.0, a.fim));
    svg.push_str(&format!(
        "<text x=\"60\" y=\"282\" font-family=\"Georgia,serif\" font-size=\"12\" fill=\"#777777\">blocos = atos · faixas tracejadas = pausas de {} min</text>\n",
        s.pausa_min));
    svg.push_str("</svg>\n");
    svg
}

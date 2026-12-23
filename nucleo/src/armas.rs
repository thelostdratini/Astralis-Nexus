//! As passivas e o ataque especial de cada arma.
use crate::calc::{arred, Status};
use crate::loja::Personagem;

/// EXP de cada rank da perícia Agilidade; 5 ranks formam um nível, e cada nível é um ataque extra
pub const EXP_RANK: i32 = 100;
pub const RANKS: i32 = 5;
pub const NIVEIS: i32 = 3;
pub const AGILIDADE_MAX: i32 = RANKS * NIVEIS;
/// Lança: 5% por acerto seguido, até 20%
pub const SEQUENCIA_MAX: i32 = 4;

pub fn tipo(arma: &str) -> &'static str {
    let a = arma.trim().to_lowercase();
    if a.contains("arcano") { "arcano" } else if a.contains("condu") { "conducao" } else if a.contains("combate") { "combate" } else if a.contains("espadão") { "espadao" } else if a.contains("espada") { "espada" } else if a.contains("lança") { "lanca" } else if a.contains("arco") { "arco" } else { "" }
}
/// (nome, texto) de cada passiva
pub fn passivas(tipo: &str) -> &'static [(&'static str, &'static str)] { match tipo {
    "arco" => &[("Mestre da Pontaria", "+15% de Acerto."), ("Tiro Preciso", "+10% de Chance Crítica.")],
    "espada" => &[("Agilidade Natural", "Quanto maior a Agilidade, mais ataques por turno."), ("Precisão Refinada", "+10% de Acerto.")],
    "espadao" => &[("Acerto melhorado", "Quando você erra, pode usar sua reação para acertar com metade do dano e sem crítico."), ("Guarda alta", "+30 de Defesa.")],
    "lanca" => &[("Agilidade de Combate", "Quanto maior a Agilidade, mais ataques por turno."), ("Sequência Implacável", "Cada acerto seguido no mesmo alvo dá +5% de Acerto no próximo ataque, até +20%. Perde ao errar ou trocar de alvo.")],
    "arcano" => &[("Alcance Superior", "Ataca inimigos a grandes distâncias."), ("Precisão Arcana", "+15% de Acerto em ataques de longa distância.")],
    "conducao" => &[("Fluxo Contínuo", "Pode atingir vários alvos em linha reta."), ("Ressonância Elemental", "+25 de Maestria Elemental.")],
    "combate" => &[("Combate Elemental", "Causa 25% do dano do ataque nos inimigos próximos."), ("Campo Elemental", "+10% de Desvio perto dos inimigos."), ("Agilidade Natural", "Quanto maior a Agilidade, mais ataques por turno.")],
    _ => &[] } }
/// a condição que o jogador liga e desliga
pub fn condicao(tipo: &str) -> &'static str { match tipo { "arcano" => "Longa distância", "combate" => "Perto dos inimigos", _ => "" } }
pub fn agil(tipo: &str) -> bool { matches!(tipo, "espada" | "lanca" | "combate") }
/// na ordem de `calc::bonus`: Ataque, Precisão, Crítico, Maestria, Defesa, Desvio e Dano Crítico
pub fn bonus(p: &Personagem) -> [f64; 7] {
    let (mut b, sim) = ([0.0; 7], !p.arma_fora);
    match tipo(&p.arma) { "arco" => { b[1] = 0.15; b[2] = 0.1; } "espada" => b[1] = 0.1, "espadao" => b[4] = 30.0, "lanca" => b[1] = 0.05 * p.arma_seguidos as f64, "arcano" if sim => b[1] = 0.15, "conducao" => b[3] = 25.0, "combate" if sim => b[5] = 0.1, _ => {} } b
}
/// ataques por turno: 1 + um por nível de Agilidade
pub fn ataques(p: &Personagem) -> i32 { 1 + if agil(tipo(&p.arma)) { (p.agilidade / RANKS).min(NIVEIS) } else { 0 } }

/// o ataque especial: nome, o que faz, a parte do Ataque e a parte da Maestria. Nenhum usa o Rank
pub struct Especial { pub nome: &'static str, pub texto: &'static str, pub ataque: f64, pub maestria: f64 }
pub fn especial(tipo: &str) -> Option<Especial> { Some(match tipo {
    "arco" => Especial { nome: "Ataque Extremo", texto: "Usa todas as ações: dados + 100% do Ataque (Físico) + 100% da Maestria (Elemental). Ignora o Rank e encerra o turno.", ataque: 1.0, maestria: 1.0 },
    "arcano" => Especial { nome: "Ataque Carregado", texto: "Dados da arma + 75% da Maestria, sem o Rank.", ataque: 0.0, maestria: 0.75 },
    "conducao" => Especial { nome: "Descarga Elemental", texto: "Dados da arma + 50% da Maestria, sem o Rank, em todos os inimigos da área.", ataque: 0.0, maestria: 0.5 },
    _ => return None }) }
impl Especial { pub fn partes(&self, s: &Status) -> (i32, i32) { (arred(s.ataque * self.ataque), arred(s.maestria * self.maestria)) } }

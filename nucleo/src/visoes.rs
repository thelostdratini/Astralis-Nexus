//! O efeito próprio de cada Visão, nas palavras das regras.
use crate::calc::arred;
use crate::dado::{Dado, Golpe, Rolagem};
use crate::regras::Reacao;
use fancy_regex::Regex;
use std::sync::LazyLock;

pub const LIMITE: i32 = 6;
pub const ENERGIA_IMPEDIMENTO: i32 = 2;
pub const HABILIDADES_INUNDAR: i32 = 3;
/// +2 de Acerto por marca consumida
pub const ACERTO_MARCA: f64 = 0.02;

/// nome e texto do efeito
pub fn efeito(elemento: &str) -> Option<(&'static str, &'static str)> { Some(match elemento {
    "Quantum" => ("Divergência", "Reduz a Defesa do inimigo em um valor igual a 25 × seu nível, tornando-o mais vulnerável aos ataques."),
    "Cryo" => ("Gelo Sólido", "Concede Defesa temporária igual ao nível do usuário × 2d6. Enquanto durar, metade dos dados de Dano Cryo (arredondando para baixo) também é rolada como Dano Físico."),
    "Geo" => ("Estruturado", "Concede HP temporário igual ao nível do usuário × 2d6. Enquanto durar, metade dos dados de Dano Geo (arredondando para baixo) também é rolada como Dano Físico."),
    "Pyro" => ("Queimado", "Cada ataque Pyro sem reação aplica 1 acúmulo de Queimado, causando 1d6 de dano por acúmulo. Acumula até 6 vezes e dura até o fim do combate."),
    "Electro" => ("Carregado", "Acumula marcas no alvo. Você pode consumir marcas para receber +2 de Acerto por marca. Com 6 marcas, o próximo ataque causa o dobro de Dano Elétrico."),
    "Anemo" => ("Espalhar", "Se o alvo está sob o efeito de outro elemento natural, ele é passado para todos os seres ao redor."),
    "Imaginário" => ("Impedimento", "Cada ataque Imaginário que acerta absorve energia. Com 2 aplicações, o próximo ataque proíbe as ações do alvo por 1d2 + 1 turnos."),
    "Hydro" => ("Inundar", "Ao utilizar 3 habilidades do elemento Hydro, cura um aliado à sua escolha em seu nível × 3d6."),
    "Dendro" => ("Afinidade Elemental", "Aumenta o dano elemental causado em metade da sua Maestria Elemental (arredondado para baixo)."),
    _ => return None }) }

macro_rules! re { ($n:ident, $r:expr) => { static $n: LazyLock<Regex> = LazyLock::new(|| Regex::new($r).unwrap()); }; }
re!(MARCAS, r"(?i)aplica (\d+) marcas? carregadas?");
re!(POR_MARCA, r"(?i)consumir marcas carregadas para causar \+(\d+)d(\d+) de dano por marca");
re!(DESCARGA, r"(?i)ativa a descarga imediatamente");
re!(IMPEDE, r"(?i)impedimento imaginário(?: por (\d+(?:d\d+ \+ \d+)?) turnos?)?");
re!(INUNDA, r"(?i)ativa inundar");
pub fn marcas(x: &Reacao) -> i32 { MARCAS.captures(&x.efeito).ok().flatten().and_then(|m| m[1].parse().ok()).unwrap_or(0) }
/// dados que a reação soma por marca gasta: (quantidade, faces)
pub struct PorMarca(i32, i32);
impl PorMarca { pub fn repete(&self, n: i32) -> String { format!("{}d{}", self.0 * n, self.1) } }
pub fn por_marca(x: &Reacao) -> Option<PorMarca> { let m = POR_MARCA.captures(&x.efeito).ok().flatten()?; Some(PorMarca(m[1].parse().ok()?, m[2].parse().ok()?)) }
pub fn descarga_ja(x: &Reacao) -> bool { DESCARGA.is_match(&x.efeito).unwrap_or(false) }
pub fn inunda(x: &Reacao) -> bool { INUNDA.is_match(&x.efeito).unwrap_or(false) }
/// por quantos turnos a reação aplica Impedimento Imaginário; sem número no texto, 1d2 + 1
pub fn impede(x: &Reacao) -> Option<String> { IMPEDE.captures(&x.efeito).ok().flatten().map(|m| m.get(1).map_or("1d2 + 1", |t| t.as_str()).to_string()) }
/// por enquanto só o Catalizador conta como dano do elemento da Visão; as outras armas causam dano comum
pub fn arma_elemental(arma: &str) -> bool { let a = arma.to_lowercase(); a.contains("cataliz") || a.contains("catalis") }
pub fn natural(e: &str) -> bool { ["Pyro", "Hydro", "Electro", "Cryo", "Dendro", "Geo"].contains(&e) }

/// o termo "2d6 Imaginário" só é do elemento escrito; sem elemento, é da Visão de quem aplicou
fn do_elemento(termo: &str, e: &str) -> bool { let l = termo.to_lowercase(); l.contains(&e.to_lowercase()) || !l.chars().skip_while(|c| c.is_ascii_digit() || *c == 'd' || c.is_whitespace()).any(char::is_alphabetic) }
/// (quantidade, faces) dos dados elementais deste ataque, um item por termo
fn dados(g: &Golpe, e: &str, arma: bool) -> Vec<(i32, i32)> {
    let mut l: Vec<(String, i32, i32)> = Vec::new(); let mut junta = |r: &Rolagem, de: &str| for (f, _, t) in &r.dados { if !do_elemento(t, e) { continue; } let k = format!("{de}{t}"); match l.iter_mut().find(|x| x.0 == k) { Some(x) => x.1 += 1, None => l.push((k, 1, *f)) } };
    if arma { junta(&g.dano, "arma "); } if g.quebra_elemental { for q in &g.quebras { junta(&q.1, "quebra "); } } junta(&g.dano_reacao, "reação "); l.into_iter().map(|(_, n, f)| (n, f)).collect()
}
/// Gelo Sólido e Estruturado: metade dos dados do elemento, de novo, como Dano Físico
pub fn fisico(g: &Golpe, e: &str, arma: bool, dado: &mut Dado) -> Option<Rolagem> {
    let l: Vec<String> = dados(g, e, arma).into_iter().filter(|(n, _)| n / 2 > 0).map(|(n, f)| format!("{}d{f}", n / 2)).collect(); if l.is_empty() { None } else { Some(dado.avaliar(&l.join(" + "), 0.0)) }
}
/// quanto deste ataque é dano do elemento
pub fn elemental(g: &Golpe, e: &str, arma: bool) -> i32 { let fora: i32 = g.dano_reacao.dados.iter().filter(|(_, _, t)| !do_elemento(t, e)).map(|d| d.1).sum(); (if arma { g.total } else { 0 }) + (if g.quebra_elemental { g.dano_quebra() } else { 0 }) + g.dano_reacao.total - fora }
pub fn metade_maestria(m: f64) -> i32 { (arred(m * 1000.0) as f64 / 2000.0).floor() as i32 }

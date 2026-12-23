//! O que uma reação deixa no alvo e continua causando dano nos turnos seguintes, lido do próprio texto das regras.
use crate::calc::arred;
use crate::regras::Reacao;
use fancy_regex::Regex;
use std::sync::LazyLock;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Continuo { pub nome: String, /** "1d6", ou vazio quando é % da Vida */ pub dados: String, pub elemento: String, /** Maestria já calculada */ pub fixo: i32, /** % da Vida Máxima do alvo */ pub vida: i32, pub turnos: i32 }
impl Continuo {
    /// a % da Vida (Parasita Dimensional) age no início do turno; o resto, no fim
    pub fn no_inicio(&self) -> bool { self.vida > 0 }
    pub fn descricao(&self) -> String { if self.vida > 0 { format!("{}% da Vida Máxima do alvo no início do turno; você recupera metade", self.vida) } else { format!("{}{}{} no fim do turno", self.dados, if self.fixo > 0 { format!(" + {}", self.fixo) } else { String::new() }, if self.elemento.is_empty() { String::new() } else { format!(" de Dano {}", self.elemento) }) } }
}
macro_rules! re { ($n:ident, $r:expr) => { static $n: LazyLock<Regex> = LazyLock::new(|| Regex::new($r).unwrap()); }; }
re!(CAUSANDO, r"(?i)por (\d+) turnos?, causando (\d+d\d+) de dano (\p{L}+)(?: \+ (\d+)% da maestria)?");
re!(NO_DANO, r"(?i)(\d+d\d+)(?: (\p{L}+))? por (\d+) turno");
re!(RETIRA, r"(?i)por (\d+) turnos? retira (\d+)% da vida máxima");
re!(APLICA, r"(?i)aplica queimadura");

fn do_texto(x: &Reacao, nome: &str, maestria: f64) -> Option<Continuo> {
    let m = CAUSANDO.captures(&x.efeito).ok()??; let n = |i: usize| m.get(i).and_then(|x| x.as_str().parse::<i32>().ok()).unwrap_or(0);
    Some(Continuo { nome: nome.into(), dados: m[2].into(), elemento: m[3].into(), fixo: arred(maestria * n(4) as f64 / 100.0), vida: 0, turnos: n(1) })
}
/// tudo o que esta reação deixa no alvo
pub fn deixa(x: &Reacao, todas: &[Reacao], maestria: f64) -> Vec<Continuo> {
    let mut l = Vec::new(); let queima = x.nome == "Queimadura";
    if queima || APLICA.is_match(&x.efeito).unwrap_or(false) { l.extend(todas.iter().find(|r| r.nome == "Queimadura").and_then(|r| do_texto(r, "Queimadura", maestria))); }
    if !queima { l.extend(do_texto(x, &x.nome, maestria)); }
    if let Ok(Some(m)) = NO_DANO.captures(&x.dano) { l.push(Continuo { nome: x.nome.clone(), dados: m[1].into(), elemento: m.get(2).map_or(String::new(), |e| e.as_str().into()), turnos: m[3].parse().unwrap_or(0), ..Default::default() }); }
    if let Ok(Some(m)) = RETIRA.captures(&x.efeito) { l.push(Continuo { nome: x.nome.clone(), vida: m[2].parse().unwrap_or(0), turnos: m[1].parse().unwrap_or(0), ..Default::default() }); }
    l.retain(|c| c.turnos > 0); l
}
/// o mesmo efeito não acumula: renova os turnos e fica com a maior Maestria
pub fn juntar(l: &mut Vec<Continuo>, novos: Vec<Continuo>) {
    for n in novos { match l.iter_mut().find(|c| c.nome == n.nome) { Some(c) => { let fixo = c.fixo.max(n.fixo); let turnos = c.turnos.max(n.turnos); *c = Continuo { fixo, turnos, ..n }; } None => l.push(n) } }
}

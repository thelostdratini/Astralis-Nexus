//! Rolagens e ataque.
use crate::calc::{arred, chance_acerto, Status};
use crate::regras::Reacao;
use fancy_regex::Regex;
use rand::Rng;
use std::sync::LazyLock;

macro_rules! re { ($n:ident, $r:expr) => { static $n: LazyLock<Regex> = LazyLock::new(|| Regex::new($r).unwrap()); }; }
re!(VALIDO, r"^\s*(\d{1,3}\s*[dD]\s*[1-9]\d{0,3}|\d{1,6})(\s*\+\s*(\d{1,3}\s*[dD]\s*[1-9]\d{0,3}|\d{1,6}))*\s*$");
re!(TURNO, r"por \d+ turno");
re!(D, r"(\d+)\s*[dD]\s*(\d+)");
re!(MAESTRIA, r"(\d+)% Maestria");
re!(NO_TEXTO, r"\d+d\d+(?: \+ \d+(?!\s*d\d|%))?");

pub fn valido(s: &str) -> bool { VALIDO.is_match(s).unwrap_or(false) }

#[derive(Clone, Debug, Default)]
pub struct Rolagem { pub texto: String, pub total: i32, /** faces, valor e o termo de onde veio */ pub dados: Vec<(i32, i32, String)> }

#[derive(Clone, Debug, Default)]
pub struct Golpe {
    pub acertou: bool, pub critico: bool, pub automatico: bool, pub rolou_desvio: bool, pub desviou: bool,
    pub dado_desvio: f64, pub desvio: f64, pub dado_acerto: f64, pub chance: f64, pub dado_critico: f64, pub chance_critico: f64, pub mult_critico: f64, pub mult_bonus: f64,
    pub dano: Rolagem, pub fixo: i32, pub total: i32, pub reacao: Option<Reacao>, pub dano_reacao: Rolagem,
    /// Estilhaçar: o que quebrou, os dados e o atributo da arma
    pub quebras: Vec<(String, Rolagem, i32)>,
    /// elemento dos dados do ataque (Catalizador, e o Memosprite com Cryo ou Geo); vazio é dano comum
    pub elemento: String,
    /// quem quebrou usa Catalizador: o Estilhaçar causa dano do elemento em vez de Físico
    pub quebra_elemental: bool,
    /// Aceleração: % a mais no dano final deste ataque
    pub aumento: i32,
    /// efeito da Visão: nome, dados e valor fixo, somados ao ataque
    pub extras: Vec<(String, Rolagem, i32)>,
    /// reação do Espadão: acertou sem rolar, sem crítico e com metade do dano
    pub metade: bool,
    /// ataque especial da arma: a conta que aparece no resultado e a parte da Maestria, que é Dano Elemental
    pub especial: String, pub especial_elemental: i32,
    /// o dano da reação fica guardado e sai depois
    pub adiada: bool,
    /// Defesa do alvo que conta neste ataque; negativa soma dano
    pub defesa: i32,
}
impl Golpe { /** ataque, reação e Estilhaçar, antes do aumento */ pub fn sem_aumento(&self) -> i32 { self.total + if self.adiada { 0 } else { self.dano_reacao.total } + self.dano_quebra() + self.extras.iter().map(|x| x.1.total + x.2).sum::<i32>() } pub fn inteiro(&self) -> i32 { arred(self.sem_aumento() as f64 * (100 + self.aumento) as f64 / 100.0) } pub fn sem_defesa(&self) -> i32 { if self.metade { arred(self.inteiro() as f64 / 2.0) } else { self.inteiro() } } pub fn soma(&self) -> i32 { (self.sem_defesa() - self.defesa).max(0) } pub fn dano_quebra(&self) -> i32 { self.quebras.iter().map(|q| q.1.total + q.2).sum() } }

pub struct Dado { pub rolar: Box<dyn FnMut(i32) -> i32 + Send> }
impl Default for Dado { fn default() -> Self { Dado { rolar: Box::new(|n| rand::thread_rng().gen_range(1..=n)) } } }

impl Dado {
    /// "2d6 + 3", "2d8 + 75% Maestria", "2d6 + 1d6 Electro por 3 turnos" (a parte por turnos não entra no total)
    pub fn avaliar(&mut self, expr: &str, maestria: f64) -> Rolagem {
        let mut r = Rolagem::default(); let mut partes: Vec<String> = Vec::new(); let mut extra = String::new();
        for p in expr.split('+').map(str::trim).filter(|p| !p.is_empty() && *p != "-") {
            if TURNO.is_match(p).unwrap_or(false) { extra += &format!("; mais {p}"); continue; }
            if let Ok(Some(m)) = D.captures(p) {
                let n = m[1].parse::<i32>().unwrap_or(999).min(999); let f = m[2].parse::<i32>().unwrap_or(1).max(1);
                let v: Vec<i32> = (0..n).map(|_| (self.rolar)(f)).collect(); let soma: i32 = v.iter().sum(); r.total += soma;
                let lista = if n > 12 { soma.to_string() } else { v.iter().map(i32::to_string).collect::<Vec<_>>().join(", ") };
                r.dados.extend(v.iter().map(|x| (f, *x, p.to_string()))); partes.push(format!("{n}d{f} ({lista})")); continue;
            }
            if let Ok(Some(m)) = MAESTRIA.captures(p) { let v = arred(maestria * m[1].parse::<f64>().unwrap_or(0.0) / 100.0); r.total += v; partes.push(format!("{v} de Maestria")); continue; }
            if let Ok(k) = p.parse::<i32>() { r.total += k; partes.push(k.to_string()); }
        }
        r.texto = if partes.is_empty() { "sem dano".into() } else { partes.join(" + ") } + &extra; r
    }
    fn cem(&mut self) -> f64 { (self.rolar)(1000) as f64 / 10.0 }

    pub fn atacar(&mut self, s: &Status, dados: &str, fixo: i32, desvio: f64, b_dano: f64, reacao: Option<(&Reacao, f64)>, automatico: bool, metade: bool) -> Golpe {
        // o alvo rola o Desvio (d100): se tirar até ele, o Desvio inteiro sai da chance de acerto; se não, não sai nada
        let mut g = Golpe { automatico, metade, desvio, ..Default::default() };
        if !automatico && desvio > 0.0 { g.rolou_desvio = true; g.dado_desvio = self.cem(); g.desviou = g.dado_desvio <= desvio * 100.0 + 1e-9; }
        g.chance = chance_acerto(s.precisao, if g.desviou { desvio } else { 0.0 });
        if automatico { g.acertou = true; } else { g.dado_acerto = self.cem(); g.acertou = g.dado_acerto <= g.chance * 100.0 + 1e-9; }
        if !g.acertou { return g; }
        // segunda rolagem, só quando acerta: é crítico se tirar até a taxa crítica
        g.chance_critico = s.critico.clamp(0.0, 1.0); g.mult_critico = 1.0 + s.dano_critico; g.mult_bonus = 1.0 + b_dano; if !metade { g.dado_critico = self.cem(); g.critico = g.dado_critico <= g.chance_critico * 100.0 + 1e-9; }
        g.dano = self.avaliar(dados, 0.0); g.fixo = fixo; g.total = arred((g.dano.total + g.fixo) as f64 * if g.critico { g.mult_critico } else { 1.0 } * g.mult_bonus);
        if let Some((r, maestria)) = reacao { g.dano_reacao = self.avaliar(&r.dano, maestria); g.reacao = Some(r.clone()); }
        g
    }
    /// os dados que a pessoa escreveu no meio de um texto, no máximo 10
    pub fn no_texto(t: &str) -> Vec<String> { NO_TEXTO.find_iter(t).flatten().map(|m| m.as_str().to_string()).filter(|t| valido(t)).take(10).collect() }
    /// rola os dados escritos no texto de uma habilidade
    pub fn rolar_no_texto(&mut self, efeito: &str) -> Vec<(String, Rolagem)> {
        let termos: Vec<String> = NO_TEXTO.find_iter(efeito).flatten().map(|m| m.as_str().to_string()).collect();
        termos.into_iter().map(|t| { let r = self.avaliar(&t, 0.0); (t, r) }).collect()
    }
}

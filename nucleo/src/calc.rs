//! Contas da ficha.
use crate::loja::{Artefato, NivelXp, Personagem};
use crate::regras::{Reacao, Regras};
use fancy_regex::{Captures, Regex};
use std::sync::LazyLock;

pub const ATRIBUTOS: [&str; 6] = ["Força", "Destreza", "Resistência", "Inteligência", "Espírito", "Vitalidade"];
pub const TIPOS_DANO: [&str; 3] = ["Ataque", "Maestria Elemental", "Maestria Elemental e Ataque"];
pub const SET_NOMES: [&str; 5] = ["Colar", "Luvas", "Relógio", "Peitoral", "Capa"];
pub const SET_STATUS: [&str; 9] = ["Vida", "Ataque", "Defesa", "Energia", "Precisão", "Desvio", "Maestria Elemental", "Crítico", "Dano Crítico"];
const LIVRES: &[&str] = &["Vida", "Ataque", "Defesa", "Energia", "Precisão", "Desvio", "Maestria Elemental"];
pub const SET_PRINCIPAIS: [&[&str]; 5] = [&["Vida"], &["Ataque"], LIVRES, LIVRES, &["Ataque", "Maestria Elemental", "Crítico", "Dano Crítico"]];
pub const PONTOS_PADRAO: i32 = 5;
/// base do acerto, somada à Precisão que aparece no Status
pub const BASE_ACERTO: f64 = 0.05;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status { pub nivel: i32, pub vida: f64, pub energia: f64, pub ataque: f64, pub precisao: f64, pub critico: f64, pub maestria: f64, pub defesa: f64, pub desvio: f64, pub dano_critico: f64, pub status_dano: String }
impl Status {
    /// o número que a arma multiplica pelo Rank
    pub fn base(&self) -> f64 { match self.status_dano.as_str() { "Ataque" => self.ataque, "Maestria Elemental" => self.maestria, "Maestria Elemental e Ataque" => self.ataque + self.maestria, _ => 0.0 } }
    pub fn vida_max(&self) -> i32 { arred(self.vida) }
    pub fn energia_max(&self) -> i32 { arred(self.energia) }
}

/// arredonda como na planilha: 0,5 sobe
pub fn arred(v: f64) -> i32 { ((v * 1e9).round_ties_even() / 1e9).round() as i32 }
pub fn lim(v: i32, a: i32, b: i32) -> i32 { v.min(b).max(a) }

pub fn cor_elemento(e: &str) -> &'static str {
    match e { "Anemo" => "#2FA187", "Cryo" => "#4BA6CC", "Dendro" => "#5E9A24", "Electro" => "#8E4FCB", "Geo" => "#C27A16", "Hydro" => "#2468C8", "Pyro" => "#D2401F", "Quantum" => "#4A3AA8", "Imaginário" => "#B59A1C", _ => "#7A4E9E" }
}
/// cor do dado da reação: a do elemento escrito no termo ("2d6 Cryo"); sem elemento, as duas da reação
pub fn cor_reacao(termo: &str, r: &Reacao, elementos: &[String]) -> String {
    let palavras: Vec<String> = termo.split(|c: char| !c.is_alphanumeric()).map(|p| p.to_lowercase()).collect();
    if let Some(e) = elementos.iter().find(|e| palavras.contains(&e.to_lowercase())) { return cor_elemento(e).into(); }
    if r.e1 == r.e2 { cor_elemento(&r.e1).into() } else { format!("{}|{}", cor_elemento(&r.e1), cor_elemento(&r.e2)) }
}

/// vale a escolha do jogador; sem escolha, o status da arma
pub fn tipo(p: &Personagem, r: &Regras) -> String { if TIPOS_DANO.contains(&p.status_dano.as_str()) { p.status_dano.clone() } else { r.status_arma.get(&p.arma).cloned().unwrap_or_default() } }

// ---- artefatos: 1 principal + secundários; cada secundário vale base + base x pontos colocados
/// principal com 3, 4 e 5 estrelas; secundário com 3, 4 e 5 estrelas
fn art_valor(status: &str) -> Option<[f64; 6]> {
    Some(match status {
        "Vida" => [60.0, 80.0, 100.0, 17.0, 21.0, 28.0],
        "Ataque" | "Defesa" | "Maestria Elemental" => [8.0, 16.5, 26.0, 2.0, 4.0, 8.0],
        "Energia" => [6.0, 9.0, 12.0, 1.5, 2.5, 3.5],
        "Precisão" => [0.09, 0.16, 0.24, 0.025, 0.04, 0.07],
        "Desvio" => [0.09, 0.12, 0.22, 0.025, 0.035, 0.065],
        "Crítico" => [0.16, 0.24, 0.32, 0.025, 0.04, 0.055],
        "Dano Crítico" => [0.321, 0.482, 0.642, 0.05, 0.08, 0.11],
        _ => return None,
    })
}
pub fn valor_artefato(status: &str, estrelas: i32, principal: bool) -> f64 { if !(3..=5).contains(&estrelas) { return 0.0; } art_valor(status).map_or(0.0, |v| v[(estrelas - 3) as usize + if principal { 0 } else { 3 }]) }
pub fn qtd_secundarios(estrelas: i32) -> usize { match estrelas { 3 => 2, 4 => 3, 5 => 5, _ => 0 } }
pub fn pontos_livres(a: &Artefato) -> i32 { a.total - a.pontos.iter().sum::<i32>() }
/// bônus de uma peça num status; sem estrelas, valem os números digitados na versão antiga
pub fn set_peca(p: &Personagem, peca: usize, s: usize) -> f64 {
    let a = &p.artefatos[peca]; if a.estrelas == 0 { return p.set[peca * 9 + s]; } let n = SET_STATUS[s];
    (if a.principal == n { valor_artefato(n, a.estrelas, true) } else { 0.0 }) + (0..qtd_secundarios(a.estrelas)).filter(|&i| a.secundarios[i] == n).map(|i| valor_artefato(n, a.estrelas, false) * (1 + a.pontos[i]) as f64).sum::<f64>()
}
/// mantém a peça dentro das regras: principal permitido, secundários sem repetir e sem o principal, pontos só onde há status
pub fn arrumar(p: &mut Personagem) {
    for (k, a) in p.artefatos.iter_mut().enumerate() {
        if !(3..=5).contains(&a.estrelas) { a.estrelas = 0; }
        if !SET_PRINCIPAIS[k].contains(&a.principal.as_str()) { a.principal = SET_PRINCIPAIS[k][0].into(); }
        let q = qtd_secundarios(a.estrelas);
        for i in 0..5 {
            let n = a.secundarios[i].clone();
            if !SET_STATUS.contains(&n.as_str()) || n == a.principal || a.secundarios[..i].contains(&n) { a.secundarios[i].clear(); }
            if i >= q || a.secundarios[i].is_empty() || a.pontos[i] < 0 { a.pontos[i] = 0; }
        }
        if a.total < 0 { a.total = PONTOS_PADRAO.max(a.pontos.iter().sum()); } // peça nova ou salva quando os pontos eram um total só
    }
}

pub fn modificador(a: i32) -> i32 {
    if a <= 1 { return -5; }
    const T: [(i32, i32); 13] = [(4, -4), (7, -3), (10, -2), (13, 0), (16, 1), (19, 2), (22, 3), (25, 4), (28, 5), (31, 6), (34, 7), (37, 8), (39, 9)];
    T.iter().find(|(t, _)| a <= *t).map_or(10, |(_, m)| *m)
}
fn com_atri(dados: &str, a: i32) -> String { if a == 0 { dados.into() } else { format!("{dados} + {a}") } }
/// o Atri da arma entra direto na rolagem (1d6 + Atri + conta), e não no Ataque ou na Maestria
pub fn dados_arma(p: &Personagem) -> String { com_atri(&p.dados, arred(p.atri)) }
/// o Memosprite soma o Atri da arma em dobro
pub fn dados_memo(p: &Personagem) -> String { com_atri(&p.memo_dados, arred(p.atri) * 2) }

pub fn status(p: &Personagem, r: &Regras, nivel: i32) -> Status {
    let l = r.linha_arma.get(&p.arma).copied().unwrap_or(2);
    let parte = |c: char, q: i32| (0..q).map(|i| p.atributos[i as usize] as f64 * r.n(c, l + i)).sum::<f64>();
    let soma = |c| parte(c, 6); let duas = |c| parte(c, 2); let set = |s| (0..5).map(|k| set_peca(p, k, s)).sum::<f64>();
    let b = r.bonus_classe.get(&p.classe).copied().unwrap_or_default(); let n = nivel as f64;
    Status { nivel, status_dano: tipo(p, r),
        vida: soma('L') + r.vida_nivel * n + set(0) + b[0], energia: soma('J') + r.energia_nivel * n + set(3) + b[1],
        ataque: 5.0 + n + duas('C') + set(1), precisao: 0.05 + duas('D') + set(4) + b[2], critico: 0.05 + duas('E') + set(7),
        maestria: 5.0 + n + soma('I') + set(6) + b[3], defesa: 5.0 + n + soma('G') + set(2) + b[4], desvio: 0.05 + soma('F') + set(5), dano_critico: 0.5 + set(8) + b[5] }
}
/// bônus temporários, na ordem do quadro Status
pub const STATUS_BONUS: [&str; 7] = ["Ataque", "Precisão", "Crítico", "Maestria Elemental", "Defesa", "Desvio", "Dano Crítico"];
pub fn em_porcento(status: &str) -> bool { matches!(status, "Precisão" | "Crítico" | "Desvio" | "Dano Crítico") }
/// os temporários, os efeitos ativos das habilidades personalizadas, o Gelo Sólido e as passivas da arma; nada disso passa para o Memosprite
pub fn bonus(p: &Personagem) -> [f64; 7] { let mut b = [p.bonus_ataque, p.bonus_precisao, p.bonus_critico, p.bonus_maestria, p.bonus_defesa + gelo(p), p.bonus_desvio, p.bonus_dano_critico]; for (x, y) in b.iter_mut().zip(crate::armas::bonus(p)) { *x += y; } for h in p.personalizadas.iter().filter(|h| h.efeito_ativo) { if let Some(i) = STATUS_BONUS.iter().position(|s| *s == h.efeito_status) { b[i] += h.efeito_valor; } } b }
/// Gelo Sólido: a Defesa temporária ativa
fn gelo(p: &Personagem) -> f64 { if crate::regras::elem(&p.visao) == "Cryo" { p.passiva as f64 } else { 0.0 } }
/// o que pinta o Status: tudo menos a passiva fixa da arma, que não é temporária
pub fn bonus_temporario(p: &Personagem) -> [f64; 7] { let mut b = bonus(p); if crate::armas::tipo(&p.arma) != "lanca" { for (x, y) in b.iter_mut().zip(crate::armas::bonus(p)) { *x -= y; if x.abs() < 1e-9 { *x = 0.0; } } } b }
pub fn com_bonus(s: &Status, p: &Personagem) -> Status {
    let b = bonus(p); Status { ataque: (s.ataque + b[0]).max(0.0), precisao: s.precisao + b[1], critico: s.critico + b[2], maestria: (s.maestria + b[3]).max(0.0), defesa: (s.defesa + b[4]).max(0.0), desvio: s.desvio + b[5], dano_critico: (s.dano_critico + b[6]).max(0.0), ..s.clone() }
}
pub fn memosprite(s: &Status) -> Status { Status { vida: s.vida * 3.0, energia: 0.0, ataque: s.ataque * 2.0, precisao: s.precisao / 2.0, maestria: s.maestria * 2.0, defesa: s.defesa * 2.0, desvio: s.desvio / 2.0, ..s.clone() } }

pub fn nivel(t: &[NivelXp], xp: i32) -> i32 { t.iter().filter(|n| xp >= n.xp).map(|n| n.nivel).max().unwrap_or(1).max(1) }
pub fn pontos(t: &[NivelXp], nivel: i32, p: &Personagem, iniciais: i32) -> i32 { iniciais + t.iter().filter(|n| n.nivel <= nivel).map(|n| n.pontos).sum::<i32>() - p.atributos.iter().map(|a| a - 5).sum::<i32>() }
pub fn tabela_padrao() -> Vec<NivelXp> { (1..=20).map(|n| NivelXp { nivel: n, xp: 50 * n * (n - 1), pontos: if n == 1 { 0 } else { 3 } }).collect() }

/// base de 5% + Precisão; o Desvio só entra se o alvo desviou
pub fn chance_acerto(precisao: f64, desvio: f64) -> f64 { (BASE_ACERTO + precisao - desvio).clamp(0.0, 1.0) }

/// nas reações, mostra ao lado quanto vale a Maestria: "150% da Maestria" vira "150% da Maestria (107)"
pub fn com_maestria(t: &str, s: &Status) -> String {
    static M: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)% (?:da )?Maestria(?: Elemental)?").unwrap());
    M.replace_all(t, |m: &Captures| format!("{} ({})", &m[0], arred(s.maestria * m[1].parse::<f64>().unwrap_or(0.0) / 100.0))).into_owned()
}
/// troca "30% da sua Vida Máxima" pelo número da ficha
pub fn efeito(t: &str, s: &Status) -> String {
    static VIDA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)% da (?:sua )?Vida Máxima(?! do alvo)(?: do usuário)?").unwrap());
    static MAES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)% da Maestria Elemental do usuário").unwrap());
    let parte = |v: f64, m: &Captures| arred(v * m[1].parse::<f64>().unwrap_or(0.0) / 100.0).to_string();
    let t = VIDA.replace_all(t, |m: &Captures| parte(s.vida, m)).into_owned();
    MAES.replace_all(&t, |m: &Captures| parte(s.maestria, m)).into_owned()
}

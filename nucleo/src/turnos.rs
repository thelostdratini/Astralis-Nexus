//! O que uma reação deixa no alvo e continua causando dano nos turnos seguintes, lido do próprio texto das regras.
use crate::calc::arred;
use crate::regras::Reacao;
use fancy_regex::Regex;
use std::sync::LazyLock;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Continuo { pub nome: String, /** "1d6", ou vazio quando é % da Vida */ pub dados: String, pub elemento: String, /** Maestria já calculada */ pub fixo: i32, /** % da Vida Máxima do alvo */ pub vida: i32, pub turnos: i32, /** Estilhaçar: os dados que saem quando o alvo congelado recebe um ataque */ pub quebra: String, /** Terreno difícil: os inimigos rolam o acerto duas vezes e ficam com a maior */ pub terreno: bool, /** Defesa, dano guardado e Dano de Ruptura: um dos `TIPOS`, ou vazio */ pub tipo: String, /** dano que ainda vai sair */ pub guardado: i32, /** entrou nesta rodada: os turnos só contam a partir da próxima */ pub novo: bool }
/// "divergencia": tira `fixo` de Defesa. "metade": corta a Defesa pela metade. "adiado": o dano guardado sai no início do turno do inimigo.
/// "acumulo": guarda todo o dano e solta `fixo` vezes no fim do último turno. "ruptura": os ataques ignoram a Defesa; "ruptura_ataques": o mesmo, contando ataques em vez de turnos
/// "queimado": `guardado` acúmulos; "marcas": `guardado` marcas e `fixo` já separadas para o acerto do próximo ataque; "impedimento": o alvo não age
/// "enraizado" avisa que o alvo não sai do lugar; "atraso" não tem regra: só o nome e os turnos
pub const TIPOS: [&str; 11] = ["enraizado", "atraso", "divergencia", "metade", "adiado", "acumulo", "ruptura", "ruptura_ataques", "queimado", "marcas", "impedimento"];
/// o que uma reação causa por esta regra não pode ser reduzido por nada
const IRREDUTIVEL: &str = "Dano irredutível: ignora Defesa, Armadura, Escudo e Resistências";
impl Continuo {
    pub fn e(&self, tipo: &str) -> bool { self.tipo == tipo }
    /// é da área ou de quem ataca: continua mesmo se o alvo cair
    pub fn fica(&self) -> bool { self.terreno || self.e("ruptura") || self.e("ruptura_ataques") }
    /// a ordem dentro de um turno: início do turno do inimigo, o que só conta tempo, dano do fim do turno, o acumulado e o começo do próximo
    pub fn ordem(&self) -> i32 { if self.e("adiado") { 0 } else if self.terreno || !self.quebra.is_empty() || self.e("divergencia") || self.e("metade") || self.e("ruptura") || self.e("impedimento") || self.e("enraizado") || self.e("atraso") { 1 } else if self.e("acumulo") { 3 } else if self.no_inicio() { 4 } else { 2 } }
    /// não conta turnos: fica até o combate acabar
    pub fn sem_fim(&self) -> bool { self.e("queimado") || self.e("marcas") }
    pub fn falta(&self) -> String { if self.sem_fim() { return "até o fim do combate".into(); } let u = if self.e("ruptura_ataques") { "ataque" } else { "turno" }; if self.turnos == 1 { format!("falta 1 {u}") } else { format!("faltam {} {u}s", self.turnos) } }
    fn do_tipo(&self) -> Option<String> { Some(match self.tipo.as_str() {
        "divergencia" => format!("−{} de Defesa. O alvo fica mais vulnerável aos ataques", self.fixo), "metade" => "A Defesa do alvo cai pela metade".into(),
        "adiado" => format!("{} de dano guardado: sai no início do turno do inimigo. {IRREDUTIVEL}", self.guardado),
        "acumulo" => format!("{} de dano guardado: todo dano no alvo entra aqui e sai {}no fim {}. {IRREDUTIVEL}", self.guardado, if self.fixo == 2 { "em dobro " } else { "" }, if self.turnos > 1 { "do próximo turno" } else { "deste turno" }),
        "queimado" => format!("{}: {}d6 de Dano Pyro no fim do turno", if self.guardado == 1 { "1 acúmulo de 6".into() } else { format!("{} acúmulos de 6", self.guardado) }, self.guardado),
        "marcas" => format!("{}{}{}", if self.guardado == 1 { "1 marca de 6".into() } else { format!("{} marcas de 6", self.guardado) }, if self.guardado >= 6 { ". O próximo ataque com Dano Elétrico causa o dobro" } else { "" }, if self.fixo > 0 { format!(". Próximo ataque: +{}% de Acerto", self.fixo * 2) } else { String::new() }),
        "impedimento" => "O alvo não pode realizar ações".into(), "enraizado" => "O alvo não pode sair do lugar".into(), "atraso" => String::new(),
        "ruptura" | "ruptura_ataques" => "Dano de Ruptura: os ataques ignoram a Defesa do alvo".into(), _ => return None }) }
    pub fn irredutivel() -> &'static str { IRREDUTIVEL }
    /// a % da Vida (Parasita Dimensional) age no início do turno; o resto, no fim
    pub fn no_inicio(&self) -> bool { self.vida > 0 }
    /// `fisico`: o atributo da arma que entra no dano físico, como "39 de Ataque"
    pub fn descricao(&self, fisico: &str) -> String { if let Some(t) = self.do_tipo() { t } else if self.terreno { "Todos os inimigos rolam o acerto duas vezes e ficam com a maior rolagem".into() } else if !self.quebra.is_empty() { format!("Quebra no próximo ataque que acertar. Estilhaçar: {} + {fisico}", self.quebra) } else if self.vida > 0 { format!("{}% da Vida Máxima do alvo no início do turno; você recupera metade", self.vida) } else { format!("{}{}{} no fim do turno", self.dados, if self.fixo > 0 { format!(" + {}", self.fixo) } else { String::new() }, if self.elemento.is_empty() { String::new() } else { format!(" de Dano {}", self.elemento) }) } }
}
macro_rules! re { ($n:ident, $r:expr) => { static $n: LazyLock<Regex> = LazyLock::new(|| Regex::new($r).unwrap()); }; }
re!(CAUSANDO, r"(?i)por (\d+) turnos?, causando (\d+d\d+) de dano (\p{L}+)(?: \+ (\d+)% da maestria)?");
re!(NO_DANO, r"(?i)(\d+d\d+)(?: (\p{L}+))? por (\d+) turno");
re!(RETIRA, r"(?i)por (\d+) turnos? retira (\d+)% da vida máxima");
re!(ESTILHACAR, r"(?i)por (\d+) turnos?\b.*estilhaçar\D*(\d+d\d+)");
re!(APLICA, r"(?i)aplica queimadura");
re!(ADIA, r"(?i)armazena o dano.*libera no próximo turno");
re!(ACUMULA, r"(?i)fim do próximo turno, todo o dano acumulado é liberado( em dobro)?");
re!(DIVERGE, r"(?i)(?:por (\d+) turnos?\b.*)?aplica divergência");
re!(METADE, r"(?i)reduz a defesa pela metade por (\d+) turno");
re!(PROXIMOS, r"(?i)próximos (\d+) ataques ignoram armadura");
re!(VIRA_RUPTURA, r"(?i)por (\d+) turnos?\b.*todo dano.*se transforma em dano de ruptura");
re!(TERRENO, r"(?i)por (\d+) turnos?\b.*terreno difícil");
re!(AUMENTA, r"(?i)^\s*aumen?ta o dano em (\d+)%"); // na planilha está "Aumeta"

/// Aceleração: quantos % o dano final de quem aplicou a reação aumenta
pub fn aumento(x: &Reacao) -> i32 { AUMENTA.captures(&x.efeito).ok().flatten().and_then(|m| m[1].parse().ok()).unwrap_or(0) }

fn do_texto(x: &Reacao, nome: &str, maestria: f64) -> Option<Continuo> {
    let m = CAUSANDO.captures(&x.efeito).ok()??; let n = |i: usize| m.get(i).and_then(|x| x.as_str().parse::<i32>().ok()).unwrap_or(0);
    Some(Continuo { nome: nome.into(), dados: m[2].into(), elemento: m[3].into(), fixo: arred(maestria * n(4) as f64 / 100.0), turnos: n(1), ..Default::default() })
}
/// o dano desta reação não sai na hora: fica guardado
pub fn guarda(x: &Reacao) -> bool { ADIA.is_match(&x.efeito).unwrap_or(false) || ACUMULA.is_match(&x.efeito).unwrap_or(false) }
/// tudo o que esta reação deixa no alvo; `guardado` é o dano da reação que ainda vai sair
pub fn deixa(x: &Reacao, todas: &[Reacao], maestria: f64, nivel: i32, guardado: i32) -> Vec<Continuo> {
    let mut l = Vec::new(); let queima = x.nome == "Queimadura";
    if queima || APLICA.is_match(&x.efeito).unwrap_or(false) { l.extend(todas.iter().find(|r| r.nome == "Queimadura").and_then(|r| do_texto(r, "Queimadura", maestria))); }
    if !queima { l.extend(do_texto(x, &x.nome, maestria)); }
    if let Ok(Some(m)) = NO_DANO.captures(&x.dano) { l.push(Continuo { nome: x.nome.clone(), dados: m[1].into(), elemento: m.get(2).map_or(String::new(), |e| e.as_str().into()), turnos: m[3].parse().unwrap_or(0), ..Default::default() }); }
    if let Ok(Some(m)) = RETIRA.captures(&x.efeito) { l.push(Continuo { nome: x.nome.clone(), vida: m[2].parse().unwrap_or(0), turnos: m[1].parse().unwrap_or(0), ..Default::default() }); }
    if let Ok(Some(m)) = ESTILHACAR.captures(&x.efeito) { l.push(Continuo { nome: x.nome.clone(), elemento: x.e1.clone(), quebra: m[2].into(), turnos: m[1].parse().unwrap_or(0), novo: true, ..Default::default() }); }
    if let Ok(Some(m)) = TERRENO.captures(&x.efeito) { l.push(Continuo { nome: "Terreno difícil".into(), elemento: "Geo".into(), terreno: true, turnos: m[1].parse().unwrap_or(0), ..Default::default() }); }
    let mut tipo = |nome: &str, tipo: &str, turnos: i32, fixo: i32, guardado: i32| l.push(Continuo { nome: nome.into(), elemento: x.e2.clone(), tipo: tipo.into(), turnos, fixo, guardado, ..Default::default() });
    let cap = |r: &Regex| r.captures(&x.efeito).ok().flatten().map(|m| (1..m.len()).map(|i| m.get(i).map(|t| t.as_str().to_string())).collect::<Vec<_>>()); let num = |v: &[Option<String>], ou: i32| v.first().cloned().flatten().and_then(|t| t.parse().ok()).unwrap_or(ou);
    if let Some(m) = cap(&DIVERGE) { tipo("Divergência", "divergencia", num(&m, 2), 25 * nivel, 0); }
    if let Some(m) = cap(&METADE) { tipo(&x.nome, "metade", num(&m, 0), 0, 0); }
    if cap(&ADIA).is_some() { tipo(&x.nome, "adiado", 1, 1, guardado); }
    if let Some(m) = cap(&ACUMULA) { tipo(&x.nome, "acumulo", 2, if m[0].is_some() { 2 } else { 1 }, guardado); }
    if let Some(m) = cap(&PROXIMOS) { tipo(&x.nome, "ruptura_ataques", num(&m, 0), 0, 0); }
    if let Some(m) = cap(&VIRA_RUPTURA) { tipo(&x.nome, "ruptura", num(&m, 0), 0, 0); }
    l.retain(|c| c.turnos > 0); l
}
/// o que uma habilidade personalizada pode aplicar no alvo, com a duração de costume. Onde já existe uma regra, vale a mesma
pub const DA_HABILIDADE: [(&str, i32); 13] = [("Queimadura", 3), ("Congelamento", 2), ("Atraso", 1), ("Impedimento", 2), ("Enraizado", 1), ("Petrificação", 1), ("Geada", 2), ("Carregado", 1), ("Eletricamente Carregado", 3), ("Divergência", 2), ("Ruptura", 3), ("Parasita Dimensional", 2), ("Terreno difícil", 2)];
pub fn da_lista(nome: &str) -> bool { DA_HABILIDADE.iter().any(|x| x.0 == nome) }
/// Carregado conta marcas, até 6; o resto, turnos ou ataques
pub fn maximo(nome: &str) -> i32 { if nome == "Carregado" { crate::visoes::LIMITE } else { 99 } }
pub fn unidade(nome: &str, n: i32) -> String { let u = match nome { "Carregado" => "marca", "Ruptura" => "ataque", _ => "turno" }; if n == 1 { u.into() } else { format!("{u}s") } }
pub fn da_habilidade(nome: &str, turnos: i32, todas: &[Reacao], maestria: f64, nivel: i32) -> Option<Continuo> {
    let de = |r: &str| todas.iter().find(|x| x.nome == r).and_then(|x| deixa(x, todas, maestria, nivel, 0).into_iter().find(|c| c.nome == r)); let tipo = |t: &str, e: &str, fixo: i32| Some(Continuo { elemento: e.into(), tipo: t.into(), fixo, ..Default::default() });
    let c = match nome { "Petrificação" => de("Prisão Glacial"), "Atraso" => tipo("atraso", "Imaginário", 0), "Impedimento" => tipo("impedimento", "Imaginário", 0), "Enraizado" => tipo("enraizado", "Dendro", 0), "Geada" => tipo("metade", "Cryo", 0), "Divergência" => tipo("divergencia", "Quantum", 25 * nivel),
        "Carregado" => tipo("marcas", "Electro", 0).map(|c| Continuo { guardado: turnos, ..c }), "Terreno difícil" => Some(Continuo { elemento: "Geo".into(), terreno: true, ..Default::default() }), n if da_lista(n) => de(n), _ => None }?;
    Some(Continuo { nome: nome.into(), turnos, ..c })
}
/// o mesmo efeito não acumula: renova os turnos e fica com a maior Maestria
pub fn juntar(l: &mut Vec<Continuo>, novos: Vec<Continuo>) {
    for n in novos { match l.iter_mut().find(|c| c.nome == n.nome) { Some(c) => { let fixo = c.fixo.max(n.fixo); let guardado = c.guardado + n.guardado; let turnos = if n.e("acumulo") { c.turnos } else { c.turnos.max(n.turnos) }; *c = Continuo { fixo, turnos, guardado, ..n }; } /* o acúmulo não renova, senão nunca sairia */ None => l.push(n) } }
}

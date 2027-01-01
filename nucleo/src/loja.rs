//! Fichas e configurações no disco, no mesmo formato XML da versão antiga: as fichas de antes abrem aqui, e as daqui abrem lá.
use crate::calc;
use rand::Rng;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Artefato { pub estrelas: i32, pub total: i32, pub principal: String, pub secundarios: [String; 5], pub pontos: [i32; 5] }
impl Default for Artefato { fn default() -> Self { Artefato { estrelas: 0, total: -1, principal: String::new(), secundarios: Default::default(), pontos: [0; 5] } } }

/// uma habilidade criada pelo jogador ou um item do inventário; o número só vale enquanto o programa está aberto e diz à tela de quem é cada campo
#[derive(Clone, Debug)]
pub struct Anotado { pub num: usize, pub nome: String, pub descricao: String, pub quantidade: i32, /** EXP gasto na habilidade */ pub exp: i32, /** foto do item */ pub imagem: String, /** o que a habilidade causa: o dado, o texto do efeito temporário e o bônus dele no Status */ pub dado: String, pub efeito: String, pub efeito_status: String, pub efeito_valor: f64, pub efeito_ativo: bool, /** o que aplica no alvo: um nome de `turnos::DA_HABILIDADE` e quantos turnos */ pub aplica: Vec<(String, i32)> }
impl Anotado {
    pub fn titulo(&self) -> String { let n = self.nome.trim(); if n.is_empty() { "Habilidade sem nome".into() } else { n.into() } }
    /// o que dá para rolar: o campo Dado ou, sem ele, os dados escritos na descrição e no efeito. Cada um tem a sua soma
    pub fn rolagens(&self) -> Vec<String> { let d = self.dado.trim(); if crate::dado::valido(d) { vec![d.into()] } else { crate::dado::Dado::no_texto(&format!("{}\n{}", self.descricao, self.efeito)) } }
    /// basta ter algo escrito para poder ativar; o efeito é opcional
    pub fn pode_ativar(&self) -> bool { [&self.nome, &self.descricao, &self.dado].iter().any(|t| !t.trim().is_empty()) || !self.efeito_texto().is_empty() || !self.aplica.is_empty() }
    /// o efeito temporário numa linha: o bônus e o texto
    pub fn efeito_texto(&self) -> String {
        let v = self.efeito_valor; let b = if self.efeito_status.is_empty() || v == 0.0 { String::new() } else { format!("{}{} de {}", if v > 0.0 { "+" } else { "" }, if crate::calc::em_porcento(&self.efeito_status) { crate::textos::pc(v) } else { crate::textos::nm(v) }, self.efeito_status) };
        [b.as_str(), self.efeito.trim()].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join("   •   ")
    }
}
impl PartialEq for Anotado { fn eq(&self, o: &Self) -> bool { self.nome == o.nome && self.descricao == o.descricao && self.quantidade == o.quantidade && self.exp == o.exp && self.imagem == o.imagem && self.dado == o.dado && self.efeito == o.efeito && self.efeito_status == o.efeito_status && self.efeito_valor == o.efeito_valor && self.efeito_ativo == o.efeito_ativo && self.aplica == o.aplica } }
impl Default for Anotado { fn default() -> Self { static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1); Anotado { num: N.fetch_add(1, std::sync::atomic::Ordering::Relaxed), nome: String::new(), descricao: String::new(), quantidade: 1, exp: 0, imagem: String::new(), dado: String::new(), efeito: String::new(), efeito_status: String::new(), efeito_valor: 0.0, efeito_ativo: false, aplica: Vec::new() } } }

/// EXP de cada nível de uma habilidade, e o máximo que cabe em cada conta
pub const EXP_HAB: i32 = 500;
pub const EXP_MAX: i32 = 100_000_000;
pub const DINHEIRO_MAX: i32 = 999_999_999;

#[derive(Clone, Debug, PartialEq)]
pub struct Personagem {
    pub personalizadas: Vec<Anotado>, pub itens: Vec<Anotado>, pub dinheiro: i32, pub alvo_vida_max: i32, pub alvo_defesa: i32, /** Defesa ou HP temporário da Visão que ainda resta */ pub passiva: i32, pub passiva_total: i32, /** perícia: ranks comprados, 5 por nível */ pub agilidade: i32, /** EXP de habilidades ainda não gasto; é separado do EXP do nível */ pub exp_hab: i32, /** EXP gasto nas habilidades de classe: classe, nome e quanto */ pub exp_classe: Vec<(String, String, i32)>, /** Lança: acertos seguidos */ pub arma_seguidos: i32, /** a condição da arma (longa distância, perto dos inimigos) está desligada */ pub arma_fora: bool, /** Cryo ou Geo aplicado em si mesmo */ pub elemento_proprio: String, /** energia do Impedimento ou habilidades do Inundar */ pub visao_carga: i32, pub alvo_efeitos: Vec<crate::turnos::Continuo>,
    pub id: String, pub nome: String, pub titulo: String, pub arma: String, pub visao: String, pub classe: String, pub sexo: String, pub idade: String, pub altura: String, pub rank: String, pub dados: String, pub anotacoes: String, pub arma_descricao: String, pub status_dano: String,
    pub atributos: [i32; 6], pub set: [f64; 45], pub atri: f64, pub xp: i32,
    pub vida_perdida: i32, pub energia_gasta: i32, pub memo_vida_perdida: i32, pub memo_nome: String, pub memo_dados: String, pub memo_ataca: bool,
    pub retrato: String, pub arma_imagem: String, pub memo_imagem: String, pub set_imagens: [String; 5], pub artefatos: [Artefato; 5],
    pub alvo_elemento: String, pub desvio_base: bool, pub alvo_desvio: f64,
    pub bonus_precisao: f64, pub bonus_critico: f64, pub bonus_dano: f64, pub bonus_ataque: f64, pub bonus_maestria: f64, pub bonus_defesa: f64, pub bonus_desvio: f64, pub bonus_dano_critico: f64, pub alvo_vida: i32,
}
impl Default for Personagem {
    fn default() -> Self {
        Personagem { personalizadas: Vec::new(), itens: Vec::new(), dinheiro: 0, alvo_vida_max: 0, alvo_defesa: 0, passiva: 0, passiva_total: 0, agilidade: 0, exp_hab: 0, exp_classe: Vec::new(), arma_seguidos: 0, arma_fora: false, elemento_proprio: String::new(), visao_carga: 0, alvo_efeitos: Vec::new(), id: novo_id(), nome: String::new(), titulo: String::new(), arma: String::new(), visao: String::new(), classe: String::new(), sexo: "Masculino".into(), idade: String::new(), altura: String::new(), rank: "E".into(), dados: "1d6".into(), anotacoes: String::new(), arma_descricao: String::new(), status_dano: String::new(),
            atributos: [5; 6], set: [0.0; 45], atri: 0.0, xp: 0, vida_perdida: 0, energia_gasta: 0, memo_vida_perdida: 0, memo_nome: String::new(), memo_dados: "2d6".into(), memo_ataca: true,
            retrato: String::new(), arma_imagem: String::new(), memo_imagem: String::new(), set_imagens: Default::default(), artefatos: Default::default(), alvo_elemento: String::new(), desvio_base: false, alvo_desvio: 0.05,
            bonus_precisao: 0.0, bonus_critico: 0.0, bonus_dano: 0.0, bonus_ataque: 0.0, bonus_maestria: 0.0, bonus_defesa: 0.0, bonus_desvio: 0.0, bonus_dano_critico: 0.0, alvo_vida: 0 }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NivelXp { pub nivel: i32, pub xp: i32, pub pontos: i32 }
#[derive(Clone, Debug, PartialEq)]
pub struct Config { pub som: bool, pub bordas: String, pub pontos_iniciais: i32, pub niveis: Vec<NivelXp>, pub regras: Option<String>, pub ultimo_id: String }
impl Default for Config { fn default() -> Self { Config { som: true, bordas: String::new(), pontos_iniciais: 40, niveis: Vec::new(), regras: None, ultimo_id: String::new() } } }

pub fn novo_id() -> String { format!("{:032x}", rand::thread_rng().gen::<u128>()) }

// ---- XML
type No<'a, 'b> = roxmltree::Node<'a, 'b>;
fn filho<'a, 'b>(n: No<'a, 'b>, nome: &str) -> Option<No<'a, 'b>> { n.children().find(|c| c.is_element() && c.tag_name().name() == nome) }
fn txt(n: No) -> String { n.children().filter(|c| c.is_text()).map(|c| c.text().unwrap_or("")).collect() }
fn s(n: No, nome: &str, v: &mut String) { if let Some(c) = filho(n, nome) { *v = txt(c); } }
fn num<T: std::str::FromStr>(n: No, nome: &str, v: &mut T) -> Result<(), String> { if let Some(c) = filho(n, nome) { let t = txt(c); *v = t.trim().parse().map_err(|_| format!("O campo {nome} tem um valor inválido: {t}"))?; } Ok(()) }
fn itens(n: No, nome: &str) -> Option<Vec<String>> { filho(n, nome).map(|c| c.children().filter(|x| x.is_element()).map(txt).collect()) }
fn vetor<T: std::str::FromStr, const N: usize>(n: No, nome: &str, v: &mut [T; N]) -> Result<(), String> { if let Some(l) = itens(n, nome) { for (d, t) in v.iter_mut().zip(l) { *d = t.trim().parse().map_err(|_| format!("O campo {nome} tem um valor inválido: {t}"))?; } } Ok(()) }
fn textos<const N: usize>(n: No, nome: &str, v: &mut [String; N]) { if let Some(l) = itens(n, nome) { for (d, t) in v.iter_mut().zip(l) { *d = t; } } }

fn escapar(t: &str) -> String {
    let mut r = String::with_capacity(t.len());
    for c in t.chars() { match c { '&' => r += "&amp;", '<' => r += "&lt;", '>' => r += "&gt;", '\r' => r += "&#xD;", '\n' | '\t' => r.push(c), c if (c as u32) < 32 || c == '\u{FFFE}' || c == '\u{FFFF}' => {} c => r.push(c) } }
    r
}
struct Escrita(String);
impl Escrita {
    fn nova(raiz: &str) -> Self { Escrita(format!("<?xml version=\"1.0\"?>\r\n<{raiz} xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\r\n")) }
    fn t(&mut self, n: &str, v: &str) { if v.is_empty() { let _ = write!(self.0, "  <{n} />\r\n"); } else { let _ = write!(self.0, "  <{n}>{}</{n}>\r\n", escapar(v)); } }
    /// imagens: vazio quer dizer "não tem"
    fn op(&mut self, n: &str, v: &str) { if !v.is_empty() { self.t(n, v); } }
    fn v(&mut self, n: &str, v: impl std::fmt::Display) { let _ = write!(self.0, "  <{n}>{v}</{n}>\r\n"); }
    fn abre(&mut self, n: &str) { let _ = write!(self.0, "  <{n}>\r\n"); }
    fn fecha(&mut self, n: &str) { let _ = write!(self.0, "  </{n}>\r\n"); }
    fn lista<T: std::fmt::Display>(&mut self, n: &str, tipo: &str, l: &[T]) { self.abre(n); for x in l { self.v(tipo, x); } self.fecha(n); }
}

impl Personagem {
    pub fn de_xml(x: &str) -> Result<Personagem, String> {
        let d = roxmltree::Document::parse(x.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?; let n = d.root_element();
        if n.tag_name().name() != "Personagem" { return Err("Este arquivo não é uma ficha.".into()); }
        let mut p = Personagem::default();
        s(n, "Id", &mut p.id); s(n, "Nome", &mut p.nome); s(n, "Titulo", &mut p.titulo); s(n, "Arma", &mut p.arma); s(n, "Visao", &mut p.visao); s(n, "Classe", &mut p.classe); s(n, "Sexo", &mut p.sexo); s(n, "Idade", &mut p.idade); s(n, "Altura", &mut p.altura); s(n, "Rank", &mut p.rank); s(n, "Dados", &mut p.dados); s(n, "Anotacoes", &mut p.anotacoes); s(n, "ArmaDescricao", &mut p.arma_descricao); s(n, "StatusDano", &mut p.status_dano);
        vetor(n, "Atributos", &mut p.atributos)?; vetor(n, "Set", &mut p.set)?; num(n, "Atri", &mut p.atri)?; num(n, "Xp", &mut p.xp)?;
        num(n, "VidaPerdida", &mut p.vida_perdida)?; num(n, "EnergiaGasta", &mut p.energia_gasta)?; num(n, "MemoVidaPerdida", &mut p.memo_vida_perdida)?; s(n, "MemoNome", &mut p.memo_nome); s(n, "MemoDados", &mut p.memo_dados); num(n, "MemoAtaca", &mut p.memo_ataca)?;
        s(n, "Retrato", &mut p.retrato); s(n, "ArmaImagem", &mut p.arma_imagem); s(n, "MemoImagem", &mut p.memo_imagem); textos(n, "SetImagens", &mut p.set_imagens);
        if let Some(l) = filho(n, "Artefatos") { for (a, x) in p.artefatos.iter_mut().zip(l.children().filter(|c| c.is_element())) { num(x, "Estrelas", &mut a.estrelas)?; num(x, "Total", &mut a.total)?; s(x, "Principal", &mut a.principal); textos(x, "Secundarios", &mut a.secundarios); vetor(x, "Pontos", &mut a.pontos)?; } }
        s(n, "AlvoElemento", &mut p.alvo_elemento); num(n, "DesvioBase", &mut p.desvio_base)?; num(n, "AlvoDesvio", &mut p.alvo_desvio)?;
        num(n, "BonusPrecisao", &mut p.bonus_precisao)?; num(n, "BonusCritico", &mut p.bonus_critico)?; num(n, "BonusDano", &mut p.bonus_dano)?; num(n, "BonusAtaque", &mut p.bonus_ataque)?; num(n, "BonusMaestria", &mut p.bonus_maestria)?; num(n, "BonusDefesa", &mut p.bonus_defesa)?; num(n, "BonusDesvio", &mut p.bonus_desvio)?; num(n, "BonusDanoCritico", &mut p.bonus_dano_critico)?; num(n, "AlvoVida", &mut p.alvo_vida)?; num(n, "AlvoVidaMaxima", &mut p.alvo_vida_max)?; num(n, "AlvoDefesa", &mut p.alvo_defesa)?; s(n, "ElementoProprio", &mut p.elemento_proprio); num(n, "VisaoTemporaria", &mut p.passiva)?; num(n, "VisaoTemporariaTotal", &mut p.passiva_total)?; num(n, "VisaoCarga", &mut p.visao_carga)?; num(n, "Agilidade", &mut p.agilidade)?; p.agilidade = p.agilidade.clamp(0, crate::armas::AGILIDADE_MAX); num(n, "ArmaSeguidos", &mut p.arma_seguidos)?; p.arma_seguidos = p.arma_seguidos.clamp(0, crate::armas::SEQUENCIA_MAX); let mut fora = 0; num(n, "ArmaFora", &mut fora)?; p.arma_fora = fora == 1; p.alvo_vida_max = p.alvo_vida_max.max(p.alvo_vida);
        if let Some(l) = filho(n, "AlvoEfeitos") { for x in l.children().filter(|c| c.is_element()) { let mut c = crate::turnos::Continuo::default(); s(x, "Nome", &mut c.nome); s(x, "Dados", &mut c.dados); s(x, "Elemento", &mut c.elemento); num(x, "Fixo", &mut c.fixo)?; num(x, "Vida", &mut c.vida)?; num(x, "Turnos", &mut c.turnos)?; s(x, "Quebra", &mut c.quebra); let mut novo = 0; num(x, "Novo", &mut novo)?; c.novo = novo == 1; let mut terreno = 0; num(x, "Terreno", &mut terreno)?; c.terreno = terreno == 1; s(x, "Tipo", &mut c.tipo); num(x, "Guardado", &mut c.guardado)?; if !c.tipo.is_empty() && !crate::turnos::TIPOS.contains(&c.tipo.as_str()) { continue; } if c.sem_fim() { c.guardado = c.guardado.clamp(0, 6); c.fixo = c.fixo.clamp(0, 6); if c.e("queimado") { if c.guardado == 0 { continue; } c.dados = format!("{}d6", c.guardado); } } if !c.quebra.is_empty() && !crate::dado::valido(&c.quebra) { continue; } if c.turnos > 0 && (c.terreno || !c.tipo.is_empty() || c.vida > 0 || !c.quebra.is_empty() || crate::dado::valido(&c.dados)) { p.alvo_efeitos.push(c); } } }
        for (lista, onde) in [("HabilidadesPersonalizadas", &mut p.personalizadas), ("Inventario", &mut p.itens)] { if let Some(l) = filho(n, lista) { for x in l.children().filter(|c| c.is_element()) { let mut a = Anotado::default(); s(x, "Nome", &mut a.nome); s(x, "Descricao", &mut a.descricao); num(x, "Quantidade", &mut a.quantidade)?; num(x, "Exp", &mut a.exp)?; a.exp = a.exp.clamp(0, EXP_MAX); s(x, "Imagem", &mut a.imagem); s(x, "Dado", &mut a.dado); if !crate::dado::valido(&a.dado) { a.dado.clear(); } s(x, "Efeito", &mut a.efeito); s(x, "EfeitoStatus", &mut a.efeito_status); num(x, "EfeitoValor", &mut a.efeito_valor)?; if !crate::calc::STATUS_BONUS.contains(&a.efeito_status.as_str()) || !a.efeito_valor.is_finite() { a.efeito_status.clear(); a.efeito_valor = 0.0; } let mut ativo = 0; num(x, "EfeitoAtivo", &mut ativo)?; a.efeito_ativo = ativo == 1; let mut ap = String::new(); s(x, "Aplica", &mut ap); for t in ap.split(';') { if let Some((n, q)) = t.split_once(':') { if let Ok(q) = q.trim().parse::<i32>() { if crate::turnos::da_lista(n) && !a.aplica.iter().any(|y| y.0 == n) { a.aplica.push((n.into(), q.clamp(1, crate::turnos::maximo(n)))); } } } } onde.push(a); } } }
        num(n, "Dinheiro", &mut p.dinheiro)?; p.dinheiro = p.dinheiro.clamp(0, DINHEIRO_MAX);
        num(n, "ExpHabilidades", &mut p.exp_hab)?; p.exp_hab = p.exp_hab.clamp(0, EXP_MAX);
        if let Some(l) = filho(n, "HabilidadesExp") { for x in l.children().filter(|c| c.is_element()) { let mut h = (String::new(), String::new(), 0); s(x, "Classe", &mut h.0); s(x, "Nome", &mut h.1); num(x, "Exp", &mut h.2)?; h.2 = h.2.clamp(0, EXP_MAX); if h.2 > 0 { p.exp_classe.push(h); } } }
        Ok(p)
    }
    pub fn para_xml(&self) -> String {
        let mut e = Escrita::nova("Personagem");
        for (n, v) in [("Id", &self.id), ("Nome", &self.nome), ("Titulo", &self.titulo), ("Arma", &self.arma), ("Visao", &self.visao), ("Classe", &self.classe), ("Sexo", &self.sexo), ("Idade", &self.idade), ("Altura", &self.altura), ("Rank", &self.rank), ("Dados", &self.dados), ("Anotacoes", &self.anotacoes), ("ArmaDescricao", &self.arma_descricao), ("StatusDano", &self.status_dano)] { e.t(n, v); }
        e.lista("Atributos", "int", &self.atributos); e.lista("Set", "double", &self.set); e.v("Atri", self.atri); e.v("Xp", self.xp);
        e.v("VidaPerdida", self.vida_perdida); e.v("EnergiaGasta", self.energia_gasta); e.v("MemoVidaPerdida", self.memo_vida_perdida); e.t("MemoNome", &self.memo_nome); e.t("MemoDados", &self.memo_dados); e.v("MemoAtaca", self.memo_ataca);
        e.op("Retrato", &self.retrato); e.op("ArmaImagem", &self.arma_imagem); e.op("MemoImagem", &self.memo_imagem);
        e.abre("SetImagens"); for i in &self.set_imagens { if i.is_empty() { e.0 += "    <string xsi:nil=\"true\" />\r\n"; } else { e.t("string", i); } } e.fecha("SetImagens");
        e.abre("Artefatos"); for a in &self.artefatos { e.abre("Artefato"); e.v("Estrelas", a.estrelas); e.v("Total", a.total); e.t("Principal", &a.principal); e.abre("Secundarios"); for x in &a.secundarios { e.t("string", x); } e.fecha("Secundarios"); e.lista("Pontos", "int", &a.pontos); e.fecha("Artefato"); } e.fecha("Artefatos");
        e.t("AlvoElemento", &self.alvo_elemento); e.v("DesvioBase", self.desvio_base);
        for (n, v) in [("AlvoDesvio", self.alvo_desvio), ("BonusPrecisao", self.bonus_precisao), ("BonusCritico", self.bonus_critico), ("BonusDano", self.bonus_dano), ("BonusAtaque", self.bonus_ataque), ("BonusMaestria", self.bonus_maestria), ("BonusDefesa", self.bonus_defesa), ("BonusDesvio", self.bonus_desvio), ("BonusDanoCritico", self.bonus_dano_critico)] { e.v(n, v); }
        e.v("AlvoVida", self.alvo_vida); if !self.elemento_proprio.is_empty() { e.t("ElementoProprio", &self.elemento_proprio); } for (n, v) in [("VisaoTemporaria", self.passiva), ("VisaoTemporariaTotal", self.passiva_total), ("VisaoCarga", self.visao_carga), ("Agilidade", self.agilidade), ("ExpHabilidades", self.exp_hab), ("ArmaSeguidos", self.arma_seguidos), ("ArmaFora", self.arma_fora as i32)] { if v > 0 { e.v(n, v); } } if self.alvo_defesa > 0 { e.v("AlvoDefesa", self.alvo_defesa); } if self.alvo_vida_max > 0 { e.v("AlvoVidaMaxima", self.alvo_vida_max); }
        if !self.alvo_efeitos.is_empty() { e.abre("AlvoEfeitos"); for c in &self.alvo_efeitos { e.abre("Efeito"); e.t("Nome", &c.nome); e.t("Dados", &c.dados); e.t("Elemento", &c.elemento); e.v("Fixo", c.fixo); e.v("Vida", c.vida); e.v("Turnos", c.turnos); if !c.quebra.is_empty() { e.t("Quebra", &c.quebra); e.v("Novo", c.novo as i32); } if c.terreno { e.v("Terreno", 1); } if !c.tipo.is_empty() { e.t("Tipo", &c.tipo); e.v("Guardado", c.guardado); } e.fecha("Efeito"); } e.fecha("AlvoEfeitos"); }
        for (lista, tipo, l) in [("HabilidadesPersonalizadas", "Habilidade", &self.personalizadas), ("Inventario", "Item", &self.itens)] { if l.is_empty() { continue; } e.abre(lista); for a in l { e.abre(tipo); e.t("Nome", &a.nome); e.t("Descricao", &a.descricao); if tipo == "Item" { e.v("Quantidade", a.quantidade); } if a.exp > 0 { e.v("Exp", a.exp); } e.op("Imagem", &a.imagem); e.op("Dado", &a.dado); e.op("Efeito", &a.efeito); if !a.efeito_status.is_empty() { e.t("EfeitoStatus", &a.efeito_status); e.v("EfeitoValor", a.efeito_valor); } if a.efeito_ativo { e.v("EfeitoAtivo", 1); } e.op("Aplica", &a.aplica.iter().map(|(n, q)| format!("{n}:{q}")).collect::<Vec<_>>().join(";")); e.fecha(tipo); } e.fecha(lista); }
        if self.dinheiro > 0 { e.v("Dinheiro", self.dinheiro); }
        if !self.exp_classe.is_empty() { e.abre("HabilidadesExp"); for (c, n, x) in &self.exp_classe { e.abre("Habilidade"); e.t("Classe", c); e.t("Nome", n); e.v("Exp", *x); e.fecha("Habilidade"); } e.fecha("HabilidadesExp"); }
        e.0 + "</Personagem>"
    }
}
impl Config {
    pub fn de_xml(x: &str) -> Result<Config, String> {
        let d = roxmltree::Document::parse(x.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?; let n = d.root_element(); if n.tag_name().name() != "Config" { return Err("Configuração inválida.".into()); }
        let mut c = Config::default(); num(n, "Som", &mut c.som)?; s(n, "Bordas", &mut c.bordas); num(n, "PontosIniciais", &mut c.pontos_iniciais)?; s(n, "UltimoId", &mut c.ultimo_id); c.regras = filho(n, "Regras").map(txt);
        if let Some(l) = filho(n, "Niveis") { for x in l.children().filter(|c| c.is_element()) { let mut v = NivelXp::default(); num(x, "Nivel", &mut v.nivel)?; num(x, "Xp", &mut v.xp)?; num(x, "Pontos", &mut v.pontos)?; c.niveis.push(v); } }
        Ok(c)
    }
    pub fn para_xml(&self) -> String {
        let mut e = Escrita::nova("Config"); e.v("Som", self.som); e.t("Bordas", &self.bordas); e.v("PontosIniciais", self.pontos_iniciais);
        e.abre("Niveis"); for n in &self.niveis { e.abre("NivelXp"); e.v("Nivel", n.nivel); e.v("Xp", n.xp); e.v("Pontos", n.pontos); e.fecha("NivelXp"); } e.fecha("Niveis");
        if let Some(r) = &self.regras { e.t("Regras", r); } e.t("UltimoId", &self.ultimo_id); e.0 + "</Config>"
    }
}

// ---- pasta dos dados
pub struct Loja { pub pasta: PathBuf }
impl Loja {
    pub fn nova(pasta: &Path) -> io::Result<Loja> { for d in ["Personagens", "Imagens"] { fs::create_dir_all(pasta.join(d))?; } Ok(Loja { pasta: pasta.into() }) }
    pub fn arq(&self, id: &str) -> PathBuf { self.pasta.join("Personagens").join(format!("{}.xml", nome_seguro(id))) }
    fn config(&self) -> PathBuf { self.pasta.join("config.xml") }
    /// grava ao lado e só depois troca, guardando a cópia anterior em .bak
    pub(crate) fn gravar(arq: &Path, x: &str) -> io::Result<()> {
        let com = |f: &str| { let mut n = arq.as_os_str().to_owned(); n.push(f); PathBuf::from(n) };
        let tmp = com(".tmp"); { use io::Write; let mut f = fs::File::create(&tmp)?; f.write_all(x.as_bytes())?; f.sync_all()?; }
        if arq.exists() { fs::copy(arq, com(".bak"))?; } fs::rename(&tmp, arq)
    }
    /// o que precisa ir para o disco, já pronto, para gravar sem segurar o programa
    pub fn preparar(&self, p: &Personagem, c: &Config) -> [(PathBuf, String); 2] { [(self.arq(&p.id), p.para_xml()), (self.config(), c.para_xml())] }
    pub fn gravar_tudo(l: &[(PathBuf, String)]) -> io::Result<()> { l.iter().try_for_each(|(a, x)| Self::gravar(a, x)) }
    /// configurações, fichas e avisos do que não pôde ser lido (nada é apagado)
    pub fn abrir(&self) -> (Config, Vec<Personagem>, Vec<String>) {
        let mut avisos = Vec::new(); let ac = self.config();
        let mut cfg = match fs::read_to_string(&ac) { Ok(x) => Config::de_xml(&x).unwrap_or_else(|_| { let _ = fs::copy(&ac, self.pasta.join("config.xml.danificado")); avisos.push("As configurações não puderam ser lidas e voltaram ao padrão.".into()); Config::default() }), Err(_) => Config::default() };
        if cfg.niveis.is_empty() { cfg.niveis = calc::tabela_padrao(); }
        let mut arqs: Vec<PathBuf> = fs::read_dir(self.pasta.join("Personagens")).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("xml"))).collect()).unwrap_or_default(); arqs.sort();
        let mut l: Vec<Personagem> = Vec::new();
        for a in arqs { match fs::read_to_string(&a).map_err(|e| e.to_string()).and_then(|x| Personagem::de_xml(&x)) { Ok(p) => l.push(p), Err(_) => avisos.push(format!("Não consegui ler {}. O arquivo foi mantido na pasta.", a.file_name().unwrap_or_default().to_string_lossy())) } }
        (cfg, l, avisos)
    }
    /// a ficha vai para a pasta Excluidos
    pub fn excluir(&self, id: &str) -> io::Result<()> { let d = self.pasta.join("Excluidos"); fs::create_dir_all(&d)?; let de = self.arq(id); fs::rename(&de, d.join(de.file_name().unwrap_or_default())) }
    pub fn guardar_imagem(&self, bytes: &[u8]) -> Result<String, String> {
        let ext = match bytes { [0x89, b'P', b'N', b'G', ..] => "png", [0xFF, 0xD8, ..] => "jpg", [b'G', b'I', b'F', ..] => "gif", [b'B', b'M', ..] => "bmp", _ => return Err("Não consegui abrir essa imagem.".into()) };
        let n = format!("{}.{ext}", novo_id()); fs::write(self.pasta.join("Imagens").join(&n), bytes).map_err(|e| format!("Não consegui guardar a imagem. {e}"))?; Ok(n)
    }
    /// a imagem veio da nuvem com o nome que a ficha já usa
    pub fn guardar_com_nome(&self, nome: &str, bytes: &[u8]) -> Result<(), String> { let n = nome_seguro(nome); if n != nome || n.is_empty() || !matches!(n.rsplit('.').next(), Some("png" | "jpg" | "gif" | "bmp")) { return Ok(()); } fs::write(self.pasta.join("Imagens").join(n), bytes).map_err(|e| format!("Não consegui guardar a imagem. {e}")) }
    pub fn imagem(&self, nome: &str) -> Option<Vec<u8>> { let n = nome_seguro(nome); if n.is_empty() { None } else { fs::read(self.pasta.join("Imagens").join(n)).ok() } }
}
/// só o nome do arquivo, sem pasta
fn nome_seguro(n: &str) -> String { n.rsplit(['/', '\\', ':']).next().unwrap_or("").trim_matches('.').to_string() }

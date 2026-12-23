//! Regras lidas da aba "Atributo" da planilha.
use std::collections::{BTreeMap, HashMap};
use std::io::{Cursor, Read};

pub const ORIGINAIS: &str = include_str!("regras.tsv");

#[derive(Clone, Debug, PartialEq)]
pub struct Reacao { pub e1: String, pub e2: String, pub nome: String, pub dano: String, pub efeito: String }

#[derive(Clone, Debug)]
pub struct Habilidade { pub classe: String, pub nome: String, pub tipo: String, pub efeito: String, pub custo: i32 }

#[derive(Clone, Debug, Default)]
pub struct Regras {
    celulas: BTreeMap<String, String>,
    pub linha_arma: HashMap<String, i32>,
    pub armas: Vec<String>, pub visoes: Vec<String>, pub ranks: Vec<String>, pub classes: Vec<String>, pub elementos: Vec<String>,
    pub escala: HashMap<String, f64>,
    pub status_arma: HashMap<String, String>,
    pub bonus_classe: HashMap<String, [f64; 6]>,
    pub reacoes: Vec<Reacao>, pub habilidades: Vec<Habilidade>,
    pub vida_nivel: f64, pub energia_nivel: f64,
}

/// só as letras do nome do elemento, sem ícones nem espaços
pub fn elem(s: &str) -> String { s.chars().filter(|c| c.is_alphabetic()).collect() }

impl Regras {
    fn t(&self, r: &str) -> String { self.celulas.get(r).map(|v| v.trim().to_string()).unwrap_or_default() }
    fn tc(&self, col: char, lin: i32) -> String { self.t(&format!("{col}{lin}")) }
    pub fn n(&self, col: char, lin: i32) -> f64 { self.tc(col, lin).replace(',', "").parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(0.0) }

    pub fn de_texto(tsv: &str) -> Result<Regras, String> {
        let celulas = tsv.split('\n').filter_map(|l| l.split_once('\t')).filter(|(k, _)| !k.is_empty()).map(|(k, v)| (k.to_string(), v.trim_end_matches('\r').to_string())).collect();
        Regras { celulas, ..Default::default() }.montar()
    }

    pub fn para_texto(&self) -> String {
        self.celulas.iter().map(|(k, v)| {
            // quebra de linha dentro da célula vira um espaço só
            let v = v.split(['\r', '\n', '\t']).map(str::trim).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
            format!("{k}\t{v}")
        }).collect::<Vec<_>>().join("\n")
    }

    fn montar(mut self) -> Result<Regras, String> {
        for i in 2..=49 { let a = self.tc('A', i); if !a.is_empty() { self.linha_arma.insert(a.clone(), i); self.armas.push(a); } }
        for i in 52..=59 {
            let d = self.tc('D', i); if !d.is_empty() { let e = self.n('E', i); self.escala.insert(d.clone(), e); self.ranks.push(d); }
            let a = self.tc('A', i); if !a.is_empty() { let b = self.tc('B', i); self.status_arma.insert(a, b); }
        }
        self.vida_nivel = self.n('C', 61); self.energia_nivel = self.n('C', 62);
        for i in 62..=70 { let a = self.tc('A', i); if !a.is_empty() { self.visoes.push(a); } }
        let mut i = 76;
        while !self.tc('A', i).is_empty() && !self.tc('B', i).is_empty() {
            let x = Reacao { e1: elem(&self.tc('A', i)), e2: elem(&self.tc('B', i)), nome: self.tc('C', i), dano: self.tc('D', i), efeito: self.tc('E', i) };
            for e in [&x.e1, &x.e2] { if !self.elementos.contains(e) { self.elementos.push(e.clone()); } }
            self.reacoes.push(x); i += 1;
        }
        let h = (125..200).find(|&h| self.tc('A', h) == "Classe").unwrap_or(200);
        let mut i = h + 1;
        while !self.tc('A', i).is_empty() {
            let a = self.tc('A', i); let mut b = [0.0; 6]; for (k, c) in "BCDEFG".chars().enumerate() { b[k] = self.n(c, i); }
            self.classes.push(a.clone()); self.bonus_classe.insert(a, b); i += 1;
        }
        let k = (h + 1..250).find(|&k| self.tc('B', k) == "Habilidade").unwrap_or(250);
        let mut i = k + 1;
        while !self.tc('A', i).is_empty() {
            let x = Habilidade { classe: self.tc('A', i), nome: self.tc('B', i), tipo: self.tc('C', i), custo: self.n('D', i) as i32, efeito: self.tc('E', i) };
            self.habilidades.push(x); i += 1;
        }
        let mut f: Vec<String> = Vec::new();
        for (vazio, n) in [(self.armas.is_empty(), "armas"), (self.ranks.is_empty(), "ranks"), (self.visoes.is_empty(), "visões"), (self.reacoes.is_empty(), "reações"), (self.classes.is_empty(), "classes"), (self.habilidades.is_empty(), "habilidades")] { if vazio { f.push(n.into()); } }
        for a in &self.armas { if !self.status_arma.contains_key(a) { f.push(format!("o status de dano da arma {a}")); } }
        if f.is_empty() { Ok(self) } else { Err(format!("Não encontrei na aba Atributo: {}.", f.join(", "))) }
    }

    pub fn achar(&self, a: &str, b: &str) -> Option<&Reacao> {
        self.reacoes.iter().find(|r| r.e1 == a && r.e2 == b).or_else(|| self.reacoes.iter().find(|r| r.e1 == b && r.e2 == a))
    }

    /// lê a planilha .xlsx do sistema
    pub fn de_planilha(bytes: &[u8]) -> Result<Regras, String> {
        const RUIM: &str = "Este arquivo não é uma planilha .xlsx.";
        const M: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
        const RR: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
        let mut z = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| RUIM.to_string())?;
        let mut ler = |n: &str| -> Option<String> { let f = z.by_name(n).ok()?; let mut s = String::new(); f.take(80 << 20).read_to_string(&mut s).ok()?; Some(s) };
        let wb = ler("xl/workbook.xml").ok_or(RUIM)?; let rels = ler("xl/_rels/workbook.xml.rels").ok_or(RUIM)?;
        let abrir = |s: &str| -> Result<(), String> { roxmltree::Document::parse(s).map(|_| ()).map_err(|e| format!("A planilha está danificada: {e}")) };
        abrir(&wb)?; abrir(&rels)?;
        let dwb = roxmltree::Document::parse(&wb).unwrap(); let dr = roxmltree::Document::parse(&rels).unwrap();
        let sh = dwb.descendants().find(|n| n.has_tag_name((M, "sheet")) && n.attribute("name") == Some("Atributo")).ok_or("A planilha não tem a aba Atributo.")?;
        let id = sh.attribute((RR, "id")).ok_or(RUIM)?;
        let alvo = dr.root_element().children().find(|n| n.attribute("Id") == Some(id)).and_then(|n| n.attribute("Target")).ok_or(RUIM)?;
        let caminho = match alvo.strip_prefix('/') { Some(a) => a.to_string(), None => format!("xl/{alvo}") };
        let mut txt: Vec<String> = Vec::new();
        if let Some(ss) = ler("xl/sharedStrings.xml") {
            let d = roxmltree::Document::parse(&ss).map_err(|e| e.to_string())?;
            for si in d.root_element().children().filter(|n| n.has_tag_name((M, "si"))) {
                txt.push(si.descendants().filter(|t| t.has_tag_name((M, "t")) && !t.parent().is_some_and(|p| p.has_tag_name((M, "rPh")))).map(|t| t.text().unwrap_or("")).collect());
            }
        }
        let folha = ler(&caminho).ok_or(RUIM)?; let d = roxmltree::Document::parse(&folha).map_err(|e| e.to_string())?; let mut celulas = BTreeMap::new();
        for c in d.descendants().filter(|n| n.has_tag_name((M, "c"))) {
            let t = c.attribute("t"); if t == Some("e") { continue; }
            let mut v = if t == Some("inlineStr") { c.descendants().filter(|x| x.has_tag_name((M, "t"))).map(|x| x.text().unwrap_or("")).collect::<String>() } else { match c.children().find(|x| x.has_tag_name((M, "v"))) { Some(x) => x.text().unwrap_or("").to_string(), None => continue } };
            if t == Some("s") { v = v.trim().parse::<usize>().ok().and_then(|i| txt.get(i).cloned()).ok_or(RUIM)?; }
            if let Some(r) = c.attribute("r") { celulas.insert(r.to_string(), v); }
        }
        Regras { celulas, ..Default::default() }.montar()
    }
}

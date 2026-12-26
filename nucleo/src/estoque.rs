//! O estoque de itens: os que vêm dentro do programa e os que a pessoa cria. Fica fora das fichas; a mochila só recebe uma cópia do item escolhido.
use crate::loja::{Anotado, Loja};
use crate::mesa::Mesa;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};

pub struct Padrao { /** só o mestre vê */ pub do_mestre: bool, pub categoria: &'static str, pub nome: &'static str, pub descricao: &'static str, pub desenho: &'static str }
pub fn itens() -> Vec<Padrao> {
    include_str!("estoque.txt").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(|l| { let mut c = l.split('|').map(str::trim); Some(Padrao { do_mestre: c.next()? == "Mestre", categoria: c.next()?, nome: c.next()?, descricao: c.next()?, desenho: c.next()? }) }).collect()
}
macro_rules! desenhos { ($($n:literal),*) => { pub fn desenho(n: &str) -> Option<&'static [u8]> { match n { $($n => Some(include_bytes!(concat!("../../ui/item_", $n, ".png"))),)* _ => None } } } }
desenhos!("vida", "energia", "antidoto", "pao", "maca", "cogumelo", "minerio", "cristal", "erva", "corda", "tocha", "mapa", "reliquia", "chave", "pergaminho");

const MEUS: i64 = 1000; // os números daqui para cima são dos itens criados pela pessoa
const CHEIO: usize = 500;
const SEM: &str = "Esse item não está no estoque.";
#[derive(Clone, Default)]
struct Meu { id: i64, do_mestre: bool, categoria: String, nome: String, descricao: String, imagem: String, removido: bool }
/// o que muda no estoque deste aparelho: itens padrão removidos e itens criados
#[derive(Default)]
struct Guardado { removidos: Vec<String>, meus: Vec<Meu> }
impl Guardado {
    fn arq(l: &Loja) -> std::path::PathBuf { l.pasta.join("estoque.json") }
    /// se o arquivo estragou, vale a cópia anterior
    fn ler(l: &Loja) -> Guardado { let a = Self::arq(l); [a.clone(), a.with_extension("json.bak")].iter().find_map(|a| Self::de(&serde_json::from_str(&std::fs::read_to_string(a).ok()?).ok()?)).unwrap_or_default() }
    fn de(v: &Value) -> Option<Guardado> {
        let t = |x: &Value, k: &str| x[k].as_str().unwrap_or("").to_string();
        Some(Guardado { removidos: v["removidos"].as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
            meus: v["meus"].as_array().into_iter().flatten().filter_map(|x| Some(Meu { id: x["id"].as_i64().filter(|i| *i >= MEUS)?, do_mestre: x["tag"] == "Mestre", categoria: t(x, "categoria"), nome: t(x, "nome"), descricao: t(x, "descricao"), imagem: t(x, "imagem"), removido: x["removido"] == true })).collect() })
    }
    fn gravar(&self, l: &Loja) -> Result<(), String> {
        let meus: Vec<Value> = self.meus.iter().map(|x| json!({"id": x.id, "tag": tag(x.do_mestre), "categoria": x.categoria, "nome": x.nome, "descricao": x.descricao, "imagem": x.imagem, "removido": x.removido})).collect();
        Loja::gravar(&Self::arq(l), &json!({"removidos": self.removidos, "meus": meus}).to_string()).map_err(|e| format!("Não consegui salvar em {}.\n{e}", l.pasta.display()))
    }
}
fn tag(do_mestre: bool) -> &'static str { if do_mestre { "Mestre" } else { "Player" } }
fn curto(a: &Value, k: &str, max: usize) -> String { a[k].as_str().unwrap_or("").trim().chars().filter(|c| !c.is_control() || *c == '\n').take(max).collect() }

impl Mesa {
    /// os itens com a tag Mestre só existem para quem está numa mesa online como mestre
    pub fn ve_do_mestre(&self) -> bool { !self.nuvem.mestre.is_empty() }
    pub(crate) fn estoque(&self) -> Value {
        let (g, m) = (Guardado::ler(&self.loja), self.ve_do_mestre());
        let mut l: Vec<Value> = itens().iter().enumerate().filter(|(_, x)| m || !x.do_mestre).map(|(i, x)| json!({"i": i, "tag": tag(x.do_mestre), "categoria": x.categoria, "nome": x.nome, "descricao": x.descricao, "desenho": format!("item_{}.png", x.desenho), "meu": false, "removido": g.removidos.iter().any(|f| f == x.nome)})).collect();
        l.extend(g.meus.iter().filter(|x| m || !x.do_mestre).map(|x| json!({"i": x.id, "tag": tag(x.do_mestre), "categoria": x.categoria, "nome": x.nome, "descricao": x.descricao, "imagem": x.imagem, "meu": true, "removido": x.removido}))); json!(l)
    }
    /// remover, restaurar, criar, editar e apagar. Nada disso mexe nas mochilas
    pub(crate) fn mexer_estoque(&mut self, nome: &str, a: &Value) -> Result<Value, String> {
        let mut g = Guardado::ler(&self.loja); let m = self.ve_do_mestre(); let i = a["i"].as_i64(); let meu = g.meus.iter().position(|x| Some(x.id) == i && (m || !x.do_mestre));
        match nome {
            "estoqueImagem" => { let n = curto(a, "nome", 80); return Ok(match self.loja.imagem(&n) { Some(b) if g.meus.iter().any(|x| x.imagem == n && (m || !x.do_mestre)) => json!(B64.encode(b)), _ => Value::Null }); }
            "estoqueTirar" => { let tira = a["tira"].as_bool().unwrap_or(true); if let Some(k) = meu { g.meus[k].removido = tira; } else { let l = itens(); let x = i.and_then(|i| usize::try_from(i).ok()).and_then(|i| l.get(i)).filter(|x| m || !x.do_mestre).ok_or(SEM)?; g.removidos.retain(|n| n != x.nome); if tira { g.removidos.push(x.nome.into()); } } }
            "estoqueApagar" => { g.meus.remove(meu.ok_or(SEM)?); }
            _ => {
                let mut x = if i.is_some() { g.meus[meu.ok_or(SEM)?].clone() } else { if g.meus.len() >= CHEIO { return Err(format!("O estoque está cheio: o limite é {CHEIO} itens criados.")); } Meu { id: g.meus.iter().map(|x| x.id + 1).max().unwrap_or(MEUS), ..Default::default() } };
                x.nome = curto(a, "nome", 80); if x.nome.is_empty() { return Err("Escreva o nome do item.".into()); } x.descricao = curto(a, "descricao", 500); x.categoria = curto(a, "categoria", 40).replace('\n', " "); if x.categoria.is_empty() { x.categoria = "Outros".into(); }
                x.do_mestre = a["tag"] == "Mestre"; if x.do_mestre && !m { return Err("Para criar itens de Mestre, entre numa mesa online como mestre.".into()); }
                if a["semFoto"] == true { x.imagem.clear(); } if let Some(d) = a["dados"].as_str() { x.imagem = self.loja.guardar_imagem(&B64.decode(d).map_err(|_| "Não consegui abrir essa imagem.")?)?; }
                if let Some(k) = meu { g.meus[k] = x; } else { g.meus.push(x); }
            }
        }
        g.gravar(&self.loja)?; Ok(self.estoque())
    }
    /// a cópia que vai para a mochila, com a foto junto: a ficha pode ser a de um jogador, que tem outra pasta
    pub(crate) fn copia_do_estoque(&self, a: &Value) -> Result<Value, String> {
        let i = a["i"].as_i64().ok_or(SEM)?; let m = self.ve_do_mestre(); let c = |nome: &str, descricao: &str, foto: String, b: Option<Vec<u8>>| json!({"nome": nome, "descricao": descricao, "foto": if b.is_some() { foto } else { String::new() }, "dados": b.map(|b| B64.encode(b)), "n": a["n"]});
        if i >= MEUS { let g = Guardado::ler(&self.loja); let x = g.meus.iter().find(|x| x.id == i && (m || !x.do_mestre)).ok_or(SEM)?; return Ok(c(&x.nome, &x.descricao, x.imagem.clone(), self.loja.imagem(&x.imagem))); }
        let l = itens(); let x = usize::try_from(i).ok().and_then(|i| l.get(i)).filter(|x| m || !x.do_mestre).ok_or(SEM)?; Ok(c(x.nome, x.descricao, format!("estoque_{}.png", x.desenho), desenho(x.desenho).map(<[u8]>::to_vec)))
    }
    /// põe a cópia na mochila; se o mesmo item já está lá sem mudanças, só aumenta a quantidade
    pub(crate) fn por_copia(&mut self, c: &Value) -> Result<Value, String> {
        let n = c["n"].as_i64().filter(|n| (1..=999_999).contains(n)).ok_or("Quantidade inválida.")? as i32; let t = |k: &str| c[k].as_str().unwrap_or("").to_string(); let (nome, descricao, foto) = (t("nome"), t("descricao"), t("foto"));
        if let Some(d) = c["dados"].as_str() { if self.loja.imagem(&foto).is_none() { self.loja.guardar_com_nome(&foto, &B64.decode(d).unwrap_or_default())?; } }
        let p = self.pm(); let num = if let Some(y) = p.itens.iter_mut().find(|y| y.nome == nome && y.descricao == descricao && y.imagem == foto) { y.quantidade = y.quantidade.saturating_add(n).min(999_999); y.num } else {
            if p.itens.len() >= 300 { return Err("A lista está cheia: o limite é 300.".into()); } let y = Anotado { nome, descricao, quantidade: n, imagem: foto, ..Default::default() }; let k = y.num; p.itens.push(y); k };
        self.mudou(); Ok(json!({"num": num}))
    }
}

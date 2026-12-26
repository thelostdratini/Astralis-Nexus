//! A ficha inteira num arquivo só, com as imagens dentro, para passar de um aparelho para outro.
use crate::loja::{Loja, Personagem};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Map, Value};
const RUIM: &str = "Este arquivo não é uma ficha do Astralis Nexus. Use o arquivo criado pelo botão Enviar ficha.";
pub const MAXIMO: usize = 120 << 20;

pub(crate) fn imagens(p: &mut Personagem) -> Vec<&mut String> { let mut l = vec![&mut p.retrato, &mut p.arma_imagem, &mut p.memo_imagem]; l.extend(p.set_imagens.iter_mut()); l.extend(p.itens.iter_mut().map(|x| &mut x.imagem)); l }

pub fn criar(loja: &Loja, p: &Personagem, nivel: i32) -> Vec<u8> {
    let mut im = Map::new(); for n in imagens(&mut p.clone()) { if !n.is_empty() { if let Some(b) = loja.imagem(n) { im.insert(n.clone(), json!(B64.encode(b))); } } }
    json!({"astralis": "ficha", "formato": 1, "nivel": nivel, "ficha": p.para_xml(), "imagens": im}).to_string().into_bytes()
}
/// "Kaya da Lua.astralis", sem o que o Windows ou o Android não aceitam em nome de arquivo
pub fn nome_do_arquivo(nome: &str) -> String {
    let n: String = nome.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).collect(); let n = n.split_whitespace().collect::<Vec<_>>().join(" "); let n: String = n.trim_matches('.').chars().take(60).collect();
    format!("Ficha {}.astralis", if n.trim().is_empty() { "Sem nome" } else { n.trim() })
}
pub struct Recebida { pub p: Personagem, pub nivel: Option<i64>, imagens: Map<String, Value> }
pub fn ler(b: &[u8]) -> Result<Recebida, String> {
    if b.len() > MAXIMO { return Err(RUIM.into()); } let mut v: Value = serde_json::from_slice(b).map_err(|_| RUIM)?;
    if v["astralis"] != "ficha" { return Err(RUIM.into()); } if v["formato"].as_i64() != Some(1) { return Err("Esta ficha foi enviada por uma versão mais nova. Atualize o Astralis Nexus aqui e tente de novo.".into()); }
    let mut p = Personagem::de_xml(v["ficha"].as_str().ok_or(RUIM)?).map_err(|_| RUIM)?; if p.id.len() != 32 || !p.id.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')) { p.id = crate::loja::novo_id(); }
    Ok(Recebida { p, nivel: v["nivel"].as_i64(), imagens: v["imagens"].as_object_mut().map(std::mem::take).unwrap_or_default() })
}
impl Recebida {
    /// guarda as imagens com nome novo, para nunca escrever por cima das que já existem
    pub fn guardar(mut self, loja: &Loja) -> Result<Personagem, String> {
        for n in imagens(&mut self.p) { if n.is_empty() { continue; } *n = match self.imagens.get(n.as_str()).and_then(|x| x.as_str()).and_then(|x| B64.decode(x).ok()) { Some(b) if b.len() > 3 => loja.guardar_imagem(&b).or_else(|e| if e.contains("abrir essa") { Ok(String::new()) } else { Err(e) })?, _ => String::new() }; }
        Ok(self.p)
    }
}
/// o arquivo de volta do texto que a tela usa
pub fn bytes(dados: &str) -> Vec<u8> { B64.decode(dados).unwrap_or_default() }

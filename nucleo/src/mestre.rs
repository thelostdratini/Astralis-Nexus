//! O mestre da mesa abre e muda a ficha de um jogador. A ficha continua sendo do aparelho do jogador:
//! o mestre trabalha numa cópia à parte, que nunca entra na lista de fichas dele, e só o que mudou viaja.
use crate::loja::{Config, Personagem};
use crate::mesa::{ajustar, Mesa};
use crate::nuvem::Alvo;
use crate::regras::{Regras, ORIGINAIS};
use crate::{calc, troca, visao};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Map, Value};
use std::{collections::BTreeMap, path::{Path, PathBuf}};

/// a ficha em pedaços: nome do campo e o texto dele no arquivo. O alvo fica de fora, porque é da mesa
type Partes = BTreeMap<String, String>;
/// nestes a diferença é somada, para o dano do mestre e a cura do jogador valerem os dois
const SOMAM: [&str; 6] = ["Dinheiro", "VidaPerdida", "EnergiaGasta", "MemoVidaPerdida", "Xp", "ExpHabilidades"];
/// com a ficha de um jogador aberta, estes continuam sendo do próprio aparelho
const DA_CASA: [&str; 13] = ["estoque", "estoqueTirar", "estoqueSalvar", "estoqueApagar", "estoqueImagem", "estado", "corpos", "sons", "salvar", "pausa", "som", "bordas", "mesaLigar"];
const FECHADOS: [&str; 9] = ["trocar", "novo", "excluir", "receber", "exportar", "nivelMais", "nivelMenos", "importar", "originais"];
const RUIM: &str = "A ficha do jogador não pôde ser lida.";
const IMAGEM_MAX: usize = 12 << 20;

pub struct Visita { pub jogador: String, pub mesa: Box<Mesa>, base: Partes }

fn fora(t: &str) -> bool { t == "Id" || t.starts_with("Alvo") }
fn embrulhar(miolo: &str) -> String { format!("<Personagem xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">{miolo}</Personagem>") }
fn partes(x: &str) -> Result<Partes, String> { let d = roxmltree::Document::parse(x).map_err(|_| RUIM)?; Ok(d.root_element().children().filter(|c| c.is_element() && !fora(c.tag_name().name())).map(|c| (c.tag_name().name().to_string(), x[c.range()].to_string())).collect()) }
fn de(p: &Personagem) -> Partes { partes(&p.para_xml()).unwrap_or_default() }
fn conta(t: Option<&String>) -> i64 { t.and_then(|t| t.split('>').nth(1)?.split('<').next()?.trim().parse().ok()).unwrap_or(0) }

fn mudanca(antes: &Partes, agora: &Partes) -> Option<Value> {
    let (mut por, mut soma) = (Map::new(), Map::new());
    for t in SOMAM { let d = conta(agora.get(t)) - conta(antes.get(t)); if d != 0 { soma.insert(t.into(), json!(d)); } }
    for (t, x) in agora { if !SOMAM.contains(&t.as_str()) && antes.get(t) != Some(x) { por.insert(t.clone(), json!(x)); } }
    let tirar: Vec<&String> = antes.keys().filter(|t| !SOMAM.contains(&t.as_str()) && !agora.contains_key(*t)).collect();
    if por.is_empty() && soma.is_empty() && tirar.is_empty() { None } else { Some(json!({"por": por, "soma": soma, "tirar": tirar})) }
}
fn juntar(p: &mut Partes, m: &Value) -> Result<(), String> {
    for t in m["tirar"].as_array().into_iter().flatten().filter_map(|t| t.as_str()) { p.remove(t); }
    for (t, x) in m["por"].as_object().into_iter().flatten() { let x = x.as_str().ok_or(RUIM)?; let x2 = embrulhar(x); let d = roxmltree::Document::parse(&x2).map_err(|_| RUIM)?; let mut so = d.root_element().children(); if fora(t) || !so.next().is_some_and(|c| c.is_element() && c.tag_name().name() == t) || so.next().is_some() { return Err(RUIM.into()); } p.insert(t.clone(), x.into()); }
    for (t, n) in m["soma"].as_object().into_iter().flatten() { if SOMAM.contains(&t.as_str()) { let v = (conta(p.get(t)) + n.as_i64().unwrap_or(0).clamp(-1_000_000_000, 1_000_000_000)).clamp(0, 1_000_000_000); p.insert(t.clone(), format!("<{t}>{v}</{t}>")); } }
    Ok(())
}
/// a mesma ficha, com os pedaços novos. O número e o alvo continuam os dela, e os campos de cada item também
fn com(p: &Personagem, novas: &Partes) -> Result<Personagem, String> {
    let mut q = Personagem::de_xml(&embrulhar(&novas.values().map(String::as_str).collect::<String>())).map_err(|_| RUIM)?; q.id = p.id.clone(); Alvo::de(p).por(&mut q);
    for (l, a) in [(&mut q.personalizadas, &p.personalizadas), (&mut q.itens, &p.itens)] { for (x, y) in l.iter_mut().zip(a) { x.num = y.num; } } Ok(q)
}
pub fn pasta(dados: &Path) -> PathBuf { dados.join("Mesa online") }

impl Mesa {
    fn trocar_ficha(&mut self, novas: &Partes) -> Result<(), String> { let mut q = com(self.p(), novas)?; ajustar(&mut q, &self.r); let i = self.i; self.lista[i] = q; self.mudou(); Ok(()) }
    /// a tabela de níveis e as regras do jogador valem na ficha dele
    fn vestir_regras(&mut self, x: &str) -> Result<(), String> {
        let c = Config::de_xml(x)?; self.r = Regras::de_texto(c.regras.as_deref().unwrap_or(ORIGINAIS)).map_err(|_| "As regras do jogador não puderam ser lidas.")?;
        self.cfg.niveis = if c.niveis.is_empty() { calc::tabela_padrao() } else { c.niveis }; self.cfg.pontos_iniciais = c.pontos_iniciais; self.cfg.regras = c.regras; Ok(())
    }
    pub(crate) fn fechar_visita(&mut self) { self.visita = None; let _ = std::fs::remove_dir_all(pasta(&self.loja.pasta)); }
    /// o que a tela mostra: a ficha aberta, seja a daqui ou a de um jogador
    pub(crate) fn tela(&self) -> Value { let Some(x) = &self.visita else { return visao::montar(self) }; self.vestir(visao::montar(&x.mesa)) }
    fn vestir(&self, mut v: Value) -> Value {
        let Some(x) = &self.visita else { return v }; let p = x.mesa.p(); v["id"] = json!(format!("{}/{}", x.jogador, p.id)); v["visita"] = json!({"jogador": x.jogador, "nome": Mesa::nome_de(p)}); v["nuvem"] = visao::nuvem(self); v["erroSalvar"] = json!(self.erro_salvar);
        v["cfg"] = visao::cfg(self); v
    }
    /// com a ficha de um jogador aberta, os pedidos da tela valem para ela. None: é assunto deste aparelho
    pub(crate) fn na_visita(&mut self, nome: &str, a: &Value) -> Option<Result<Value, String>> {
        self.visita.as_ref()?;
        // o estoque é deste aparelho; a mochila é a do jogador
        let copia; let (nome, a) = if nome == "estoqueItem" { match self.copia_do_estoque(a) { Ok(c) => copia = c, Err(e) => return Some(Err(e)) } ("estoqueCopia", &copia) } else { (nome, a) };
        let x = self.visita.as_mut()?; if DA_CASA.contains(&nome) || nome.starts_with("mesa") && nome != "mesaReceber" && nome != "mesaPuxar" || nome.starts_with("nuvem") { return None; }
        let campo = a["campo"].as_str().unwrap_or(""); if FECHADOS.contains(&nome) || nome == "escrever" && (campo == "pontosIniciais" || campo.starts_with("nivel")) { return Some(Err("Feche a ficha do jogador antes. Isso só muda no aparelho de quem é dono.".into())); }
        let mut r = match x.mesa.api(nome, a) { Ok(r) => r, Err(e) => return Some(Err(e)) };
        if nome == "mesaPuxar" && r.is_object() { r["jogador"] = self.jogador(); } if r.get("v").is_some_and(Value::is_object) { let v = r["v"].take(); r["v"] = self.vestir(v); } Some(Ok(r))
    }
    pub(crate) fn mestre(&mut self, nome: &str, a: &Value) -> Option<Result<(Value, bool), String>> {
        let t = |k: &str| a[k].as_str().unwrap_or("").to_string();
        Some((|| Ok(match nome {
            // ---- no aparelho do jogador
            "mesaFicha" => { let mut p = self.p().clone(); Alvo::de(&Personagem::default()).por(&mut p); (json!({"id": p.id, "ficha": p.para_xml(), "cfg": crate::nuvem::regras_xml(&self.cfg)}), false) }
            "mesaMudar" => { if t("id") != self.p().id { return Ok((Value::Null, false)); } let mut l = de(self.p()); juntar(&mut l, &a["muda"])?; self.trocar_ficha(&l)?; (Value::Null, true) }
            "mesaImagem" => { let n = t("nome"); let e_dela = troca::imagens(&mut self.p().clone()).iter().any(|x| **x == n); (match self.loja.imagem(&n) { Some(b) if e_dela && b.len() <= IMAGEM_MAX => json!(B64.encode(b)), _ => Value::Null }, false) }
            // ---- nos dois: a imagem que o outro mandou. Nunca escreve por cima de uma que já existe
            "mesaGuardarImagem" => { let l = self.visita.as_ref().map_or(&self.loja, |x| &x.mesa.loja); let b = B64.decode(t("dados")).unwrap_or_default(); if !b.is_empty() && b.len() <= IMAGEM_MAX && l.imagem(&t("nome")).is_none() { l.guardar_com_nome(&t("nome"), &b)?; } (Value::Null, false) }
            // ---- no aparelho do mestre
            "mesaVisitar" => {
                if self.nuvem.mestre.is_empty() { return Err("Só o mestre abre a ficha dos jogadores.".into()); }
                let (quem, c) = (t("jogador"), &a["corpo"]); let xml = c["ficha"].as_str().ok_or(RUIM)?; let mut p = Personagem::de_xml(xml).map_err(|_| RUIM)?; let novas = partes(xml)?;
                if let Some(x) = self.visita.as_mut().filter(|x| x.jogador == quem && x.mesa.p().id == p.id) {
                    // o que o mestre mudou e ainda não saiu vai primeiro
                    let minha = de(x.mesa.p()); if let Some(m) = mudanca(&x.base, &minha) { x.base = minha; return Ok((json!({"muda": m, "id": p.id}), false)); }
                    let regras = c["cfg"].as_str().filter(|r| *r != crate::nuvem::regras_xml(&x.mesa.cfg)); if regras.is_none() && minha == novas { return Ok((Value::Null, false)); }
                    if let Some(r) = regras { x.mesa.vestir_regras(r)?; } x.mesa.trocar_ficha(&novas)?; x.base = de(x.mesa.p()); return Ok((Value::Null, true));
                }
                self.fechar_visita(); let mut m = Mesa::abrir(&pasta(&self.loja.pasta), self.celular)?; m.vestir_regras(c["cfg"].as_str().ok_or(RUIM)?)?; Alvo::de(self.p()).por(&mut p); ajustar(&mut p, &m.r); m.lista = vec![p]; m.i = 0; m.mudou();
                let base = de(m.p()); self.visita = Some(Visita { jogador: quem, mesa: Box::new(m), base }); (Value::Null, true)
            }
            "mesaVisitaPuxar" => match &mut self.visita { None => (Value::Null, false), Some(x) => { let minha = de(x.mesa.p()); let m = mudanca(&x.base, &minha); x.base = minha; (json!({"muda": m, "id": x.mesa.p().id}), false) } },
            "mesaVisitaFechar" => { self.fechar_visita(); (Value::Null, true) }
            _ => return Err(String::new()),
        }))()).filter(|r| !matches!(r, Err(e) if e.is_empty()))
    }
}

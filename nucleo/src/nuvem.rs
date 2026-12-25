//! O servidor do Astralis: fichas na nuvem (aqui) e o que a mesa online precisa saber da ficha aberta.
//! As mensagens da mesa ao vivo passam pela tela; o que elas mudam na ficha é decidido aqui.
use crate::calc::tabela_padrao;
use crate::loja::{novo_id, Config, Loja, Personagem};
use crate::mesa::{ajustar, novo, Mesa};
use crate::turnos::{Continuo, TIPOS};
use crate::{atualizacao, trancar, troca};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::{collections::{BTreeMap, HashMap}, io::Read, path::Path, sync::Mutex, time::Duration};

pub const SERVIDOR: &str = "https://astralis-nexus.dratini.workers.dev";
const SEM_REDE: &str = "Não consegui falar com o servidor do Astralis. Veja a internet e tente de novo.";
/// a tabela de níveis e as regras importadas viajam como se fossem uma ficha
const REGRAS: &str = "00000000000000000000000000000000";
pub fn servidor() -> String { std::env::var("ASTRALIS_SERVIDOR").ok().filter(|s| s.starts_with("http://127.0.0.1:")).unwrap_or_else(|| SERVIDOR.into()) }
fn sha(t: &str) -> String { Sha256::digest(t.as_bytes()).iter().map(|x| format!("{x:02x}")).collect() }
/// 2.8.0 vira 20800
fn app() -> i64 { atualizacao::VERSAO.split('.').take(3).fold(0, |a, t| a * 100 + t.parse::<i64>().unwrap_or(0)) }
/// como a pessoa digita ("abcd-efgh") vira como o servidor conhece
pub fn limpar(t: &str, n: usize) -> Option<String> { let c: String = t.to_uppercase().chars().filter(|c| !c.is_whitespace() && *c != '-').collect(); (c.len() == n && c.chars().all(|c| "23456789ABCDEFGHJKMNPQRSTUVWXYZ".contains(c))).then_some(c) }

// ---- o que este aparelho lembra
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feito { pub versao: i64, pub sha: String }
#[derive(Clone, Debug, Default)]
pub struct Nuvem { pub aparelho: String, pub codigo: String, pub sala: String, /** a chave de quem é mestre da mesa; vazia para jogador */ pub mestre: String, pub itens: BTreeMap<String, Feito>, pub apagar: Vec<String> }
impl Nuvem {
    fn arq(pasta: &Path) -> std::path::PathBuf { pasta.join("nuvem.json") }
    pub fn abrir(pasta: &Path) -> Nuvem {
        let v: Value = std::fs::read(Self::arq(pasta)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null); let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let itens = v["itens"].as_object().map(|o| o.iter().map(|(k, x)| (k.clone(), Feito { versao: x[0].as_i64().unwrap_or(0), sha: x[1].as_str().unwrap_or("").into() })).collect()).unwrap_or_default();
        Nuvem { aparelho: Some(t("aparelho")).filter(|a| a.len() == 32).unwrap_or_else(novo_id), codigo: t("codigo"), sala: t("sala"), mestre: t("mestre"), itens, apagar: v["apagar"].as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default() }
    }
    pub fn guardar(&self, pasta: &Path) -> Result<(), String> {
        let itens: Map<String, Value> = self.itens.iter().map(|(k, f)| (k.clone(), json!([f.versao, f.sha]))).collect();
        Loja::gravar(&Self::arq(pasta), &json!({"aparelho": self.aparelho, "codigo": self.codigo, "sala": self.sala, "mestre": self.mestre, "itens": itens, "apagar": self.apagar}).to_string()).map_err(|e| format!("Não consegui salvar em {}.\n{e}", pasta.display()))
    }
}

// ---- pedidos ao servidor
enum Corpo<'a> { Nada, Json(Value), Bytes(&'a [u8]) }
#[allow(clippy::result_large_err)]
fn pedir(metodo: &str, cam: &str, codigo: &str, corpo: Corpo) -> Result<(u16, Vec<u8>), String> {
    let mut r = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(15)).timeout_read(Duration::from_secs(30)).timeout_write(Duration::from_secs(60)).redirects(0).user_agent("AstralisNexus").build().request(metodo, &format!("{}{cam}", servidor()));
    if !codigo.is_empty() { r = r.set("Authorization", &format!("Bearer {codigo}")); }
    let r = match corpo { Corpo::Nada => r.call(), Corpo::Json(v) => r.set("Content-Type", "application/json").send_string(&v.to_string()), Corpo::Bytes(b) => r.set("Content-Type", "application/octet-stream").send_bytes(b) };
    let r = match r { Ok(r) => r, Err(ureq::Error::Status(_, r)) => r, Err(_) => return Err(SEM_REDE.into()) };
    let s = r.status(); let mut b = Vec::new(); r.into_reader().take(16 << 20).read_to_end(&mut b).map_err(|_| SEM_REDE.to_string())?; Ok((s, b))
}
fn ler(b: &[u8]) -> Value { serde_json::from_slice(b).unwrap_or(Value::Null) }
fn falha(b: &[u8]) -> String { ler(b)["erro"].as_str().map(String::from).unwrap_or_else(|| SEM_REDE.into()) }
fn certo(metodo: &str, cam: &str, codigo: &str, corpo: Corpo) -> Result<Value, String> { let (s, b) = pedir(metodo, cam, codigo, corpo)?; if s == 200 { Ok(ler(&b)) } else { Err(falha(&b)) } }

/// comandos que falam com a internet, sem prender o resto do programa. None: não é daqui
pub fn chamar(m: &Mutex<Mesa>, nome: &str, a: &Value) -> Option<Result<Value, String>> {
    Some(match nome {
        "mesaCriar" => certo("POST", "/sala", "", Corpo::Nada),
        "nuvemCriar" => certo("POST", "/cofre", "", Corpo::Nada).and_then(|v| ligar(m, v["codigo"].as_str().unwrap_or_default(), false)),
        "nuvemEntrar" => match limpar(a["codigo"].as_str().unwrap_or_default(), 20) { None => Err("Esse código não está completo. Ele tem 20 letras e números.".into()), Some(c) => certo("GET", "/cofre", &c, Corpo::Nada).and_then(|_| ligar(m, &c, true)) },
        "nuvemSincronizar" => sincronizar(m, false),
        "nuvemApagarTudo" => { let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner()); let c = trancar(m).nuvem.codigo.clone(); certo("DELETE", "/cofre", &c, Corpo::Nada).and_then(|_| { trancar(m).desligar_nuvem()?; Ok(json!({"ok": true})) }) }
        _ => return None,
    })
}
fn ligar(m: &Mutex<Mesa>, codigo: &str, chegando: bool) -> Result<Value, String> { let c = limpar(codigo, 20).ok_or(SEM_REDE)?; { let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner()); let mut s = trancar(m); s.nuvem.codigo = c; s.nuvem.itens.clear(); s.nuvem.apagar.clear(); s.nuvem.guardar(&s.loja.pasta)?; } sincronizar(m, chegando) }

// ---- fichas na nuvem
static VEZ: Mutex<()> = Mutex::new(());
struct Local { id: String, nome: String, dados: String, sha: String, vazia: bool, imagens: Vec<String> }
pub(crate) fn regras_xml(c: &Config) -> String { Config { som: true, bordas: String::new(), ultimo_id: String::new(), ..c.clone() }.para_xml() }
fn local(s: &Mesa, p: &Personagem) -> Local {
    let dados = p.para_xml(); let vazia = p.nome.trim().is_empty() && { let mut n = novo(&s.r); n.id = p.id.clone(); n.para_xml() == dados };
    Local { id: p.id.clone(), nome: Mesa::nome_de(p), sha: sha(&dados), dados, vazia, imagens: troca::imagens(&mut p.clone()).into_iter().filter(|n| !n.is_empty()).map(|n| n.clone()).collect() }
}
fn local_regras(s: &Mesa) -> Local { let c = &s.cfg; let dados = regras_xml(c); let vazia = c.regras.is_none() && c.pontos_iniciais == Config::default().pontos_iniciais && c.niveis == tabela_padrao(); Local { id: REGRAS.into(), nome: "Regras e níveis".into(), sha: sha(&dados), dados, vazia, imagens: vec![] } }
fn local_de(s: &Mesa, id: &str) -> Option<Local> { if id == REGRAS { Some(local_regras(s)) } else { s.lista.iter().find(|p| p.id == id).map(|p| local(s, p)) } }
struct Remota { versao: i64, sha: String, app: i64, apagada: bool }

/// deixa este aparelho e a nuvem iguais. Quando os dois mudaram a mesma ficha, as duas ficam
pub fn sincronizar(m: &Mutex<Mesa>, chegando: bool) -> Result<Value, String> {
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner()); let (mut avisos, mut mudou): (Vec<String>, bool) = (vec![], false);
    let (cod, itens, apagar, mut locais) = { let s = trancar(m); let mut l = vec![local_regras(&s)]; l.extend(s.lista.iter().map(|p| local(&s, p))); (s.nuvem.codigo.clone(), s.nuvem.itens.clone(), s.nuvem.apagar.clone(), l) };
    if cod.is_empty() { return Ok(json!({"mudou": false, "avisos": []})); }
    let ler_lista = || -> Result<HashMap<String, Remota>, String> { let v = certo("GET", "/cofre", &cod, Corpo::Nada)?; Ok(v["fichas"].as_array().ok_or(SEM_REDE)?.iter().filter_map(|f| Some((f["id"].as_str()?.to_string(), Remota { versao: f["versao"].as_i64()?, sha: f["sha"].as_str()?.into(), app: f["app"].as_i64()?, apagada: f["apagada"] == 1 }))).collect()) };
    let mut remotas = ler_lista()?;
    // o que foi excluído aqui sai de lá, a não ser que outro aparelho tenha mudado a ficha depois
    if !apagar.is_empty() {
        for id in &apagar { if let (Some(f), Some(r)) = (itens.get(id), remotas.get(id)) { if !r.apagada && r.versao == f.versao && !locais.iter().any(|l| l.id == *id) { let (c, b) = pedir("DELETE", &format!("/cofre/ficha/{id}"), &cod, Corpo::Json(json!({"base": r.versao})))?; if c != 200 && c != 409 { return Err(falha(&b)); } } } }
        let mut s = trancar(m); s.nuvem.apagar.retain(|x| !apagar.contains(x)); for id in &apagar { if !s.lista.iter().any(|p| p.id == *id) { s.nuvem.itens.remove(id); } } s.nuvem.guardar(&s.loja.pasta)?; drop(s); remotas = ler_lista()?;
    }
    let mut antigas = false; let mut chegou: Option<String> = None;
    let mut ids: Vec<String> = locais.iter().map(|l| l.id.clone()).collect(); let mut so_la: Vec<String> = remotas.keys().filter(|k| !ids.contains(k)).cloned().collect(); so_la.sort(); ids.extend(so_la);
    for id in ids {
        let l = locais.iter().position(|l| l.id == id).map(|i| locais.swap_remove(i)); let (feito, r) = (itens.get(&id), remotas.get(&id));
        let mudei = l.as_ref().is_some_and(|l| feito.is_none_or(|f| f.sha != l.sha)); let mudaram = r.is_some_and(|r| feito.is_none_or(|f| f.versao != r.versao));
        if r.is_some_and(|r| r.app > app()) && (mudei || mudaram) { antigas = true; continue; }
        match (l, r) {
            (Some(l), Some(r)) if !r.apagada && r.sha == l.sha => { if mudaram || mudei { lembrar(m, &id, r.versao, &l.sha)?; } }
            (Some(l), Some(r)) if r.apagada && mudaram && !mudei => mudou |= tirar(m, &l)?,
            (Some(l), r) if mudei && (!mudaram || r.is_some_and(|r| r.apagada)) => if !(l.vazia && feito.is_none()) { enviar(m, &cod, &l, r.map_or(0, |r| r.versao), &mut avisos)?; },
            (l, Some(r)) if !r.apagada && mudaram => if baixar(m, &cod, &id, l.as_ref(), l.as_ref().is_some_and(|l| mudei && !(l.vazia && feito.is_none())), &mut avisos)? { mudou = true; if id != REGRAS { chegou.get_or_insert(id); } },
            // sumiu daqui sem ninguém excluir (arquivo estragado, por exemplo): volta da nuvem
            (None, Some(r)) if !r.apagada => if baixar(m, &cod, &id, None, false, &mut avisos)? { mudou = true; },
            _ => {}
        }
    }
    if antigas { avisos.push("Há fichas na nuvem salvas por uma versão mais nova do Astralis. Atualize este aparelho para recebê-las.".into()); }
    // aparelho novo: a ficha em branco que ele criou sozinho dá lugar às que chegaram
    if let (true, Some(id)) = (chegando, chegou) {
        let mut s = trancar(m); let vazias: Vec<String> = s.lista.iter().filter(|p| !s.nuvem.itens.contains_key(&p.id) && local(&s, p).vazia).map(|p| p.id.clone()).collect(); let atual = s.p().id.clone();
        for v in &vazias { if s.loja.arq(v).exists() { let _ = s.loja.excluir(v); } } s.lista.retain(|p| !vazias.contains(&p.id)); let quer = if vazias.contains(&atual) { &id } else { &atual }; s.i = s.lista.iter().position(|p| p.id == *quer).unwrap_or(0); s.refazer();
    }
    Ok(json!({"mudou": mudou, "avisos": avisos}))
}
fn lembrar(m: &Mutex<Mesa>, id: &str, versao: i64, sha: &str) -> Result<(), String> { let mut s = trancar(m); s.nuvem.itens.insert(id.into(), Feito { versao, sha: sha.into() }); s.nuvem.guardar(&s.loja.pasta) }
fn enviar(m: &Mutex<Mesa>, cod: &str, l: &Local, base: i64, avisos: &mut Vec<String>) -> Result<(), String> {
    if !l.imagens.is_empty() {
        let v = certo("POST", "/cofre/faltam", cod, Corpo::Json(json!(l.imagens)))?;
        for n in v["faltam"].as_array().into_iter().flatten().filter_map(|x| x.as_str()) {
            let Some(b) = trancar(m).loja.imagem(n) else { continue }; let (s, r) = pedir("PUT", &format!("/cofre/imagem/{n}"), cod, Corpo::Bytes(&b))?;
            if s == 413 { avisos.push(format!("Uma imagem de {} não foi para a nuvem. {}", l.nome, falha(&r))); } else if s != 200 { return Err(falha(&r)); }
        }
    }
    let (s, b) = pedir("PUT", &format!("/cofre/ficha/{}", l.id), cod, Corpo::Json(json!({"base": base, "dados": l.dados, "sha": l.sha, "app": app(), "imagens": l.imagens})))?;
    match s { 200 => lembrar(m, &l.id, ler(&b)["versao"].as_i64().unwrap_or(base + 1), &l.sha), 409 => Ok(()), /* outro aparelho chegou antes: fica para a próxima vez */ _ => Err(format!("{}: {}", l.nome, falha(&b))) }
}
/// a ficha foi excluída em outro aparelho: aqui ela vai para Excluidos
fn tirar(m: &Mutex<Mesa>, l: &Local) -> Result<bool, String> {
    let mut s = trancar(m); if l.id == REGRAS || local_de(&s, &l.id).is_none_or(|x| x.sha != l.sha) { return Ok(false); }
    if s.loja.arq(&l.id).exists() { s.loja.excluir(&l.id).map_err(|e| format!("Não consegui excluir.\n{e}"))?; } let atual = s.p().id.clone(); s.lista.retain(|p| p.id != l.id); if s.lista.is_empty() { let n = novo(&s.r); s.lista.push(n); }
    s.i = s.lista.iter().position(|p| p.id == atual).unwrap_or(0); s.nuvem.itens.remove(&l.id); s.nuvem.guardar(&s.loja.pasta)?; s.refazer(); Ok(true)
}
fn baixar(m: &Mutex<Mesa>, cod: &str, id: &str, l: Option<&Local>, conflito: bool, avisos: &mut Vec<String>) -> Result<bool, String> {
    let v = certo("GET", &format!("/cofre/ficha/{id}"), cod, Corpo::Nada)?; let (Some(dados), Some(versao)) = (v["dados"].as_str(), v["versao"].as_i64()) else { return Err(SEM_REDE.into()) }; if v["app"].as_i64().unwrap_or(0) > app() { return Ok(false); }
    // enquanto a internet respondia, a pessoa pode ter mexido na ficha: aí espera a próxima vez
    let igual = |s: &Mesa| match (l, local_de(s, id)) { (Some(l), Some(x)) => l.sha == x.sha, (None, None) => !s.nuvem.apagar.iter().any(|x| x == id), _ => false };
    if id == REGRAS {
        let c = Config::de_xml(dados)?; let mut s = trancar(m); if !igual(&s) || s.nuvem.codigo != cod { return Ok(false); }
        let r = match &c.regras { Some(t) => crate::regras::Regras::de_texto(t)?, None => crate::regras::Regras::de_texto(crate::regras::ORIGINAIS)? };
        if conflito { let d = s.loja.pasta.join("Excluidos"); std::fs::create_dir_all(&d).and_then(|_| std::fs::write(d.join("config antes da nuvem.xml"), s.cfg.para_xml())).map_err(|e| e.to_string())?; avisos.push("A tabela de níveis e as regras deste aparelho eram diferentes e foram trocadas pelas da nuvem. As daqui ficaram na pasta Excluidos.".into()); }
        s.cfg.regras = c.regras; if !c.niveis.is_empty() { s.cfg.niveis = c.niveis; } s.cfg.pontos_iniciais = c.pontos_iniciais; s.r = r; let nr = s.r.clone(); for p in &mut s.lista { ajustar(p, &nr); }
        s.refazer(); let x = sha(&regras_xml(&s.cfg)); drop(s); lembrar(m, id, versao, &x)?; return Ok(true);
    }
    let p = Personagem::de_xml(dados).map_err(|_| "Uma ficha da nuvem não pôde ser lida.")?; if p.id != id { return Err("Uma ficha da nuvem não pôde ser lida.".into()); }
    for n in troca::imagens(&mut p.clone()) { if n.is_empty() || trancar(m).loja.imagem(n).is_some() { continue; } let (s, b) = pedir("GET", &format!("/cofre/imagem/{n}"), cod, Corpo::Nada)?; if s == 200 { trancar(m).loja.guardar_com_nome(n, &b)?; } else if s != 404 { return Err(falha(&b)); } }
    let mut s = trancar(m); if !igual(&s) || s.nuvem.codigo != cod { return Ok(false); }
    let mut q = p.clone(); ajustar(&mut q, &s.r); if q.arma != p.arma || q.classe != p.classe || q.visao != p.visao || q.rank != p.rank { avisos.push(format!("A ficha {} usa uma arma ou classe que não existe nas regras deste aparelho e não foi trazida da nuvem.", Mesa::nome_de(&p))); return Ok(false); }
    let nome = Mesa::nome_de(&q); let x = q.para_xml(); let pos = s.lista.iter().position(|p| p.id == id);
    if let (true, Some(i)) = (conflito, pos) {
        let mut c = s.lista[i].clone(); c.id = novo_id(); c.nome = format!("{} (cópia deste aparelho)", Mesa::nome_de(&c)); Loja::gravar(&s.loja.arq(&c.id), &c.para_xml()).map_err(|e| format!("Não consegui guardar a cópia da ficha.\n{e}"))?; s.lista.push(c);
        avisos.push(format!("{nome} foi mudada aqui e em outro aparelho. Guardei as duas: a da nuvem e uma cópia com o que estava aqui."));
    }
    Loja::gravar(&s.loja.arq(id), &x).map_err(|e| format!("Não consegui salvar a ficha da nuvem.\n{e}"))?; match pos { Some(i) => s.lista[i] = q, None => s.lista.push(q) }
    s.nuvem.itens.insert(id.into(), Feito { versao, sha: sha(&x) }); s.nuvem.guardar(&s.loja.pasta)?; s.refazer(); Ok(true)
}

// ---- mesa online: o alvo é de todos
#[derive(Clone, Debug, PartialEq)]
pub struct Alvo { pub elemento: String, pub vida: i32, pub vida_max: i32, pub defesa: i32, pub desvio: f64, pub efeitos: Vec<Continuo> }
/// `dono`: a ficha que está com o alvo da mesa; `base`: o último alvo que a mesa e esta ficha tinham igual; `visto`: a última rolagem já contada
pub struct Online { pub dono: String, pub base: Alvo, pub visto: u64 }
impl Alvo {
    pub fn de(p: &Personagem) -> Alvo { Alvo { elemento: p.alvo_elemento.clone(), vida: p.alvo_vida, vida_max: p.alvo_vida_max, defesa: p.alvo_defesa, desvio: p.alvo_desvio, efeitos: p.alvo_efeitos.clone() } }
    pub fn por(&self, p: &mut Personagem) { p.alvo_elemento = self.elemento.clone(); p.alvo_vida = self.vida; p.alvo_vida_max = self.vida_max; p.alvo_defesa = self.defesa; p.alvo_desvio = self.desvio; p.alvo_efeitos = self.efeitos.clone(); }
    pub fn json(&self) -> Value { json!({"elemento": self.elemento, "vida": self.vida, "vidaMax": self.vida_max, "defesa": self.defesa, "desvio": self.desvio, "efeitos": self.efeitos.iter().map(ejson).collect::<Vec<_>>()}) }
    pub fn ler(v: &Value, elementos: &[String]) -> Alvo {
        let n = |v: &Value, a: i64, b: i64| v.as_i64().unwrap_or(0).clamp(a, b) as i32; let t = |v: &Value| v.as_str().unwrap_or("").chars().take(60).collect::<String>(); let elem = t(&v["elemento"]);
        let efeitos = v["efeitos"].as_array().into_iter().flatten().take(30).map(|e| Continuo { nome: t(&e["nome"]), dados: t(&e["dados"]), elemento: t(&e["elemento"]), fixo: n(&e["fixo"], -100_000_000, 100_000_000), vida: n(&e["vida"], 0, 1000), turnos: n(&e["turnos"], 0, 9999), quebra: t(&e["quebra"]), terreno: e["terreno"] == true, tipo: Some(t(&e["tipo"])).filter(|x| TIPOS.contains(&x.as_str())).unwrap_or_default(), guardado: n(&e["guardado"], 0, 100_000_000), novo: e["novo"] == true }).filter(|e| !e.nome.is_empty()).collect();
        Alvo { elemento: if elementos.contains(&elem) { elem } else { String::new() }, vida: n(&v["vida"], 0, 9_999_999), vida_max: n(&v["vidaMax"], 0, 9_999_999), defesa: n(&v["defesa"], 0, 9_999_999), desvio: v["desvio"].as_f64().unwrap_or(0.05).clamp(0.0, 1.0), efeitos }
    }
    /// o que mudou desde `a`, para a mesa somar ao que os outros fizeram; None se nada
    pub fn mudanca(&self, a: &Alvo) -> Option<Value> {
        let mut m = Map::new(); if self.vida != a.vida { m.insert("vida".into(), json!(self.vida - a.vida)); }
        if self.elemento != a.elemento { m.insert("elemento".into(), json!(self.elemento)); } if self.vida_max != a.vida_max { m.insert("vidaMax".into(), json!(self.vida_max)); } if self.defesa != a.defesa { m.insert("defesa".into(), json!(self.defesa)); } if self.desvio != a.desvio { m.insert("desvio".into(), json!(self.desvio)); }
        let por: Vec<Value> = self.efeitos.iter().filter(|e| !a.efeitos.contains(e)).map(|e| { let mut v = ejson(e); if let Some(x) = a.efeitos.iter().find(|x| x.nome == e.nome) { v["soma"] = json!(e.guardado - x.guardado); } else if e.sem_fim() { v["soma"] = json!(e.guardado); } v }).collect(); if !por.is_empty() { m.insert("por".into(), json!(por)); }
        let tirar: Vec<&str> = a.efeitos.iter().filter(|x| !self.efeitos.iter().any(|e| e.nome == x.nome)).map(|x| x.nome.as_str()).collect(); if !tirar.is_empty() { m.insert("tirar".into(), json!(tirar)); }
        if m.is_empty() { None } else { Some(Value::Object(m)) }
    }
}
fn ejson(e: &Continuo) -> Value { json!({"nome": e.nome, "dados": e.dados, "elemento": e.elemento, "fixo": e.fixo, "vida": e.vida, "turnos": e.turnos, "quebra": e.quebra, "terreno": e.terreno, "tipo": e.tipo, "guardado": e.guardado, "novo": e.novo}) }

impl Mesa {
    pub fn desligar_nuvem(&mut self) -> Result<(), String> { self.nuvem.codigo.clear(); self.nuvem.itens.clear(); self.nuvem.apagar.clear(); self.nuvem.guardar(&self.loja.pasta) }
    /// trocar de ficha no meio da mesa: o alvo da mesa vai junto
    pub(crate) fn alinhar(&mut self) { let Some(o) = &mut self.online else { return }; let p = &mut self.lista[self.i]; if o.dono != p.id { o.dono = p.id.clone(); o.base.por(p); } }
    pub(crate) fn jogador(&self) -> Value { let p = self.p(); json!({"nome": Mesa::nome_de(p), "linha": format!("Nível {}  •  {}  •  {}", self.s.nivel, p.classe, p.arma), "elemento": crate::regras::elem(&p.visao), "vida": [self.vida(), self.s.vida_max()], "energia": [self.energia(), self.s.energia_max()], "memo": if self.tem_memo() { json!({"nome": self.nome_memo(), "vida": [self.vida_memo(), self.sm.vida_max()]}) } else { Value::Null }}) }
    /// comandos da mesa que não precisam de internet. None: não é daqui. O booleano pede a tela inteira de volta
    pub(crate) fn mesa_online(&mut self, nome: &str, a: &Value) -> Option<Result<(Value, bool), String>> {
        Some(match nome {
            // 8 letras: entra como jogador. O código do mestre é o da mesa com a chave no fim, 20 ao todo
            "mesaLigar" => match { let c = a["codigo"].as_str().unwrap_or(""); limpar(c, 8).or_else(|| limpar(c, 20)) } { None => Err("Esse código não está completo. O da mesa tem 8 letras e números, e o do mestre tem 20.".into()), Some(c) => {
                let (c, chave) = (c[..8].to_string(), c[8..].to_string());
                if c != self.nuvem.sala || !chave.is_empty() && chave != self.nuvem.mestre { self.fechar_visita(); if c != self.nuvem.sala { self.online = None; } self.nuvem.sala = c.clone(); self.nuvem.mestre = chave; if let Err(e) = self.nuvem.guardar(&self.loja.pasta) { return Some(Err(e)); } }
                Ok((json!({"endereco": servidor().replacen("http", "ws", 1) + "/sala", "codigo": c, "mestre": self.nuvem.mestre, "id": self.nuvem.aparelho, "jogador": self.jogador(), "alvo": Alvo::de(self.p()).json()}), false)) } },
            "mesaReceber" => { let novo = Alvo::ler(&a["alvo"], &self.r.elementos); let meu = Alvo::de(self.p());
                if let Some(o) = &mut self.online { if o.dono == self.lista[self.i].id { if let Some(d) = meu.mudanca(&o.base) { o.base = meu; return Some(Ok((json!({"muda": d}), false))); } } }
                let visto = self.online.as_ref().map_or_else(|| self.log.first().map_or(0, |l| l.n), |o| o.visto); let i = self.i; let igual = meu == novo; if !igual { novo.por(&mut self.lista[i]); }
                self.online = Some(Online { dono: self.p().id.clone(), base: novo, visto }); if !igual { self.mudou(); } Ok((Value::Null, true)) }
            "mesaPuxar" => { let (meu, jogador) = (Alvo::de(self.p()), self.jogador()); let Some(o) = &mut self.online else { return Some(Ok((Value::Null, false))) }; let muda = meu.mudanca(&o.base); o.base = meu;
                let rol: Vec<Value> = self.log.iter().filter(|l| l.n > o.visto).map(|l| json!({"titulo": l.titulo, "det": l.det})).rev().collect(); o.visto = self.log.first().map_or(o.visto, |l| l.n.max(o.visto)); Ok((json!({"muda": muda, "jogador": jogador, "rolagens": rol}), false)) }
            "mesaSair" => { self.fechar_visita(); self.online = None; self.nuvem.sala.clear(); self.nuvem.mestre.clear(); self.nuvem.guardar(&self.loja.pasta).map(|_| (Value::Null, true)) }
            "nuvemSair" => self.desligar_nuvem().map(|_| (Value::Null, true)),
            _ => return None,
        })
    }
}

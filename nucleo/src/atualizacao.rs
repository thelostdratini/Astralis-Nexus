//! Procura versão nova nas releases do GitHub do projeto. Não envia nenhum dado da ficha.
use serde_json::{json, Value};
use std::io::Read;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
pub const PAGINA: &str = "https://github.com/thelostdratini/Astralis-Nexus/releases/latest";
const FONTE: &str = "https://github.com/thelostdratini/Astralis-Nexus/releases/latest/download/";
const SEM_REDE: &str = "Não consegui falar com o GitHub. Veja a internet e tente de novo.";
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");
#[derive(Clone, Debug, PartialEq)]
pub struct Nova { pub versao: String, pub sha: String, pub novidades: String }

/// 2.0.0 aparece como 2.0
pub fn curta(v: &str) -> String { let n = numeros(v); if n[2] > 0 { format!("{}.{}.{}", n[0], n[1], n[2]) } else { format!("{}.{}", n[0], n[1]) } }
fn numeros(v: &str) -> [u32; 3] { let mut r = [0; 3]; for (d, t) in r.iter_mut().zip(v.trim().split('.')) { *d = t.parse().unwrap_or(0); } r }
fn baixar(nome: &str, max: u64) -> Result<Vec<u8>, String> {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let r = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(20)).timeout_read(Duration::from_secs(20)).user_agent("AstralisNexus").build().get(&format!("{FONTE}{nome}?t={t}")).call().map_err(|_| SEM_REDE.to_string())?;
    let mut b = Vec::new(); r.into_reader().take(max).read_to_end(&mut b).map_err(|_| SEM_REDE.to_string())?; Ok(b)
}
/// None quando já é a mais nova
pub fn ler(texto: &str, atual: &str) -> Result<Option<Nova>, String> {
    let mut n = Nova { versao: String::new(), sha: String::new(), novidades: String::new() };
    for (c, v) in texto.lines().filter_map(|l| l.split_once('=')) { let v = v.trim().to_string(); match c.trim().trim_start_matches('\u{feff}') { "versao" => n.versao = v, "sha256" => n.sha = v.to_lowercase(), "novidades" => n.novidades = v, _ => {} } }
    if n.versao.is_empty() || n.sha.len() != 64 { return Err("O arquivo de versão do GitHub está incompleto.".into()); }
    Ok(if numeros(&n.versao) > numeros(atual) { Some(n) } else { None })
}
pub fn procurar() -> Result<Option<Nova>, String> { procurar_desde(VERSAO) }
pub fn procurar_desde(atual: &str) -> Result<Option<Nova>, String> { ler(&String::from_utf8_lossy(&baixar("versao.txt", 1 << 20)?), atual) }
pub fn json(n: &Option<Nova>) -> Value { match n { Some(n) => json!({"nova": curta(&n.versao), "novidades": n.novidades}), None => json!({"nova": null, "atual": curta(VERSAO)}) } }

/// o Windows deixa renomear um programa aberto: o antigo sai do lugar e o novo entra; se falhar, volta como estava
#[cfg(windows)]
pub fn instalar(n: &Nova) -> Result<(), String> {
    use sha2::{Digest, Sha256}; use std::fs;
    const PASTA: &str = "O Windows não deixou trocar o arquivo nesta pasta. Mova o programa para outra pasta e tente de novo.";
    let b = baixar("AstralisNexus.exe", 200 << 20)?; let sha: String = Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect();
    if b.len() < 1000 || !b.starts_with(b"MZ") || sha != n.sha { return Err("O arquivo baixado não confere com o do GitHub. Tente de novo em alguns minutos.".into()); }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?; let novo = com(&exe, ".novo"); let antigo = com(&exe, ".antigo");
    fs::write(&novo, b).map_err(|_| PASTA)?; if antigo.exists() { fs::remove_file(&antigo).map_err(|_| PASTA)?; } fs::rename(&exe, &antigo).map_err(|_| PASTA)?;
    if fs::rename(&novo, &exe).is_err() { let _ = fs::rename(&antigo, &exe); return Err(PASTA.into()); } Ok(())
}
#[cfg(windows)]
fn com(p: &std::path::Path, f: &str) -> std::path::PathBuf { let mut n = p.as_os_str().to_owned(); n.push(f); n.into() }
/// apaga a versão anterior, esperando ela terminar de fechar
#[cfg(windows)]
pub fn limpar() { if let Ok(e) = std::env::current_exe() { let a = com(&e, ".antigo"); for _ in 0..20 { if !a.exists() || std::fs::remove_file(&a).is_ok() { break; } std::thread::sleep(Duration::from_millis(500)); } } }

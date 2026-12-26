//! Tudo o que o Astralis Nexus sabe fazer sem depender de janela ou de sistema:
//! a tela só mostra o que o núcleo manda e devolve o que a pessoa fez.
#![recursion_limit = "256"]
pub mod armas;
pub mod atualizacao;
pub mod calc;
pub mod dado;
pub mod estoque;
pub mod loja;
pub mod mesa;
pub mod mestre;
pub mod nuvem;
pub mod poliedro;
pub mod regras;
pub mod som;
pub mod textos;
pub mod troca;
pub mod turnos;
pub mod visoes;
pub mod visao;

pub use mesa::Mesa;

use serde_json::{json, Value};
use std::sync::{Mutex, MutexGuard};
/// segue funcionando mesmo se um pedido anterior tiver falhado no meio
pub fn trancar(m: &Mutex<Mesa>) -> MutexGuard<'_, Mesa> { m.lock().unwrap_or_else(|e| e.into_inner()) }
/// pedidos da tela; a internet é consultada sem prender o resto
pub fn chamar(m: &Mutex<Mesa>, nome: &str, args: &Value) -> Result<Value, String> {
    if let Some(r) = nuvem::chamar(m, nome, args) { return r; }
    if nome != "procurar" { return trancar(m).api(nome, args); }
    let n = atualizacao::procurar()?; let r = atualizacao::json(&n); trancar(m).guardar_nova(n); Ok(if r.is_null() { json!({}) } else { r })
}

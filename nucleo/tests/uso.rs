//! O programa usado de ponta a ponta sem janela: guardar, reabrir, arquivos estragados, sorteio e aviso de versão nova.
use nucleo::{atualizacao::{curta, ler}, Mesa};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};
fn pasta(n: &str) -> PathBuf { let p = std::env::temp_dir().join(format!("astralis_{n}_{}", std::process::id())); let _ = fs::remove_dir_all(&p); p }
fn faz(m: &mut Mesa, n: &str, a: Value) -> Value { m.api(n, &a).unwrap_or_else(|e| panic!("{n}: {e}")) }

#[test]
fn guarda_e_reabre() {
    let d = pasta("guarda"); let mut m = Mesa::abrir(&d, false).unwrap();
    let nome = "Kaya <b>&\"' çã\u{1F600}"; faz(&mut m, "escrever", json!({"campo": "nome", "texto": nome, "fim": true}));
    faz(&mut m, "escrever", json!({"campo": "anotacoes", "texto": "a\nb  c\n", "fim": true})); faz(&mut m, "escrever", json!({"campo": "atributo.1", "texto": "15", "fim": true}));
    faz(&mut m, "escolher", json!({"campo": "classe", "valor": "Recordação"})); faz(&mut m, "todos", json!({"v": 5})); faz(&mut m, "bordas", json!({"v": "pretas"}));
    let png = [0x89, b'P', b'N', b'G', 1, 2, 3]; use base64::Engine; faz(&mut m, "guardarImagem", json!({"campo": "retrato", "dados": base64::engine::general_purpose::STANDARD.encode(png)}));
    faz(&mut m, "novo", json!({})); faz(&mut m, "trocar", json!({"i": 0})); assert!(m.salvar_pendente()); let a = faz(&mut m, "estado", json!({})); drop(m);
    let mut m = Mesa::abrir(&d, false).unwrap(); let b = faz(&mut m, "estado", json!({}));
    for k in ["campos", "escolhas", "status", "vida", "cfg", "imagens", "id"] { assert_eq!(a["v"][k], b["v"][k], "{k}"); }
    for k in ["pecas", "total", "todos"] { assert_eq!(a["v"]["set"][k], b["v"]["set"][k], "{k}"); }
    assert_eq!(b["v"]["nomes"].as_array().unwrap().len(), 2); // a ordem é a dos arquivos, como no programa antigo
    assert_eq!(b["v"]["campos"]["nome"], nome); assert_eq!(b["x"]["avisos"], json!([]));
    // excluir só tira da lista: o arquivo vai para Excluidos
    let id = m.p().id.clone(); faz(&mut m, "excluir", json!({})); assert!(d.join("Excluidos").join(format!("{id}.xml")).exists()); drop(m);
    assert_eq!(faz(&mut Mesa::abrir(&d, false).unwrap(), "estado", json!({}))["v"]["nomes"].as_array().unwrap().len(), 1); fs::remove_dir_all(d).unwrap();
}
#[test]
fn arquivo_estragado_nao_some() {
    let d = pasta("ruim"); let mut m = Mesa::abrir(&d, false).unwrap(); faz(&mut m, "escrever", json!({"campo": "nome", "texto": "Boa", "fim": true})); m.salvar(); drop(m);
    let ruim = d.join("Personagens").join("0000.xml"); fs::write(&ruim, "<Personagem><Nome>Lum").unwrap(); fs::write(d.join("config.xml"), "nada").unwrap();
    let mut m = Mesa::abrir(&d, false).unwrap(); let e = faz(&mut m, "estado", json!({})); assert_eq!(e["x"]["avisos"].as_array().unwrap().len(), 2, "{}", e["x"]); assert_eq!(e["v"]["nomes"], json!(["Boa"]));
    m.salvar(); assert_eq!(fs::read_to_string(&ruim).unwrap(), "<Personagem><Nome>Lum"); assert_eq!(fs::read_to_string(d.join("config.xml.danificado")).unwrap(), "nada"); fs::remove_dir_all(d).unwrap();
}
#[test]
fn pedidos_errados_nao_derrubam() {
    let d = pasta("erros"); let mut m = Mesa::abrir(&d, true).unwrap();
    for n in ["nada", "escrever", "escolher", "trocar", "passo", "ajuste", "artefato", "habilidade", "imagem", "guardarImagem", "importar", "xp"] { for a in [json!({}), json!(null), json!({"campo": "atributo.99", "texto": "1", "k": 99, "i": 99, "n": -5, "dados": "@@", "que": "ponto", "alvo": "x", "valor": "x", "nome": "../../config.xml"})] { let _ = m.api(n, &a); } }
    assert!(m.api("importar", &json!({"dados": "b2k="})).is_err()); assert!(m.api("estado", &json!({})).is_ok()); fs::remove_dir_all(d).unwrap();
}
#[test]
fn sorteio_justo() {
    let d = pasta("sorte"); let mut m = Mesa::abrir(&d, false).unwrap(); let mut c = [0; 6]; let n = 20000;
    for _ in 0..n { let r = faz(&mut m, "rolar", json!({"expr": "1d6"})); let v = r["x"]["linhas"][0]["grupos"][0]["pecas"][0]["valor"].as_i64().unwrap(); c[v as usize - 1] += 1; }
    for x in c { assert!((x as f64 / n as f64 - 1.0 / 6.0).abs() < 0.012, "{c:?}"); }
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn acerto_justo() {
    let d = pasta("acerto"); let mut m = Mesa::abrir(&d, false).unwrap(); let n = 20000;
    // sem desvio do alvo, a chance é 5% + a Precisão da ficha
    faz(&mut m, "escrever", json!({"campo": "bonusPrecisao", "texto": "40", "fim": true})); faz(&mut m, "escrever", json!({"campo": "alvoDesvio", "texto": "0", "fim": true}));
    let quer = 0.05 + m.api("estado", &json!({})).unwrap()["v"]["status"][1]["valor"].as_str().unwrap().trim_end_matches('%').replace(',', ".").parse::<f64>().unwrap() / 100.0;
    let acertos = (0..n).filter(|_| !faz(&mut m, "atacar", json!({}))["x"]["placas"][0]["titulo"].as_str().unwrap().contains("errou")).count(); let foi = acertos as f64 / n as f64; assert!((foi - quer).abs() < 0.015, "acertou {foi}, devia {quer}"); fs::remove_dir_all(d).unwrap();
}
#[test]
fn versao_nova() {
    let s = "a".repeat(64); let t = |v: &str| format!("\u{feff}versao={v}\r\nsha256={s}\r\nnovidades=Coisa = nova\r\n");
    assert_eq!(ler(&t("2.1"), "2.0.0").unwrap().unwrap().novidades, "Coisa = nova"); assert!(ler(&t("2.10"), "2.9.0").unwrap().is_some());
    for v in ["2.0", "1.8", "1.10"] { assert!(ler(&t(v), "2.0.0").unwrap().is_none(), "{v}"); } assert!(ler("versao=3.0", "2.0.0").is_err()); assert_eq!(curta("2.0.0"), "2.0"); assert_eq!(curta("2.0.1"), "2.0.1");
}

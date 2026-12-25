//! Fichas na nuvem e alvo da mesa. Os testes com servidor precisam de ASTRALIS_SERVIDOR=http://127.0.0.1:<porta> (wrangler dev em servidor/); sem ele, são pulados.
use nucleo::{chamar, nuvem::{limpar, Alvo}, trancar, Mesa};
use serde_json::{json, Value};
use std::{fs, path::PathBuf, sync::Mutex};
fn pasta(n: &str) -> PathBuf { let p = std::env::temp_dir().join(format!("astralis_nuvem_{n}_{}", std::process::id())); let _ = fs::remove_dir_all(&p); p }
fn abre(n: &str) -> Mutex<Mesa> { Mutex::new(Mesa::abrir(&pasta(n), false).unwrap()) }
fn faz(m: &Mutex<Mesa>, n: &str, a: Value) -> Value { chamar(m, n, &a).unwrap_or_else(|e| panic!("{n}: {e}")) }
fn poe(m: &Mutex<Mesa>, c: &str, t: &str) { faz(m, "escrever", json!({"campo": c, "texto": t, "fim": true})); }
fn nomes(m: &Mutex<Mesa>) -> Vec<String> { let mut l: Vec<String> = trancar(m).lista.iter().map(|p| p.nome.clone()).collect(); l.sort(); l }
fn sinc(m: &Mutex<Mesa>) -> Value { faz(m, "nuvemSincronizar", json!({})) }
fn servidor() -> bool { let s = std::env::var("ASTRALIS_SERVIDOR").is_ok(); if !s { eprintln!("sem servidor: pulado"); } s }

#[test]
fn codigo_como_a_pessoa_digita() { assert_eq!(limpar(" abcd-efgh ", 8).as_deref(), Some("ABCDEFGH")); assert_eq!(limpar("ABCD-EFG0", 8), None); assert_eq!(limpar("ABC", 8), None); }

#[test]
fn alvo_da_mesa_soma_e_nao_apaga() {
    let m = abre("alvo"); poe(&m, "nome", "Ana"); poe(&m, "alvoVida", "500"); let x = faz(&m, "mesaLigar", json!({"codigo": "abcd-efgh"})); assert_eq!(x["alvo"]["vida"], 500); assert!(x["endereco"].as_str().unwrap().starts_with("ws"));
    let mut alvo = x["alvo"].clone(); alvo["vida"] = json!(300); alvo["elemento"] = json!("Cryo"); alvo["efeitos"] = json!([{"nome": "Carregado", "tipo": "marcas", "elemento": "Electro", "guardado": 2}, {"nome": "Torto", "tipo": "invasao", "guardado": 99999999999i64}]);
    assert!(faz(&m, "mesaReceber", json!({"alvo": alvo}))["v"]["campos"]["alvoVida"] == "300"); let x = faz(&m, "mesaPuxar", json!({})); assert_eq!(x["muda"], Value::Null); assert_eq!(x["rolagens"], json!([]));
    assert_eq!(trancar(&m).p().alvo_efeitos[1].tipo, ""); poe(&m, "alvoVida", "260"); faz(&m, "marcasAlvo", json!({"d": 1})); faz(&m, "tirarEfeito", json!({"nome": "Torto"}));
    // chegou o golpe de outra pessoa antes de o meu sair: o meu vai primeiro e nada se perde
    let r = faz(&m, "mesaReceber", json!({"alvo": alvo})); assert_eq!(r["muda"]["vida"], -40); assert_eq!(r["muda"]["por"][0]["soma"], 1); assert_eq!(r["muda"]["tirar"], json!(["Torto"])); assert_eq!(trancar(&m).p().alvo_vida, 260);
    assert_eq!(faz(&m, "mesaPuxar", json!({}))["muda"], Value::Null); faz(&m, "xp", json!({"n": 5})); assert_eq!(faz(&m, "mesaPuxar", json!({}))["rolagens"].as_array().unwrap().len(), trancar(&m).log.len()); assert_eq!(faz(&m, "mesaPuxar", json!({}))["rolagens"], json!([]));
    // trocar de ficha leva o alvo da mesa, sem contar como mudança
    faz(&m, "novo", json!({})); assert_eq!(trancar(&m).p().alvo_vida, 260); assert_eq!(faz(&m, "mesaPuxar", json!({}))["muda"], Value::Null);
    let a = Alvo::de(trancar(&m).p()); assert_eq!(Alvo::ler(&a.json(), &["Cryo".into()]), a); faz(&m, "mesaSair", json!({})); poe(&m, "alvoVida", "1"); assert_eq!(faz(&m, "mesaPuxar", json!({})), Value::Null);
}

#[test]
fn dois_aparelhos_ficam_iguais() {
    if !servidor() { return; }
    let (a, b) = (abre("a"), abre("b")); poe(&a, "nome", "Kaya <&> ç"); faz(&a, "nivelMais", json!({}));
    use base64::Engine; let png = [vec![0x89, b'P', b'N', b'G'], vec![7; 1_500_000]].concat(); faz(&a, "guardarImagem", json!({"campo": "retrato", "dados": base64::engine::general_purpose::STANDARD.encode(&png)}));
    faz(&a, "nuvemCriar", json!({})); let cod = trancar(&a).nuvem.codigo.clone(); assert_eq!(cod.len(), 20);
    let x = faz(&b, "nuvemEntrar", json!({"codigo": cod.to_lowercase()})); assert_eq!(x["mudou"], true); assert_eq!(nomes(&b), ["Kaya <&> ç"], "a ficha em branco some"); assert_eq!(trancar(&b).cfg.niveis.len(), trancar(&a).cfg.niveis.len());
    { let s = trancar(&b); assert_eq!(s.loja.imagem(&s.p().retrato).unwrap(), png); } assert_eq!(trancar(&a).p().para_xml(), trancar(&b).p().para_xml()); for m in [&a, &b] { assert_eq!(sinc(m)["mudou"], false); }
    // muda num, chega no outro
    poe(&b, "titulo", "Caçadora"); sinc(&b); assert_eq!(sinc(&a)["mudou"], true); assert_eq!(trancar(&a).p().titulo, "Caçadora"); assert_eq!(sinc(&a)["mudou"], false);
    // os dois mudam: as duas ficam
    poe(&a, "titulo", "do PC"); poe(&b, "titulo", "do celular"); sinc(&a); let x = sinc(&b); assert!(x["avisos"][0].as_str().unwrap().contains("Guardei as duas"), "{x}"); assert_eq!(trancar(&b).p().titulo, "do PC"); assert!(trancar(&b).lista.iter().any(|p| p.titulo == "do celular" && p.nome.ends_with("(cópia deste aparelho)")));
    sinc(&b); sinc(&a); assert_eq!(nomes(&a), nomes(&b)); assert_eq!(nomes(&a).len(), 2);
    // excluir num exclui no outro, e o arquivo fica em Excluidos
    let i = trancar(&b).lista.iter().position(|p| p.titulo == "do celular").unwrap(); let id = trancar(&b).lista[i].id.clone(); faz(&b, "trocar", json!({"i": i})); faz(&b, "excluir", json!({})); sinc(&b); assert_eq!(sinc(&a)["mudou"], true); assert_eq!(nomes(&a).len(), 1); assert!(trancar(&a).loja.pasta.join("Excluidos").join(format!("{id}.xml")).exists());
    // excluída aqui, mas mudada depois lá: volta
    faz(&b, "excluir", json!({})); poe(&a, "titulo", "ainda uso"); sinc(&a); sinc(&b); assert!(trancar(&b).lista.iter().any(|p| p.titulo == "ainda uso"));
    // reabrir lembra de tudo
    let d = trancar(&b).loja.pasta.clone(); assert!(trancar(&b).salvar_pendente()); drop(b); let b = Mutex::new(Mesa::abrir(&d, false).unwrap()); assert_eq!(trancar(&b).nuvem.codigo, cod); assert_eq!(sinc(&b)["mudou"], false);
    // apagar da nuvem não apaga daqui
    faz(&a, "nuvemApagarTudo", json!({})); assert!(trancar(&a).nuvem.codigo.is_empty() && nomes(&a).len() == 1); assert!(chamar(&b, "nuvemSincronizar", &json!({})).unwrap_err().contains("não encontrado")); assert!(!nomes(&b).is_empty()); assert!(chamar(&b, "nuvemEntrar", &json!({"codigo": "ABC"})).is_err());
    faz(&b, "nuvemSair", json!({})); for m in [a, b] { let p = trancar(&m).loja.pasta.clone(); drop(m); fs::remove_dir_all(p).unwrap(); }
}
#[test]
fn juntar_fichas_de_dois_aparelhos() {
    if !servidor() { return; }
    let (a, b) = (abre("c"), abre("d")); poe(&a, "nome", "Do A"); poe(&b, "nome", "Do B"); poe(&a, "pontosIniciais", "50"); poe(&b, "pontosIniciais", "60"); faz(&a, "nuvemCriar", json!({})); let cod = trancar(&a).nuvem.codigo.clone();
    let x = faz(&b, "nuvemEntrar", json!({"codigo": cod})); assert!(x["avisos"][0].as_str().unwrap().contains("tabela de níveis")); assert_eq!(trancar(&b).cfg.pontos_iniciais, 50); assert_eq!(trancar(&b).p().nome, "Do B", "a ficha aberta continua aberta"); sinc(&a); assert_eq!(nomes(&a), ["Do A", "Do B"]); assert_eq!(nomes(&b), nomes(&a));
    faz(&a, "nuvemApagarTudo", json!({})); for m in [a, b] { let p = trancar(&m).loja.pasta.clone(); drop(m); fs::remove_dir_all(p).unwrap(); }
}

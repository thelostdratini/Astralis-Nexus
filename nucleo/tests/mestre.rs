//! O mestre abre e muda a ficha de um jogador, sem servidor: as mensagens passam direto de um para o outro.
use nucleo::{chamar, trancar, Mesa};
use serde_json::{json, Value};
use std::{fs, path::PathBuf, sync::Mutex};
fn pasta(n: &str) -> PathBuf { let p = std::env::temp_dir().join(format!("astralis_mestre_{n}_{}", std::process::id())); let _ = fs::remove_dir_all(&p); p }
fn faz(m: &Mutex<Mesa>, n: &str, a: Value) -> Value { chamar(m, n, &a).unwrap_or_else(|e| panic!("{n}: {e}")) }
fn poe(m: &Mutex<Mesa>, c: &str, t: &str) { assert_eq!(faz(m, "escrever", json!({"campo": c, "texto": t, "fim": true}))["x"]["ok"], true, "{c}"); }
fn chega(mestre: &Mutex<Mesa>, jog: &Mutex<Mesa>) -> Value { faz(mestre, "mesaVisitar", json!({"jogador": "bia", "corpo": faz(jog, "mesaFicha", json!({}))})) }
fn manda(mestre: &Mutex<Mesa>, jog: &Mutex<Mesa>) -> Value { let x = faz(mestre, "mesaVisitaPuxar", json!({})); if !x["muda"].is_null() { faz(jog, "mesaMudar", x.clone()); } x }
const COD: &str = "ABCD-EFGH";
fn dois(n: &str) -> (Mutex<Mesa>, Mutex<Mesa>) {
    let (m, b) = (Mutex::new(Mesa::abrir(&pasta(&format!("{n}_m")), false).unwrap()), Mutex::new(Mesa::abrir(&pasta(&format!("{n}_b")), false).unwrap()));
    faz(&m, "mesaLigar", json!({"codigo": format!("{COD}JKMNPQRSTUVW")})); faz(&b, "mesaLigar", json!({"codigo": COD})); poe(&m, "nome", "Do mestre"); poe(&b, "nome", "Bia"); (m, b)
}
fn fim(l: [Mutex<Mesa>; 2]) { for m in l { let p = trancar(&m).loja.pasta.clone(); drop(m); fs::remove_dir_all(p).unwrap(); } }

#[test]
fn cargo_vem_do_codigo() {
    let (m, b) = dois("cargo"); assert_eq!(trancar(&m).nuvem.mestre, "JKMNPQRSTUVW"); assert_eq!(trancar(&b).nuvem.mestre, "");
    let c = faz(&m, "mesaFicha", json!({})); assert!(chamar(&b, "mesaVisitar", &json!({"jogador": "m", "corpo": c})).is_err(), "jogador não abre a ficha de ninguém"); assert!(trancar(&b).visita.is_none());
    // voltar à mesma mesa só com o código dela não tira o cargo; e ele continua depois de reabrir
    assert_eq!(faz(&m, "mesaLigar", json!({"codigo": "ABCDEFGH"}))["mestre"], "JKMNPQRSTUVW"); let p = trancar(&m).loja.pasta.clone(); trancar(&m).salvar(); let n = Mesa::abrir(&p, false).unwrap(); assert_eq!(n.nuvem.mestre, "JKMNPQRSTUVW");
    faz(&m, "mesaLigar", json!({"codigo": "ZZZZEFGH"})); assert_eq!(trancar(&m).nuvem.mestre, ""); faz(&m, "mesaSair", json!({})); fim([m, b]);
}

/// na Mesa online o jogador não apaga habilidade; o mestre apaga a dele e a do jogador. Fora da mesa, cada um apaga a sua
#[test]
fn so_o_mestre_apaga_habilidade_na_mesa() {
    let (m, b) = dois("apaga"); let nova = |x: &Mutex<Mesa>, n: &str| { let k = faz(x, "anotarNovo", json!({"lista": "hab"}))["x"]["num"].as_u64().unwrap(); poe(x, &format!("habNome.{k}"), n); k }; let apaga = |x: &Mutex<Mesa>, k: u64| chamar(x, "anotarApagar", &json!({"lista": "hab", "num": k}));
    let (a, c) = (nova(&b, "Corte"), nova(&b, "Salto")); assert!(apaga(&b, a).unwrap_err().contains("só o mestre")); assert_eq!(trancar(&b).p().personalizadas.len(), 2); faz(&b, "anotarNovo", json!({"lista": "item"})); let i = trancar(&b).p().itens[0].num; faz(&b, "anotarApagar", json!({"lista": "item", "num": i}));
    let do_mestre = nova(&m, "Minha"); apaga(&m, do_mestre).unwrap(); chega(&m, &b); let k = trancar(&m).visita.as_ref().unwrap().mesa.p().personalizadas[0].num as u64; apaga(&m, k).unwrap(); manda(&m, &b);
    { let s = trancar(&b); let l = &s.p().personalizadas; assert_eq!(l.iter().map(|x| x.nome.as_str()).collect::<Vec<_>>(), ["Salto"]); } faz(&b, "mesaSair", json!({})); let _ = c; let k = trancar(&b).p().personalizadas[0].num as u64; apaga(&b, k).unwrap(); assert!(trancar(&b).p().personalizadas.is_empty()); fim([m, b]);
}

#[test]
fn mestre_muda_e_nada_se_perde() {
    let (m, b) = dois("muda"); for (n, d) in [("Poção", "cura"), ("Corda", "10 m")] { faz(&b, "anotarNovo", json!({"lista": "item"})); let k = trancar(&b).p().itens.last().unwrap().num; poe(&b, &format!("itemNome.{k}"), n); poe(&b, &format!("itemDescricao.{k}"), d); }
    poe(&b, "atri", "7"); poe(&b, "alvoVida", "90"); faz(&b, "nivelMais", json!({})); poe(&b, "pontosIniciais", "77"); poe(&m, "alvoVida", "300");
    let v = chega(&m, &b)["v"].clone(); assert_eq!(v["visita"]["nome"], "Bia"); assert_eq!(v["campos"]["nome"], "Bia"); assert_eq!(v["campos"]["alvoVida"], "300", "o alvo é o da mesa, não o da ficha"); assert_eq!(v["campos"]["pontosIniciais"], "77", "vale a tabela do jogador"); assert_eq!(v["nuvem"]["mestre"], "JKMNPQRSTUVW");
    assert_eq!(manda(&m, &b)["muda"], Value::Null, "abrir não muda nada"); let antes = trancar(&b).p().para_xml();
    // muda texto, número, escolha e item; o alvo do jogador e o número da ficha ficam
    poe(&m, "titulo", "A <Brava> & ç"); faz(&m, "passo", json!({"k": 2, "d": 1})); let classe = trancar(&m).r.classes[1].clone(); faz(&m, "escolher", json!({"campo": "classe", "valor": classe})); let k = trancar(&m).visita.as_ref().unwrap().mesa.p().itens[1].num; poe(&m, &format!("itemQtd.{k}"), "5"); let nums: Vec<usize> = trancar(&b).p().itens.iter().map(|x| x.num).collect();
    manda(&m, &b); { let s = trancar(&b); let p = s.p(); assert_eq!((p.titulo.as_str(), p.atributos[2], p.itens[1].quantidade, &p.classe, p.alvo_vida, p.atri), ("A <Brava> & ç", 6, 5, &classe, 90, 7.0)); assert_ne!(antes, p.para_xml()); assert_eq!(nums, p.itens.iter().map(|x| x.num).collect::<Vec<_>>(), "os campos dos itens continuam os mesmos"); }
    assert_eq!(chega(&m, &b), Value::Null, "a resposta igual não mexe na tela do mestre");
    // dano do mestre e do jogador ao mesmo tempo somam; campos diferentes não se apagam
    faz(&m, "ajuste", json!({"alvo": "vida", "n": -10})); faz(&b, "ajuste", json!({"alvo": "vida", "n": -7})); poe(&b, "idade", "20"); poe(&m, "altura", "1,70"); let x = chega(&m, &b); assert_eq!(x["muda"]["soma"]["VidaPerdida"], 10, "o que o mestre mudou sai primeiro: {x}"); faz(&b, "mesaMudar", x); chega(&m, &b);
    for s in [trancar(&b).p().clone(), trancar(&m).visita.as_ref().unwrap().mesa.p().clone()] { assert_eq!((s.vida_perdida, s.idade.as_str(), s.altura.as_str()), (17, "20", "1,70")); }
    // na ficha do jogador, o mestre alcança o estoque inteiro; o jogador, não
    let todos = nucleo::estoque::itens().len(); assert_eq!(chamar(&m, "estoque", &json!({})).unwrap().as_array().unwrap().len(), todos); assert!(chamar(&b, "estoque", &json!({})).unwrap().as_array().unwrap().len() < todos);
    // um item criado pelo mestre vai com a foto para a mochila do jogador, e o estoque continua só no aparelho do mestre
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="; let l = chamar(&m, "estoqueSalvar", &json!({"nome": "Coroa", "tag": "Mestre", "dados": png})).unwrap(); let meu = l.as_array().unwrap().last().unwrap().clone(); assert_eq!(chamar(&m, "estoqueImagem", &json!({"nome": meu["imagem"]})).unwrap(), png);
    faz(&m, "estoqueItem", json!({"i": meu["i"], "n": 2})); let x = manda(&m, &b); assert!(x["muda"]["por"]["Inventario"].as_str().unwrap().contains(meu["imagem"].as_str().unwrap())); assert_eq!(trancar(&b).p().itens.last().map(|x| (x.nome.clone(), x.quantidade)), Some(("Coroa".into(), 2))); assert!(trancar(&m).visita.as_ref().unwrap().mesa.loja.imagem(meu["imagem"].as_str().unwrap()).is_some()); assert!(!trancar(&b).loja.pasta.join("estoque.json").exists()); { let k = trancar(&m).visita.as_ref().unwrap().mesa.p().itens.last().unwrap().num; faz(&m, "anotarApagar", json!({"lista": "item", "num": k})); manda(&m, &b); }
    // o dinheiro que o mestre dá e o que o jogador gasta somam
    poe(&b, "dinheiro", "100"); chega(&m, &b); for _ in 0..5 { faz(&m, "dinheiroPasso", json!({"d": 1})); } faz(&b, "dinheiroPasso", json!({"d": -1})); let x = chega(&m, &b); faz(&b, "mesaMudar", x); chega(&m, &b); assert_eq!((trancar(&b).p().dinheiro, trancar(&m).visita.as_ref().unwrap().mesa.p().dinheiro), (104, 104));
    // apagar um item e esvaziar a lista também passa
    for _ in 0..2 { let k = trancar(&m).visita.as_ref().unwrap().mesa.p().itens[0].num; faz(&m, "anotarApagar", json!({"lista": "item", "num": k})); } manda(&m, &b); assert!(trancar(&b).p().itens.is_empty());
    // a rolagem feita pelo mestre conta no alvo da mesa
    let alvo = faz(&m, "mesaLigar", json!({"codigo": COD}))["alvo"].clone(); faz(&m, "mesaReceber", json!({"alvo": alvo})); poe(&m, "alvoVida", "250"); let x = faz(&m, "mesaPuxar", json!({})); assert_eq!(x["muda"]["vida"], -50); assert_eq!(x["jogador"]["nome"], "Do mestre");
    // o que é do aparelho do jogador não muda por aqui, e a ficha dele nunca vira do mestre
    for (n, a) in [("excluir", json!({})), ("novo", json!({})), ("nivelMais", json!({})), ("exportar", json!({})), ("escrever", json!({"campo": "pontosIniciais", "texto": "9", "fim": true}))] { assert!(chamar(&m, n, &a).is_err(), "{n}"); }
    faz(&m, "salvar", json!({})); { let s = trancar(&m); assert_eq!(s.lista.len(), 1); assert_eq!(s.p().nome, "Do mestre"); assert_eq!(fs::read_dir(s.loja.pasta.join("Personagens")).unwrap().filter(|f| f.as_ref().unwrap().path().extension().unwrap() == "xml").count(), 1); }
    let v = faz(&m, "mesaVisitaFechar", json!({}))["v"].clone(); assert_eq!(v["visita"], Value::Null); assert_eq!(v["campos"]["nome"], "Do mestre"); assert!(!trancar(&m).loja.pasta.join("Mesa online").exists()); fim([m, b]);
}

#[test]
fn imagens_e_pedidos_tortos() {
    use base64::{engine::general_purpose::STANDARD as B64, Engine}; let (m, b) = dois("img"); let im = |n: u8| B64.encode([vec![0x89, b'P', b'N', b'G'], vec![n; 5000]].concat());
    faz(&b, "guardarImagem", json!({"campo": "retrato", "dados": im(1)})); chega(&m, &b); let n = trancar(&b).p().retrato.clone(); assert_eq!(faz(&m, "imagem", json!({"nome": n})), Value::Null); let d = faz(&b, "mesaImagem", json!({"nome": n})); assert_eq!(d, im(1)); faz(&m, "mesaGuardarImagem", json!({"nome": n, "dados": d})); assert_eq!(faz(&m, "imagem", json!({"nome": n})), im(1));
    faz(&m, "guardarImagem", json!({"campo": "arma", "dados": im(2)})); let x = manda(&m, &b); assert!(x["muda"]["por"]["ArmaImagem"].is_string()); let n2 = trancar(&b).p().arma_imagem.clone(); faz(&b, "mesaGuardarImagem", json!({"nome": n2, "dados": im(2)})); assert_eq!(faz(&b, "imagem", json!({"nome": n2})), im(2));
    // não troca uma imagem que já existe, não sai da pasta e só entrega o que é da ficha aberta
    faz(&b, "mesaGuardarImagem", json!({"nome": n, "dados": im(9)})); assert_eq!(faz(&b, "imagem", json!({"nome": n})), im(1)); faz(&b, "mesaGuardarImagem", json!({"nome": "../fora.png", "dados": im(9)})); assert!(!trancar(&b).loja.pasta.join("fora.png").exists()); assert_eq!(faz(&b, "mesaImagem", json!({"nome": "../config.xml"})), Value::Null);
    let id = trancar(&b).p().id.clone(); let antes = trancar(&b).p().para_xml(); let torto = |por: Value| chamar(&b, "mesaMudar", &json!({"id": id, "muda": {"por": por}})).is_err();
    assert!(torto(json!({"Nome": "<Nome>x</Nome><Id>y</Id>"})) && torto(json!({"Nome": "<Titulo>x</Titulo>"})) && torto(json!({"Id": "<Id>y</Id>"})) && torto(json!({"AlvoVida": "<AlvoVida>1</AlvoVida>"})) && torto(json!({"Nome": "lixo <"})) && torto(json!({"Atri": "<Atri>abc</Atri>"})));
    assert_eq!(faz(&b, "mesaMudar", json!({"id": "outra", "muda": {"por": {"Nome": "<Nome>x</Nome>"}}})), Value::Null); faz(&b, "mesaMudar", json!({"id": id, "muda": {"soma": {"VidaPerdida": -99999, "Id": 5}}})); assert_eq!(trancar(&b).p().para_xml(), antes); fim([m, b]);
}

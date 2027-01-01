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
#[test]
fn passa_a_ficha_para_outro_aparelho() {
    use base64::{engine::general_purpose::STANDARD as B, Engine}; let (da, db) = (pasta("envia"), pasta("recebe")); let mut a = Mesa::abrir(&da, false).unwrap(); let png = [0x89, b'P', b'N', b'G', 9, 8, 7];
    faz(&mut a, "escrever", json!({"campo": "nome", "texto": "Kaya: \"a/b\" ç", "fim": true})); faz(&mut a, "escrever", json!({"campo": "atributo.2", "texto": "12", "fim": true})); faz(&mut a, "todos", json!({"v": 4})); faz(&mut a, "xp", json!({"n": 650}));
    for c in ["retrato", "arma", "set.3"] { faz(&mut a, "guardarImagem", json!({"campo": c, "dados": B.encode(png)})); }
    let env = faz(&mut a, "exportar", json!({})); assert_eq!(env["nome"], "Ficha Kaya a b ç.astralis"); let arq = env["dados"].clone();
    let mut b = Mesa::abrir(&db, true).unwrap(); let r = faz(&mut b, "receber", json!({"dados": arq})); assert_eq!(r["x"], json!({"ok": true, "avisos": []})); assert_eq!(r["v"]["nomes"].as_array().unwrap().len(), 2);
    let va = faz(&mut a, "estado", json!({}))["v"].clone(); for k in ["campos", "escolhas", "status", "vida", "nivel", "id"] { assert_eq!(va[k], r["v"][k], "{k}"); }
    for i in [&r["v"]["imagens"]["retrato"], &r["v"]["imagens"]["arma"], &r["v"]["set"]["pecas"][3]["imagem"]] { assert_eq!(b.api("imagem", &json!({"nome": i})).unwrap(), json!(B.encode(png))); }
    // já existe: pergunta, depois troca (a antiga vai para Excluidos) ou guarda as duas
    faz(&mut b, "escrever", json!({"campo": "nome", "texto": "Mudou", "fim": true})); assert_eq!(faz(&mut b, "receber", json!({"dados": arq}))["x"]["existe"], "Mudou"); assert_eq!(b.p().nome, "Mudou");
    let r = faz(&mut b, "receber", json!({"dados": arq, "modo": "trocar"})); assert_eq!((r["v"]["nomes"].as_array().unwrap().len(), b.p().nome.as_str()), (2, "Kaya: \"a/b\" ç")); assert!(fs::read_to_string(db.join("Excluidos").join(format!("{}.xml", b.p().id))).unwrap().contains("Mudou"));
    let r = faz(&mut b, "receber", json!({"dados": arq, "modo": "outra"})); assert_eq!(r["v"]["nomes"].as_array().unwrap().len(), 3); assert_ne!(r["v"]["id"], va["id"]); drop(b); assert_eq!(faz(&mut Mesa::abrir(&db, true).unwrap(), "estado", json!({}))["v"]["nomes"].as_array().unwrap().len(), 2); // a ficha vazia do começo, nunca mexida, não é guardada
    // tabela diferente avisa; arquivo errado é recusado sem mexer em nada
    let mut c = Mesa::abrir(&pasta("recebe2"), true).unwrap(); faz(&mut c, "escrever", json!({"campo": "nivelXp.3", "texto": "9000", "fim": true})); assert_eq!(faz(&mut c, "receber", json!({"dados": arq}))["x"]["avisos"].as_array().unwrap().len(), 1);
    let falso = |v: Value| json!({"dados": B.encode(v.to_string())}); let xml = "<Personagem><Id>../../x</Id><Retrato>../../../config.xml</Retrato></Personagem>";
    for x in [json!({"dados": "@@"}), json!({"dados": B.encode("oi")}), falso(json!({})), falso(json!({"astralis": "ficha", "formato": 2, "ficha": xml})), falso(json!({"astralis": "ficha", "formato": 1, "ficha": "<a/>"}))] { assert!(c.api("receber", &x).is_err(), "{x}"); }
    faz(&mut c, "receber", falso(json!({"astralis": "ficha", "formato": 1, "ficha": xml, "imagens": {"../../../config.xml": B.encode("nao e imagem")}}))); assert_eq!((c.p().id.len(), c.p().retrato.as_str()), (32, "")); let _ = (fs::remove_dir_all(da), fs::remove_dir_all(db), fs::remove_dir_all(pasta("recebe2")));
}

/// gravando ao fundo enquanto a pessoa mexe: a última mudança é a que fica, e o erro do disco chega na tela
#[test]
fn grava_ao_fundo_sem_perder_nada() {
    use std::sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex}; use std::time::Duration;
    let d = pasta("fundo"); let m = Arc::new(Mutex::new(Mesa::abrir(&d, false).unwrap())); let vai = Arc::new(AtomicBool::new(true));
    let g = { let (m, vai) = (m.clone(), vai.clone()); std::thread::spawn(move || while vai.load(Ordering::Relaxed) { std::thread::sleep(Duration::from_millis(5)); Mesa::salvar_se_mudou(&m); }) };
    for i in 0..400 { faz(&mut m.lock().unwrap(), "escrever", json!({"campo": "nome", "texto": format!("N{i}"), "fim": true})); std::thread::sleep(Duration::from_millis(4)); if i % 90 == 0 { assert!(m.lock().unwrap().salvar_pendente()); } }
    assert!(m.lock().unwrap().salvar_pendente()); assert_eq!(faz(&mut Mesa::abrir(&d, false).unwrap(), "estado", json!({}))["v"]["cab"]["nome"], "N399");
    // sem ninguém pedir, meio segundo depois também está no disco
    faz(&mut m.lock().unwrap(), "escrever", json!({"campo": "nome", "texto": "Sozinha", "fim": true})); std::thread::sleep(Duration::from_millis(1200)); assert_eq!(faz(&mut Mesa::abrir(&d, false).unwrap(), "estado", json!({}))["v"]["cab"]["nome"], "Sozinha");
    // disco com problema: o aviso aparece e o programa não diz que salvou
    fs::remove_dir_all(d.join("Personagens")).unwrap(); fs::write(d.join("Personagens"), "x").unwrap(); faz(&mut m.lock().unwrap(), "escrever", json!({"campo": "nome", "texto": "Falha", "fim": true})); std::thread::sleep(Duration::from_millis(1200));
    assert!(faz(&mut m.lock().unwrap(), "estado", json!({}))["v"]["erroSalvar"].is_string()); assert!(!m.lock().unwrap().salvar_pendente());
    fs::remove_file(d.join("Personagens")).unwrap(); fs::create_dir(d.join("Personagens")).unwrap(); assert!(m.lock().unwrap().salvar_pendente()); vai.store(false, Ordering::Relaxed); g.join().unwrap(); fs::remove_dir_all(d).unwrap();
}

/// habilidades: os dados que saíram, um por um, e a soma de cada rolagem do texto
#[test]
fn habilidades_mostram_a_conta() {
    let d = std::env::temp_dir().join(format!("astralis_habil_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let mut m = Mesa::abrir(&d, false).unwrap(); m.dado = nucleo::dado::Dado { rolar: Box::new(|f| f - 1) }; let mut com_dados = 0;
    for classe in m.r.classes.clone() { m.api("escolher", &json!({"campo": "classe", "valor": classe})).unwrap(); let n = m.r.habilidades.len();
        for i in 0..n { if m.r.habilidades[i].classe != classe { continue; } m.api("ajuste", &json!({"alvo": "energia", "n": 999})).unwrap(); let antes = m.energia(); let h = m.r.habilidades[i].clone(); let texto = nucleo::calc::efeito(&h.efeito, &m.s);
            let r = match m.api("habilidade", &json!({"i": i})) { Ok(r) => r, Err(e) => { assert!(e.contains("energia") && antes < h.custo, "{e}"); continue; } }; assert_eq!(antes - m.energia(), h.custo); let p = &r["x"]["placas"][0]; let g = r["x"]["linhas"][0]["grupos"].as_array().unwrap(); let conta = p["texto"].as_str().unwrap(); assert_eq!(p["titulo"], h.nome);
            if g.is_empty() { assert_eq!(conta, "Sem dados para rolar."); continue; } com_dados += 1; assert_eq!(conta.lines().count(), g.len());
            for (g, l) in g.iter().zip(conta.lines()) { let termo = g["nome"].as_str().unwrap(); assert!(texto.contains(termo), "{termo}"); let dados: i64 = g["pecas"].as_array().unwrap().iter().map(|x| x["valor"].as_i64().unwrap()).sum(); let fixo: i64 = termo.split(" + ").nth(1).map_or(0, |x| x.parse().unwrap()); assert!(l.ends_with(&format!("= {}", dados + fixo)), "{l}"); if g_unico(&r) { assert_eq!(p["dano"], (dados + fixo).to_string()); } }
        } }
    assert!(com_dados >= 8, "{com_dados}"); drop(m); let _ = std::fs::remove_dir_all(d);
}
fn g_unico(r: &Value) -> bool { r["x"]["linhas"][0]["grupos"].as_array().unwrap().len() == 1 }

/// estoque: a mochila recebe uma cópia, e na mesa online só o mestre alcança os itens com a tag Mestre
#[test]
fn estoque_de_itens() {
    let d = pasta("estoque"); let mut m = Mesa::abrir(&d, false).unwrap(); let l = nucleo::estoque::itens(); assert!(l.len() >= 15 && l.iter().any(|x| x.do_mestre) && l.iter().any(|x| !x.do_mestre)); for x in &l { assert!(nucleo::estoque::desenho(x.desenho).is_some_and(|b| b.starts_with(&[0x89, b'P', b'N', b'G'])), "{} sem desenho", x.nome); }
    let ver = |m: &mut Mesa| m.api("estoque", &json!({})).unwrap().as_array().unwrap().clone(); let pega = |m: &mut Mesa, i: usize, n: i64| m.api("estoqueItem", &json!({"i": i, "n": n})); let (comum, segredo) = (l.iter().position(|x| !x.do_mestre).unwrap(), l.iter().position(|x| x.do_mestre).unwrap());
    let comuns = l.iter().filter(|x| !x.do_mestre).count();
    // fora da mesa ninguém é mestre
    let limpa = m.p().para_xml(); assert_eq!(ver(&mut m).len(), comuns); assert!(pega(&mut m, segredo, 1).is_err()); m.nuvem.mestre = "JKMNPQRSTUVW".into(); assert_eq!(ver(&mut m).len(), l.len()); assert_eq!(limpa, m.p().para_xml(), "olhar o estoque não grava nada");
    pega(&mut m, comum, 2).unwrap(); pega(&mut m, comum, 3).unwrap(); pega(&mut m, segredo, 1).unwrap(); assert_eq!(m.p().itens.iter().map(|x| x.quantidade).collect::<Vec<_>>(), [5, 1]); let foto = m.p().itens[0].imagem.clone(); assert!(m.loja.imagem(&foto).is_some());
    // remover do estoque: some da lista, volta quando quiser, fica guardado e não mexe na ficha
    let antes = m.p().para_xml(); let fora = |v: &Value| v.as_array().unwrap().iter().filter(|x| x["removido"] == true).count(); let v = m.api("estoqueTirar", &json!({"i": comum, "tira": true})).unwrap(); assert_eq!((fora(&v), &v[comum]["removido"]), (1, &json!(true))); m.api("estoqueTirar", &json!({"i": comum, "tira": true})).unwrap(); m.api("estoqueTirar", &json!({"i": segredo, "tira": true})).unwrap(); assert!(m.api("estoqueTirar", &json!({"i": 999})).is_err()); assert_eq!(antes, m.p().para_xml());
    { let mut o = Mesa::abrir(&d, false).unwrap(); assert_eq!(fora(&o.api("estoque", &json!({})).unwrap()), 1, "guardado ao reabrir"); assert!(o.api("estoqueTirar", &json!({"i": segredo})).is_err()); } for i in [comum, segredo] { m.api("estoqueTirar", &json!({"i": i, "tira": false})).unwrap(); } assert_eq!(fora(&m.api("estoque", &json!({})).unwrap()), 0); 
    // itens criados: guardar, editar, copiar para a mochila, remover, apagar
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="; let ultimo = |v: Value| v.as_array().unwrap().last().unwrap().clone(); assert!(m.api("estoqueSalvar", &json!({"nome": "  "})).is_err()); assert!(m.api("estoqueSalvar", &json!({"nome": "X", "dados": "b2k="})).is_err());
    let x = ultimo(m.api("estoqueSalvar", &json!({"nome": " Bomba ", "descricao": "2d6 <área>", "tag": "Player", "dados": png})).unwrap()); assert_eq!((&x["nome"], &x["categoria"], &x["tag"], &x["meu"]), (&json!("Bomba"), &json!("Outros"), &json!("Player"), &json!(true))); let i = x["i"].as_i64().unwrap() as usize; let na_mochila = m.p().itens.len();
    pega(&mut m, i, 2).unwrap(); let y = ultimo(m.api("estoqueSalvar", &json!({"i": i, "nome": "Bomba grande", "categoria": "Armas", "tag": "Mestre"})).unwrap()); assert_eq!((&y["nome"], &y["imagem"], &y["tag"]), (&json!("Bomba grande"), &x["imagem"], &json!("Mestre"))); assert_eq!((m.p().itens[na_mochila].nome.as_str(), m.p().itens[na_mochila].quantidade), ("Bomba", 2), "a mochila não muda");
    // quem não é mestre não vê, não pega, não edita e não cria os de Mestre
    let chave = std::mem::take(&mut m.nuvem.mestre); assert_eq!(ver(&mut m).len(), comuns); assert!(pega(&mut m, i, 1).is_err()); for (c, a) in [("estoqueSalvar", json!({"i": i, "nome": "Z", "tag": "Player"})), ("estoqueSalvar", json!({"nome": "Z", "tag": "Mestre"})), ("estoqueApagar", json!({"i": i})), ("estoqueApagar", json!({"i": comum}))] { assert!(m.api(c, &a).is_err(), "{c}"); } assert!(m.api("estoqueImagem", &json!({"nome": x["imagem"]})).unwrap().is_null()); m.nuvem.mestre = chave;
    assert_eq!(ultimo(m.api("estoqueTirar", &json!({"i": i})).unwrap())["removido"], true); fs::write(d.join("estoque.json"), "quebrado").unwrap(); assert_eq!(ver(&mut m).len(), l.len() + 1, "vale a cópia anterior"); m.api("estoqueTirar", &json!({"i": i, "tira": false})).unwrap(); m.api("estoqueApagar", &json!({"i": i})).unwrap(); assert_eq!(ver(&mut m).len(), l.len()); { let k = m.p().itens.last().unwrap().num; faz(&mut m, "anotarApagar", json!({"lista": "item", "num": k})); }
    // mudou a cópia: a próxima vai para outro slot, e o estoque continua igual
    let k = m.p().itens[0].num; faz(&mut m, "escrever", json!({"campo": format!("itemNome.{k}"), "texto": "Minha", "fim": true})); pega(&mut m, comum, 1).unwrap(); assert_eq!(m.p().itens.len(), 3); assert_eq!(ver(&mut m)[comum]["nome"], l[comum].nome);
    for (i, n) in [(comum, 0), (comum, -1), (comum, 1_000_000), (999, 1)] { assert!(pega(&mut m, i, n).is_err()); }
    // jogador na mesa online: não vê nem consegue pegar os do mestre, e os comuns continuam
    m.nuvem.sala = "ABCDEFGH".into(); m.nuvem.mestre.clear(); assert!(!m.ve_do_mestre()); let v = ver(&mut m); assert!(v.iter().all(|x| x["tag"] == "Player") && v.len() == comuns); assert!(pega(&mut m, segredo, 1).is_err()); pega(&mut m, comum, 1).unwrap();
    m.nuvem.mestre = "JKMNPQRSTUVW".into(); assert_eq!(ver(&mut m).len(), l.len()); pega(&mut m, segredo, 1).unwrap(); fs::remove_dir_all(d).unwrap();
}

/// habilidades personalizadas e inventário: guardar, reabrir, apagar só o certo e ir junto quando a ficha é enviada
#[test]
fn habilidades_personalizadas_e_inventario() {
    let d = pasta("anotados"); let mut m = Mesa::abrir(&d, false).unwrap(); let novo = |m: &mut Mesa, l: &str| faz(m, "anotarNovo", json!({"lista": l}))["x"]["num"].as_i64().unwrap(); let poe = |m: &mut Mesa, c: String, t: &str| faz(m, "escrever", json!({"campo": c, "texto": t, "fim": true}))["x"]["ok"].as_bool().unwrap();
    let (a, b, c) = (novo(&mut m, "hab"), novo(&mut m, "hab"), novo(&mut m, "hab")); for (k, t) in [(a, "Corte <&> Lunar"), (b, "Some"), (c, "Fica")] { assert!(poe(&mut m, format!("habNome.{k}"), t)); } assert!(poe(&mut m, format!("habDescricao.{a}"), "linha 1\nlinha \"2\" ✨"));
    let (x, y) = (novo(&mut m, "item"), novo(&mut m, "item")); assert!(poe(&mut m, format!("itemNome.{x}"), "Poção")); assert!(poe(&mut m, format!("itemQtd.{x}"), "12")); assert!(!poe(&mut m, format!("itemQtd.{x}"), "-1")); assert!(!poe(&mut m, format!("itemQtd.{x}"), "abc")); faz(&mut m, "itemPasso", json!({"num": x, "d": 1})); for _ in 0..3 { faz(&mut m, "itemPasso", json!({"num": y, "d": -1})); }
    // dinheiro: teclado, + e −, sem passar de 0; foto: só no item certo
    assert_eq!(m.p().dinheiro, 0); assert!(!m.p().para_xml().contains("Dinheiro")); faz(&mut m, "dinheiroPasso", json!({"d": -1})); assert_eq!(m.p().dinheiro, 0); for (t, vale) in [("1.250", true), ("-5", false), ("abc", false), ("1000000000", false), ("2,5", false)] { assert_eq!(poe(&mut m, "dinheiro".into(), t), vale, "{t}"); } faz(&mut m, "dinheiroPasso", json!({"d": 1}));
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="; faz(&mut m, "guardarImagem", json!({"campo": format!("item.{x}"), "dados": png})); faz(&mut m, "guardarImagem", json!({"campo": format!("item.{y}"), "dados": png})); faz(&mut m, "tirarImagem", json!({"campo": format!("item.{y}")})); assert!(m.api("guardarImagem", &json!({"campo": "item.999999", "dados": png})).is_err());
    faz(&mut m, "anotarApagar", json!({"lista": "hab", "num": b})); assert!(m.api("escrever", &json!({"campo": format!("habNome.{b}"), "texto": "fantasma", "fim": true})).is_err()); assert!(m.api("anotarNovo", &json!({"lista": "outra"})).is_err());
    let confere = |m: &mut Mesa| { let p = m.p(); assert_eq!(p.personalizadas.iter().map(|h| h.nome.as_str()).collect::<Vec<_>>(), ["Corte <&> Lunar", "Fica"]); assert_eq!(p.personalizadas[0].descricao, "linha 1\nlinha \"2\" ✨"); assert_eq!(p.itens.iter().map(|i| (i.nome.as_str(), i.quantidade)).collect::<Vec<_>>(), [("Poção", 13), ("", 0)]); assert_eq!(p.dinheiro, 1251); assert!(p.itens[1].imagem.is_empty()); let foto = p.itens[0].imagem.clone(); assert!(m.loja.imagem(&foto).is_some(), "a foto vai junto"); let v = faz(m, "estado", json!({}))["v"].clone(); assert_eq!((&v["campos"]["dinheiro"], &v["itensTotal"], &v["itensFoto"]), (&json!("1.251"), &json!("13"), &json!([foto, ""]))); };
    confere(&mut m); assert!(m.salvar()); let enviada = faz(&mut m, "exportar", json!({}))["dados"].clone(); drop(m); let mut m = Mesa::abrir(&d, false).unwrap(); confere(&mut m); fs::remove_dir_all(d).unwrap();
    let d = pasta("anotados2"); let mut m = Mesa::abrir(&d, true).unwrap(); faz(&mut m, "receber", json!({"dados": enviada})); confere(&mut m); let v = faz(&mut m, "estado", json!({})); let n = v["v"]["itens"][0].as_i64().unwrap(); assert_eq!(v["v"]["campos"][format!("itemNome.{n}")], "Poção"); fs::remove_dir_all(d).unwrap();
}

/// a aba Informações adicionais traz tudo o que as regras têm, sem item vazio
#[test]
fn informacoes_adicionais() {
    let d = pasta("info"); let mut m = Mesa::abrir(&d, false).unwrap(); let v = m.api("informacoes", &json!({})).unwrap(); let l = v.as_array().unwrap(); let q = |i: usize| l[i]["itens"].as_array().unwrap().clone();
    assert_eq!(l.iter().map(|x| x["nome"].as_str().unwrap()).collect::<Vec<_>>(), ["Visões", "Armas", "Caminhos", "Reações"]); assert_eq!((q(0).len(), q(1).len(), q(2).len(), q(3).len()), (9, 7, 6, 45)); for (x, y) in q(3).iter().zip(&m.r.reacoes) { assert_eq!((&x["nome"], &x["tags"][0][0], &x["tags"][1][0], &x["linhas"][1][1]), (&json!(y.nome), &json!(y.e1), &json!(y.e2), &json!(y.efeito))); assert!(x["tags"][0][1].as_str().unwrap().starts_with('#')); } assert!(m.r.achar("Dendro", "Cryo").unwrap().efeito.ends_with("recebe -20% de Velocidade.")); for x in (0..4).flat_map(q) { assert!(!x["nome"].as_str().unwrap().is_empty() && !x["linhas"].as_array().unwrap().is_empty(), "{x}"); for p in x["linhas"].as_array().unwrap() { assert!(p[0].as_str().is_some_and(|t| !t.is_empty()) && p[1].as_str().is_some_and(|t| !t.is_empty()), "{p}"); } }
    assert_eq!(q(2).iter().map(|x| x["linhas"].as_array().unwrap().iter().filter(|p| p[0] != "Bônus").count()).sum::<usize>(), m.r.habilidades.len()); for x in q(0) { assert_eq!(x["linhas"][1][1].as_str().unwrap().lines().count(), 9, "{x}"); } fs::remove_dir_all(d).unwrap();
}

/// sem o campo Dado, rolam os dados escritos na descrição e no efeito, cada um com a sua soma
#[test]
fn habilidade_rola_os_dados_do_texto() {
    let d = pasta("dadotexto"); let mut m = Mesa::abrir(&d, false).unwrap(); let k = faz(&mut m, "anotarNovo", json!({"lista": "hab"}))["x"]["num"].clone(); m.dado.rolar = Box::new(|_| 3); let rola = |m: &mut Mesa| faz(m, "habRolar", json!({"num": k}))["x"]["placas"][0].clone(); let mostra = |m: &mut Mesa| faz(m, "estado", json!({}))["v"]["personalizadasEfeito"][0]["rola"].clone();
    let poe = |m: &mut Mesa, c: &str, t: &str| { faz(m, "escrever", json!({"campo": format!("{c}.{k}"), "texto": t, "fim": true})); }; poe(&mut m, "habDescricao", "Sem dados, 999999d6 não vale"); assert_eq!(mostra(&mut m), ""); assert!(m.api("habRolar", &json!({"num": k})).is_err());
    poe(&mut m, "habDescricao", "Causa 2d6 + 1 de dano"); assert_eq!(mostra(&mut m), "2d6 + 1"); assert_eq!(rola(&mut m)["dano"], "7"); poe(&mut m, "habEfeito", "cura 1d4"); let x = rola(&mut m); assert_eq!((&x["dano"], x["texto"].as_str().unwrap().lines().count()), (&json!(""), 2)); assert_eq!(mostra(&mut m), "2d6 + 1, 1d4");
    let u = faz(&mut m, "habUsar", json!({"num": k}))["x"].clone(); assert_eq!(u["linhas"][0]["grupos"].as_array().unwrap().len(), 2); assert!(m.p().personalizadas[0].efeito_ativo); poe(&mut m, "habDado", "1d20"); assert_eq!(mostra(&mut m), "1d20"); assert_eq!(rola(&mut m)["dano"], "3"); fs::remove_dir_all(d).unwrap();
}

/// o que a habilidade única causa: rolar o dado e ligar o efeito temporário, com bônus no Status
#[test]
fn habilidade_causa_dado_e_efeito() {
    let d = pasta("causa"); let mut m = Mesa::abrir(&d, false).unwrap(); let antigo = { faz(&mut m, "anotarNovo", json!({"lista": "hab"})); m.p().para_xml() }; for t in ["<Dado>", "Efeito"] { assert!(!antigo.contains(&format!("<{}", t.trim_start_matches('<'))) || t == "Efeito" && !antigo.contains("<Efeito>"), "{t}"); }
    let k = m.p().personalizadas[0].num; let poe = |m: &mut Mesa, c: &str, t: &str| faz(m, "escrever", json!({"campo": format!("{c}.{k}"), "texto": t, "fim": true}))["x"]["ok"].as_bool().unwrap(); let status = |m: &mut Mesa| { let v = faz(m, "estado", json!({}))["v"].clone(); (v["status"].clone(), v["memo"]["status"].clone()) };
    assert!(m.api("habRolar", &json!({"num": k})).is_err()); assert!(m.api("habAtivar", &json!({"num": k, "liga": true})).is_err(), "nada para ativar");
    assert!(!poe(&mut m, "habDado", "2x6")); assert!(m.p().personalizadas[0].dado.is_empty()); assert!(poe(&mut m, "habDado", "2d6 + 3")); assert!(poe(&mut m, "habNome", "Corte")); m.dado.rolar = Box::new(|_| 4);
    let x = faz(&mut m, "habRolar", json!({"num": k}))["x"].clone(); assert_eq!((&x["placas"][0]["titulo"], &x["placas"][0]["dano"], x["linhas"][0]["grupos"][0]["pecas"].as_array().unwrap().len()), (&json!("Corte"), &json!("11"), 2)); assert_eq!(m.log[0].titulo, "Corte");
    // o bônus só entra com o efeito ativo, não passa para o Memosprite e sai inteiro
    let antes = status(&mut m); assert!(poe(&mut m, "habEfeito", "alvo <lento>")); faz(&mut m, "habStatus", json!({"num": k, "valor": "Ataque"})); assert!(poe(&mut m, "habValor", "10")); assert_eq!(status(&mut m), antes); faz(&mut m, "escrever", json!({"campo": "bonusAtaque", "texto": "2", "fim": true})); let ataque = nucleo::calc::bonus(m.p())[0];
    faz(&mut m, "habAtivar", json!({"num": k, "liga": true})); assert_eq!(nucleo::calc::bonus(m.p())[0] - ataque, 10.0); let agora = status(&mut m); assert_ne!(agora.0, antes.0); assert_eq!(agora.1, antes.1); let v = faz(&mut m, "estado", json!({}))["v"].clone(); assert_eq!((&v["efeitosProprios"][0]["texto"], &v["efeitosProprios"][0]["dado"]), (&json!("+10 de Ataque   •   alvo <lento>"), &json!("2d6 + 3")));
    assert_eq!(v["personalizadasEfeito"][0]["texto"], v["efeitosProprios"][0]["texto"]);
    // sem efeito nenhum, só com nome e descrição, também ativa e aparece
    faz(&mut m, "anotarNovo", json!({"lista": "hab"})); let s = m.p().personalizadas[1].num; assert!(m.api("habAtivar", &json!({"num": s, "liga": true})).is_err()); faz(&mut m, "escrever", json!({"campo": format!("habDescricao.{s}"), "texto": "Voa", "fim": true})); faz(&mut m, "habAtivar", json!({"num": s, "liga": true})); let v = faz(&mut m, "estado", json!({}))["v"].clone(); assert_eq!((&v["efeitosProprios"][1]["descricao"], &v["efeitosProprios"][1]["texto"]), (&json!("Voa"), &json!(""))); faz(&mut m, "anotarApagar", json!({"lista": "hab", "num": s}));
    assert!(m.salvar()); let mut o = Mesa::abrir(&d, false).unwrap(); let h = &o.p().personalizadas[0]; assert_eq!((h.dado.as_str(), h.efeito.as_str(), h.efeito_status.as_str(), h.efeito_valor, h.efeito_ativo), ("2d6 + 3", "alvo <lento>", "Ataque", 10.0, true)); assert_eq!(status(&mut o), agora); drop(o);
    // de número para porcentagem o valor recomeça; o fim do combate encerra
    faz(&mut m, "habStatus", json!({"num": k, "valor": "Crítico"})); assert_eq!(m.p().personalizadas[0].efeito_valor, 0.0); assert!(poe(&mut m, "habValor", "15")); assert!((nucleo::calc::bonus(m.p())[2] - 0.25).abs() < 1e-9); assert!(m.api("habStatus", &json!({"num": k, "valor": "Vida"})).is_err());
    faz(&mut m, "fimCombate", json!({})); assert!(!m.p().personalizadas[0].efeito_ativo); assert!((nucleo::calc::bonus(m.p())[2] - 0.1).abs() < 1e-9); faz(&mut m, "habAtivar", json!({"num": k, "liga": true})); faz(&mut m, "anotarApagar", json!({"lista": "hab", "num": k})); assert!((nucleo::calc::bonus(m.p())[2] - 0.1).abs() < 1e-9); fs::remove_dir_all(d).unwrap();
}

/// tirar XP nunca passa de 0 e volta no máximo um nível por vez
#[test]
fn xp_volta_um_nivel() {
    let d = pasta("xp"); let mut m = Mesa::abrir(&d, false).unwrap(); let x = |m: &mut Mesa, n: i64| { faz(m, "xp", json!({"n": n})); (m.p().xp, m.s.nivel) };
    assert_eq!(x(&mut m, -10_000_000), (0, 1)); assert_eq!(x(&mut m, 30), (30, 1)); assert_eq!(x(&mut m, -31), (0, 1));
    for l in m.cfg.niveis.clone() { let falta = l.xp - m.p().xp; if falta > 0 { x(&mut m, falta as i64); } assert_eq!((m.p().xp, m.s.nivel), (l.xp, l.nivel)); assert_eq!(x(&mut m, 5), (l.xp + 5, l.nivel)); assert_eq!(x(&mut m, -2), (l.xp + 3, l.nivel), "dentro do nível tira normal"); assert_eq!(x(&mut m, -3), (l.xp, l.nivel));
        if l.nivel > 1 { let de = m.cfg.niveis.iter().find(|y| y.nivel == l.nivel - 1).unwrap().xp; assert_eq!(x(&mut m, -1), (l.xp - 1, l.nivel - 1), "abaixo do começo volta um nível"); assert!(m.log.iter().any(|r| r.titulo == format!("Voltou para o nível {}", l.nivel - 1))); x(&mut m, 1); assert_eq!(x(&mut m, -9_999_999), (de, l.nivel - 1), "só um nível por vez"); x(&mut m, (l.xp - de) as i64); } }
    // o exemplo pedido: nível 3 com 300, tirar 400 volta para o nível 2; de novo, para o nível 1
    let tudo = m.p().xp; for _ in 0..19 { x(&mut m, -9_999_999); } assert!(tudo > 0); assert_eq!((m.p().xp, m.s.nivel), (0, 1)); assert_eq!(x(&mut m, 300), (300, 3)); assert_eq!(x(&mut m, -400), (100, 2)); assert_eq!(x(&mut m, -400), (0, 1)); assert_eq!(x(&mut m, -400), (0, 1));
    // a tabela fora de ordem não trava
    x(&mut m, 19_000); m.cfg.niveis[2].xp = 50; for _ in 0..25 { x(&mut m, -9_999_999); } assert_eq!((m.p().xp, m.s.nivel), (0, 1));
    assert!(m.salvar()); drop(m); fs::remove_dir_all(d).unwrap();
}

/// baixa de verdade o app publicado, como o celular faz. Precisa de internet: cargo test --test uso -- --ignored
#[test] #[ignore]
fn baixa_o_app_publicado() {
    let d = pasta("app"); let arq = d.join("atualizar").join("AstralisNexus.apk"); for _ in 0..2 { nucleo::atualizacao::baixar_app(&arq).unwrap(); } assert_eq!(nucleo::atualizacao::CHEGOU.load(std::sync::atomic::Ordering::Relaxed), 100);
    assert_eq!(fs::read_dir(arq.parent().unwrap()).unwrap().count(), 1); println!("{}", arq.display()); if let Ok(x) = std::env::var("COPIA") { fs::copy(&arq, x).unwrap(); } let _ = fs::remove_dir_all(d);
}

/// EXP de habilidades: gastar, devolver, subir de nível, guardar, trocar de classe e apagar a habilidade
#[test]
fn exp_de_habilidades() {
    let d = pasta("exphab"); let mut m = Mesa::abrir(&d, false).unwrap(); let gasta = |m: &mut Mesa, l: &str, k: i64, n: i64| m.api("investir", &json!({"lista": l, "k": k, "n": n})).map(|_| ()); let (xp, nivel) = (m.p().xp, m.s.nivel);
    let i = m.r.habilidades.iter().position(|h| h.classe == m.p().classe).unwrap() as i64; let outra = m.r.habilidades.iter().position(|h| h.classe != m.p().classe).unwrap() as i64; let k = faz(&mut m, "anotarNovo", json!({"lista": "hab"}))["x"]["num"].as_i64().unwrap(); faz(&mut m, "escrever", json!({"campo": format!("habNome.{k}"), "texto": "Corte", "fim": true}));
    assert!(gasta(&mut m, "classe", i, 1).is_err()); faz(&mut m, "expHab", json!({"n": 1500})); assert!(gasta(&mut m, "classe", i, 1501).unwrap_err().contains("Faltam 1 ")); assert!(m.api("expHab", &json!({"n": 0})).is_err());
    for (l, k, n) in [("classe", outra, 1), ("classe", -1, 1), ("classe", 999, 1), ("hab", 999_999, 1), ("x", k, 1), ("hab", k, 0), ("hab", k, -1), ("hab", k, i64::MIN + 1), ("hab", k, i64::MAX)] { assert!(gasta(&mut m, l, k, n).is_err(), "{l} {k} {n}"); } assert_eq!(m.p().exp_hab, 1500);
    gasta(&mut m, "classe", i, 499).unwrap(); let v = faz(&mut m, "estado", json!({})); assert_eq!(v["v"]["habilidades"][0]["exp"], json!({"nivel": 0, "tem": 499, "de": 500, "total": 499})); gasta(&mut m, "classe", i, 121).unwrap(); gasta(&mut m, "hab", k, 700).unwrap(); gasta(&mut m, "hab", k, -100).unwrap(); assert!(gasta(&mut m, "hab", k, -601).unwrap_err().contains("Só há 600"));
    let confere = |m: &mut Mesa| { let v = faz(m, "estado", json!({}))["v"].clone(); assert_eq!((v["expHab"].clone(), v["habilidades"][0]["exp"]["nivel"].clone(), v["habilidades"][0]["exp"]["tem"].clone(), v["personalizadasExp"][0].clone()), (json!(280), json!(1), json!(120), json!({"nivel": 1, "tem": 100, "de": 500, "total": 600}))); };
    confere(&mut m); assert_eq!((m.p().xp, m.s.nivel), (xp, nivel)); assert!(m.salvar()); let enviada = faz(&mut m, "exportar", json!({}))["dados"].clone(); drop(m); let mut m = Mesa::abrir(&d, false).unwrap(); confere(&mut m); faz(&mut m, "receber", json!({"dados": enviada})); confere(&mut m);
    // trocar de classe não perde o que já foi gasto; apagar a habilidade devolve o EXP; tirar nunca passa de 0
    let c = m.p().classe.clone(); let o = m.r.classes.iter().find(|x| **x != c).unwrap().clone(); faz(&mut m, "escolher", json!({"campo": "classe", "valor": o})); assert!(m.r.habilidades.iter().filter(|h| h.classe == o).all(|h| m.exp_da_classe(h) == 0)); faz(&mut m, "escolher", json!({"campo": "classe", "valor": c})); confere(&mut m);
    let k = m.p().personalizadas[0].num; faz(&mut m, "anotarApagar", json!({"lista": "hab", "num": k})); assert_eq!(m.p().exp_hab, 880); faz(&mut m, "expHab", json!({"n": -5000})); assert_eq!(m.p().exp_hab, 0); fs::remove_dir_all(d).unwrap();
}

/// a habilidade personalizada aplica no alvo os efeitos escolhidos, com as mesmas regras das reações
#[test]
fn habilidade_aplica_efeitos_no_alvo() {
    let d = pasta("aplica"); let mut m = Mesa::abrir(&d, false).unwrap(); faz(&mut m, "fimCombate", json!({})); faz(&mut m, "anotarNovo", json!({"lista": "hab"})); let k = m.p().personalizadas.last().unwrap().num; assert!(!m.p().para_xml().contains("<Aplica>"));
    // todos os da lista existem nas regras, têm descrição e entram no alvo
    for (n, q) in nucleo::turnos::DA_HABILIDADE { faz(&mut m, "habAplica", json!({"num": k, "nome": n, "turnos": q})); } let v = faz(&mut m, "estado", json!({}))["v"].clone(); let l = v["personalizadasEfeito"].as_array().unwrap().last().unwrap()["aplica"].as_array().unwrap().clone(); assert_eq!(l.len(), 13); for x in &l { let t = x["texto"].as_str().unwrap(); if x["nome"] == "Atraso" { assert_eq!(t, "", "o Atraso não tem regra"); } else { assert!(t.len() > 10, "{x}"); } }
    let x = faz(&mut m, "habUsar", json!({"num": k}))["x"].clone(); assert_eq!(x["notas"].as_array().unwrap().len(), 13); assert_eq!(m.p().alvo_efeitos.len(), 13); assert!(!m.p().personalizadas.last().unwrap().efeito_ativo);
    let c = |m: &Mesa, n: &str| m.p().alvo_efeitos.iter().find(|c| c.nome == n).unwrap_or_else(|| panic!("{n}")).clone(); let q = c(&m, "Queimadura"); assert_eq!((q.dados.as_str(), q.turnos, q.fixo), ("1d6", 3, nucleo::calc::arred(m.s.maestria * 0.5))); assert_eq!(c(&m, "Congelamento").quebra, "2d6"); assert_eq!(c(&m, "Carregado").guardado, 1); assert!(m.p().alvo_defesa - m.defesa_alvo() >= 25 * m.s.nivel);
    // usar de novo renova, não duplica; as marcas somam
    faz(&mut m, "habUsar", json!({"num": k})); assert_eq!(m.p().alvo_efeitos.len(), 13); assert_eq!(c(&m, "Carregado").guardado, 2);
    // salva, abre e conta os turnos; os limites e os nomes são conferidos
    assert!(m.api("habAplica", &json!({"num": k, "nome": "Nada", "turnos": 1})).is_err()); faz(&mut m, "habAplica", json!({"num": k, "nome": "Carregado", "turnos": 50})); assert_eq!(m.p().personalizadas.last().unwrap().aplica.iter().find(|x| x.0 == "Carregado").unwrap().1, 6); let antes = m.p().personalizadas.last().unwrap().aplica.clone();
    assert!(m.salvar()); let mut o = Mesa::abrir(&d, false).unwrap(); assert_eq!(o.p().personalizadas.last().unwrap().aplica, antes); assert_eq!(o.p().alvo_efeitos, m.p().alvo_efeitos); let r = faz(&mut o, "passarTurno", json!({})); let at = r["x"]["placas"].as_array().unwrap().iter().find(|x| x["titulo"] == "Atraso: fim do turno").unwrap(); assert_eq!((&at["texto"], &at["dano"]), (&json!("O efeito acabou."), &json!(""))); assert!(!o.p().alvo_efeitos.iter().any(|c| c.nome == "Atraso" || c.nome == "Enraizado")); assert_eq!(c(&o, "Queimadura").turnos, 2); drop(o);
    for (n, _) in nucleo::turnos::DA_HABILIDADE { faz(&mut m, "habAplica", json!({"num": k, "nome": n, "turnos": 0})); } assert!(m.p().personalizadas.last().unwrap().aplica.is_empty()); assert!(m.api("habUsar", &json!({"num": k})).is_err()); fs::remove_dir_all(d).unwrap();
}

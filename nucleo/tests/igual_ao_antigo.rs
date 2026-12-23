//! Compara com o programa antigo em C#. Só roda quando ASTRALIS_COMPARA aponta para a pasta gerada por ele.
use nucleo::{dado::Dado, regras::Regras, Mesa};
use serde_json::{json, Value};

fn status(v: &Value) -> String { v.as_array().unwrap().iter().filter(|x| x["nome"] != "Vida").map(|x| x["valor"].as_str().unwrap().to_string()).collect::<Vec<_>>().join(";") }

#[test]
fn igual_ao_programa_antigo() {
    let Ok(pasta) = std::env::var("ASTRALIS_COMPARA") else { return };
    let esperado = std::fs::read_to_string(format!("{pasta}/esperado.tsv")).unwrap(); let mut m = Mesa::abrir(pasta.as_ref(), false).unwrap(); let (mut contas, mut erros) = (0, Vec::new());
    for (i, l) in esperado.lines().enumerate() {
        let c: Vec<&str> = l.split('\t').collect(); let v = m.api("trocar", &json!({"i": i})).unwrap()["v"].clone(); assert_eq!(v["id"], c[0]);
        let mut confere = |nome: &str, a: String, b: &str| { contas += 1; if a != b { erros.push(format!("ficha {i}, {nome}:\n  rust {a}\n  c#   {b}")); } };
        confere("máximos", format!("{};{};{}", v["vida"][1], v["energia"][1], v["memo"]["vida"][1]), c[1]); confere("status", status(&v["status"]), c[2]); confere("memosprite", status(&v["memo"]["status"]), c[3]);
        confere("rolagem", v["rolagem"].as_str().unwrap().replace("Rolagem: ", ""), c[4]); confere("rolagem do memo", v["memo"]["rolagem"].as_str().unwrap().replace("Rolagem: ", ""), c[5]); confere("pontos", v["pontos"]["n"].to_string(), c[6]);
        confere("modificador", v["atributos"].as_array().unwrap().iter().map(|a| a["mod"].as_str().unwrap().replace('+', "")).collect::<Vec<_>>().join(";"), c[7]);
        confere("habilidades", v["habilidades"].as_array().unwrap().iter().map(|h| h["efeito"].as_str().unwrap().to_string()).collect::<Vec<_>>().join("§"), c[8]);
        let art = m.p().artefatos.iter().map(|a| format!("{},{},{},{}", a.principal, a.secundarios.join(","), a.pontos.map(|p| p.to_string()).join(","), a.total)).collect::<Vec<_>>().join(";"); confere("artefatos", art, c[9]);
        let mut semente = 1000 + i as i64; m.dado = Dado { rolar: Box::new(move |n| { semente = (semente * 1103515245 + 12345) % 2147483648; ((semente >> 8) % n as i64) as i32 + 1 }) };
        for (k, e) in c[10..].iter().enumerate() {
            let x = m.api("atacar", &json!({"hora": "10:00"})).unwrap()["x"].clone(); let mut o: Vec<String> = x["placas"].as_array().unwrap().iter().map(|p| ["titulo", "dano", "texto", "margem"].map(|q| p[q].as_str().unwrap()).join("|")).collect(); o.push(m.p().alvo_vida.to_string());
            confere(&format!("ataque {k}"), o.join("§").replace('\n', "¶"), e);
        }
        // volta a vida do alvo, para a ficha regravada ser igual à original
        let o = std::fs::read_to_string(format!("{pasta}/Personagens/{}.xml.original", c[0])).unwrap(); let vida = nucleo::loja::Personagem::de_xml(&o).unwrap().alvo_vida; m.api("escrever", &json!({"campo": "alvoVida", "texto": vida.to_string()})).unwrap();
    }
    assert!(m.salvar()); println!("{contas} comparações, {} diferenças", erros.len()); assert!(erros.is_empty(), "{}", erros.iter().take(6).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn planilha_igual_as_regras() {
    let Ok(x) = std::env::var("ASTRALIS_PLANILHA") else { return }; let r = Regras::de_planilha(&std::fs::read(x).unwrap()).unwrap(); let o = Regras::de_texto(nucleo::regras::ORIGINAIS).unwrap();
    assert_eq!((r.armas.clone(), r.classes.clone(), r.reacoes.len(), r.habilidades.len()), (o.armas.clone(), o.classes.clone(), 45, 16)); assert!(r.reacoes.iter().zip(&o.reacoes).all(|(a, b)| a.nome == b.nome && a.dano == b.dano)); assert_eq!(Regras::de_texto(&r.para_texto()).unwrap().habilidades.len(), 16);
}

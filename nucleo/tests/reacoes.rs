//! As 45 reações pela porta da tela, nas duas ordens, com dados que sempre tiram o máximo ou o mínimo.
use nucleo::{dado::Dado, Mesa};
use serde_json::{json, Value};
fn faz(m: &mut Mesa, n: &str, a: Value) -> Value { m.api(n, &a).unwrap_or_else(|e| panic!("{n}: {e}")) }
// copiado à mão da planilha: elementos, nome, máximo dos dados, quantidade de dados, % da Maestria (-1 = não causa dano)
const T: [(&str, &str, &str, i32, i32, i32); 45] = [
    ("Cryo", "Cryo", "Zero Absoluto", 24, 4, 0), ("Cryo", "Pyro", "Derreter", 16, 2, 100), ("Cryo", "Hydro", "Congelamento", 12, 2, 50), ("Cryo", "Electro", "Supercondutor", 12, 3, 50), ("Cryo", "Geo", "Prisão Glacial", 12, 2, 50),
    ("Cryo", "Anemo", "Redemoinho: Geada", 18, 4, 0), ("Cryo", "Dendro", "Floresta Congelada", 12, 2, 50), ("Cryo", "Quantum", "Ruptura", 16, 2, 75), ("Cryo", "Imaginário", "Selamento Absoluto", 24, 4, 0),
    ("Pyro", "Pyro", "Explosão Ígnea", 24, 4, 0), ("Pyro", "Hydro", "Vaporizar", 20, 2, 75), ("Pyro", "Electro", "Sobrecarga", 18, 3, 75), ("Pyro", "Geo", "Erupção", 18, 3, 0), ("Pyro", "Anemo", "Redemoinho: Chamas", 20, 4, 0),
    ("Pyro", "Dendro", "Queimadura", 16, 2, 0), ("Pyro", "Quantum", "Colapso Estelar", 24, 3, 75), ("Pyro", "Imaginário", "Purificação Ardente", 16, 2, 0),
    ("Hydro", "Hydro", "Maré Suprema", 24, 4, 0), ("Hydro", "Electro", "Eletricamente Carregado", 12, 2, 0), ("Hydro", "Geo", "Fonte Cristalina", 0, 0, -1), ("Hydro", "Anemo", "Redemoinho: Maré", 6, 1, 0), ("Hydro", "Dendro", "Florescimento", 12, 2, 0),
    ("Hydro", "Quantum", "Reflexo Temporal", 12, 2, 0), ("Hydro", "Imaginário", "Água Sagrada", 16, 2, 50),
    ("Electro", "Electro", "Tempestade Elétrica", 24, 4, 0), ("Electro", "Geo", "Campo Magnético", 16, 2, 0), ("Electro", "Anemo", "Redemoinho: Tempestade", 20, 4, 0), ("Electro", "Dendro", "Aceleração", 12, 2, 50), ("Electro", "Quantum", "Sobrecarga Quântica", 16, 2, 0), ("Electro", "Imaginário", "Julgamento Divino", 24, 4, 0),
    ("Geo", "Geo", "Ressonância Rochosa", 18, 3, 0), ("Geo", "Anemo", "Tempestade de Areia", 12, 2, 0), ("Geo", "Dendro", "Jardim Petrificado", 12, 3, 0), ("Geo", "Quantum", "Colapso Tectônico", 20, 2, 0), ("Geo", "Imaginário", "Fortaleza Divina", 0, 0, -1),
    ("Anemo", "Anemo", "Furacão", 18, 3, 0), ("Anemo", "Dendro", "Redemoinho: Pólen", 6, 1, 0), ("Anemo", "Quantum", "Tempestade Dimensional", 12, 2, 0), ("Anemo", "Imaginário", "Ventos Celestiais", 24, 4, 50),
    ("Dendro", "Dendro", "Floresta Ancestral", 24, 4, 0), ("Dendro", "Quantum", "Parasita Dimensional", 16, 2, 75), ("Dendro", "Imaginário", "Árvore Sagrada", 0, 0, -1),
    ("Quantum", "Quantum", "Horizonte de Eventos", 32, 4, 0), ("Quantum", "Imaginário", "Singularidade", 30, 3, 100), ("Imaginário", "Imaginário", "Manifestação Absoluta", 0, 0, -1),
];
#[test]
fn todas_as_reacoes() {
    let d = std::env::temp_dir().join(format!("astralis_reacoes_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let mut m = Mesa::abrir(&d, false).unwrap();
    faz(&mut m, "escolher", json!({"campo": "classe", "valor": "Recordação"})); faz(&mut m, "escrever", json!({"campo": "bonusMaestria", "texto": "37", "fim": true})); faz(&mut m, "escrever", json!({"campo": "bonusPrecisao", "texto": "200", "fim": true}));
    let mae = m.s.maestria; assert_ne!(mae, m.sm.maestria); let mut feitas = 0;
    let meia = |v: f64| (v + 0.5 + 1e-9).floor() as i32;
    for (a, b, nome, max, qtd, pc) in T { for (visao, alvo) in [(a, b), (b, a)] { for (critico, maximo) in [(true, true), (false, true), (false, false)] {
        faz(&mut m, "escolher", json!({"campo": "visao", "valor": visao})); let v = faz(&mut m, "escolher", json!({"campo": "alvoElemento", "valor": alvo})); assert_eq!(v["v"]["combate"]["reacao"]["nome"], nome, "{visao} em {alvo}");
        // no d100: o acerto passa sempre; o crítico, só quando pedido (a primeira rolagem é o desvio, a segunda o acerto, a terceira o crítico)
        let mut cem = 0; m.dado = Dado { rolar: Box::new(move |f| if f == 1000 { cem += 1; if cem == 1 { 1000 } else if critico { 1 } else if cem == 2 { 1 } else { 1000 } } else if maximo { f } else { 1 }) };
        let r = faz(&mut m, "atacar", json!({})); let placas = r["x"]["placas"].as_array().unwrap(); assert_eq!(placas.len(), 2);
        for (i, (p, mae)) in placas.iter().zip([mae, mae]).enumerate() {
            let t = p["texto"].as_str().unwrap(); let linha = t.lines().find(|l| l.starts_with(&format!("{nome}: "))).unwrap_or_else(|| panic!("{nome}: {t}"));
            let grupo = r["x"]["linhas"][i]["grupos"].as_array().unwrap().iter().find(|g| g["nome"] == nome); let total: i32 = p["dano"].as_str().unwrap().split(' ').next().unwrap().parse().unwrap();
            if pc < 0 { assert!(linha.ends_with("sem dano, só o efeito") && grupo.is_none() && !t.contains("Total:"), "{t}"); continue; }
            let certo = if maximo { max } else { qtd } + meia(mae * pc as f64 / 100.0); assert!(linha.ends_with(&format!("= {certo}")), "{nome}, crítico {critico}: esperava {certo} em {linha}");
            assert_eq!(grupo.unwrap()["pecas"].as_array().unwrap().len() as i32, qtd, "{nome}"); let ataque: i32 = t.lines().find(|l| l.starts_with("Total: ")).unwrap().split(' ').nth(1).unwrap().parse().unwrap(); assert_eq!(total, ataque + certo, "{nome}: soma"); assert_eq!(t.contains("do crítico"), critico || (i == 1 && false), "{t}");
        }
        feitas += 1;
    } } }
    assert_eq!(feitas, 270); assert_eq!(m.r.reacoes.len(), 45); let v = faz(&mut m, "escolher", json!({"campo": "alvoElemento", "valor": "Nenhum"})); assert!(v["v"]["combate"]["reacao"].is_null());
    // errou: não há reação
    faz(&mut m, "escolher", json!({"campo": "alvoElemento", "valor": "Pyro"})); faz(&mut m, "escrever", json!({"campo": "bonusPrecisao", "texto": "-100", "fim": true})); m.dado = Dado { rolar: Box::new(|f| f) }; let r = faz(&mut m, "atacar", json!({})); for p in r["x"]["placas"].as_array().unwrap() { assert_eq!(p["acertou"], false); assert_eq!(p["dano"], ""); }
    // o quadro mostra quanto vale a Maestria
    faz(&mut m, "escolher", json!({"campo": "visao", "valor": "Geo"})); let v = faz(&mut m, "escolher", json!({"campo": "alvoElemento", "valor": "Imaginário"})); let e = v["v"]["combate"]["reacao"]["efeito"].as_str().unwrap().to_string(); assert!(e.contains(&format!("150% da Maestria ({})", meia(mae * 1.5))), "{e}");
    drop(m); let _ = std::fs::remove_dir_all(d);
}
/// dano nos turnos seguintes: quais reações deixam, quanto vale, quando acaba e o que acontece com a Vida
#[test]
fn dano_por_turno() {
    let d = std::env::temp_dir().join(format!("astralis_turnos_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let mut m = Mesa::abrir(&d, false).unwrap();
    let campo = |m: &mut Mesa, c: &str, t: &str| { faz(m, "escrever", json!({"campo": c, "texto": t, "fim": true})); }; let elem = |m: &mut Mesa, a: &str, b: &str| { faz(m, "escolher", json!({"campo": "visao", "valor": a})); faz(m, "escolher", json!({"campo": "alvoElemento", "valor": b})); };
    campo(&mut m, "bonusMaestria", "37"); campo(&mut m, "bonusPrecisao", "200"); let mae = m.s.maestria; let meia = (mae * 0.5 + 0.5 + 1e-9).floor() as i32; m.dado = Dado { rolar: Box::new(|f| if f == 1000 { 1000 } else { f }) };
    let cem = |acerta: bool| { let mut n = 0; Dado { rolar: Box::new(move |f| if f == 1000 { n += 1; if n % 3 == 2 && acerta { 1 } else { 1000 } } else { f }) } };
    // das 45, só estas cinco deixam dano por turno
    let mut achei = Vec::new();
    for (a, b, nome, ..) in T { elem(&mut m, a, b); m.dado = cem(true); let v = faz(&mut m, "atacar", json!({})); let l: Vec<String> = m.p().alvo_efeitos.iter().map(|c| format!("{}/{}/{}/{}/{}/{}", c.nome, c.dados, c.elemento, c.fixo, c.vida, c.turnos)).collect(); assert_eq!(v["v"]["combate"]["efeitos"].as_array().unwrap().len(), l.len()); for c in m.p().alvo_efeitos.clone() { faz(&mut m, "tirarEfeito", json!({"nome": c.nome})); } if !l.is_empty() { achei.push(format!("{nome}: {}", l.join(" "))); } }
    let q = format!("Queimadura/1d6/Pyro/{meia}/0/3"); assert_eq!(achei, [format!("Explosão Ígnea: {q}"), format!("Erupção: {q} Erupção/1d6/Pyro/0/0/2"), format!("Queimadura: {q}"), "Eletricamente Carregado: Eletricamente Carregado/1d6/Electro/0/0/3".to_string(), "Parasita Dimensional: Parasita Dimensional///0/5/3".to_string()]);
    // Queimadura: 6 + 50% da Maestria por turno, três vezes, saindo da Vida do alvo
    elem(&mut m, "Pyro", "Dendro"); campo(&mut m, "alvoVida", "5000"); m.dado = cem(true); faz(&mut m, "atacar", json!({})); m.dado = cem(true); faz(&mut m, "atacar", json!({})); assert_eq!((m.p().alvo_efeitos.len(), m.p().alvo_efeitos[0].turnos), (1, 3), "não acumula, renova");
    assert!(m.salvar()); drop(m); let mut m = Mesa::abrir(&d, false).unwrap(); assert_eq!(m.p().alvo_efeitos[0].turnos, 3, "guarda na ficha"); assert_eq!(m.p().alvo_vida_max, 5000); m.dado = Dado { rolar: Box::new(|f| f) };
    for k in (0..3).rev() { let antes = m.p().alvo_vida; let r = faz(&mut m, "passarTurno", json!({})); assert_eq!(antes - m.p().alvo_vida, 6 + meia); assert_eq!(r["x"]["placas"][0]["dano"], format!("{} de dano", 6 + meia)); assert_eq!(m.p().alvo_efeitos.first().map_or(0, |c| c.turnos), k); } assert!(m.api("passarTurno", &json!({})).is_err());
    // Memosprite: a Maestria é sempre a do usuário, e o efeito entra uma vez só, mesmo quando os dois acertam
    faz(&mut m, "escolher", json!({"campo": "classe", "valor": "Recordação"})); m.dado = cem(true); faz(&mut m, "atacar", json!({})); for bonus in ["37", "0"] { campo(&mut m, "bonusMaestria", bonus); faz(&mut m, "tirarEfeito", json!({"nome": "Queimadura"})); m.dado = cem(true); faz(&mut m, "atacar", json!({})); assert_eq!(m.sm.maestria > m.s.maestria, bonus == "0"); let certo = (m.s.maestria * 0.5 + 0.5 + 1e-9).floor() as i32; assert_eq!(m.p().alvo_efeitos.len(), 1); assert_eq!((m.p().alvo_efeitos[0].fixo, m.p().alvo_efeitos[0].turnos), (certo, 3)); let antes = m.p().alvo_vida; m.dado = Dado { rolar: Box::new(|f| f) }; faz(&mut m, "passarTurno", json!({})); assert_eq!(antes - m.p().alvo_vida, 6 + certo, "um dano por turno, não dois");
            // o usuário erra e o Memosprite acerta: o efeito entra, com a Maestria do usuário
            faz(&mut m, "tirarEfeito", json!({"nome": "Queimadura"})); campo(&mut m, "bonusPrecisao", "-100"); let mut n = 0; m.dado = Dado { rolar: Box::new(move |f| if f == 1000 { n += 1; if n == 4 { 1 } else { 1000 } } else { f }) }; let r = faz(&mut m, "atacar", json!({})); assert_eq!((r["x"]["placas"][0]["acertou"].clone(), r["x"]["placas"][1]["acertou"].clone()), (json!(false), json!(true))); assert_eq!(m.p().alvo_efeitos.len(), 1); assert_eq!(m.p().alvo_efeitos[0].fixo, certo); campo(&mut m, "bonusPrecisao", "200"); } let outra = m.r.classes.iter().find(|c| *c != "Recordação").unwrap().clone(); faz(&mut m, "escolher", json!({"campo": "classe", "valor": outra})); faz(&mut m, "tirarEfeito", json!({"nome": "Queimadura"}));
    // Parasita Dimensional: 5% da Vida Máxima, e metade volta para o usuário
    elem(&mut m, "Dendro", "Quantum"); campo(&mut m, "alvoVida", "1000"); m.dado = cem(true); faz(&mut m, "atacar", json!({})); faz(&mut m, "ajuste", json!({"alvo": "vida", "n": -40})); let (a, v) = (m.p().alvo_vida, m.vida()); faz(&mut m, "passarTurno", json!({})); assert_eq!((a - m.p().alvo_vida, m.vida() - v), (50, 25)); faz(&mut m, "passarTurno", json!({})); assert_eq!(m.vida(), v + 40, "não passa do máximo");
    // o alvo cai pelo efeito e os efeitos acabam; errar não deixa nada
    campo(&mut m, "alvoVida", "10"); faz(&mut m, "passarTurno", json!({})); assert_eq!(m.p().alvo_vida, 0); assert!(m.p().alvo_efeitos.is_empty());
    elem(&mut m, "Pyro", "Dendro"); campo(&mut m, "bonusPrecisao", "-100"); m.dado = Dado { rolar: Box::new(|f| f) }; faz(&mut m, "atacar", json!({})); assert!(m.p().alvo_efeitos.is_empty()); drop(m); let _ = std::fs::remove_dir_all(d);
}

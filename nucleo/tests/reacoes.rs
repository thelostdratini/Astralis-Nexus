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
        for c in m.p().alvo_efeitos.clone() { faz(&mut m, "tirarEfeito", json!({"nome": c.nome})); }
        faz(&mut m, "escolher", json!({"campo": "visao", "valor": visao})); let v = faz(&mut m, "escolher", json!({"campo": "alvoElemento", "valor": alvo})); assert_eq!(v["v"]["combate"]["reacao"]["nome"], nome, "{visao} em {alvo}");
        // no d100: o acerto passa sempre; o crítico, só quando pedido (a primeira rolagem é o desvio, a segunda o acerto, a terceira o crítico)
        let mut cem = 0; m.dado = Dado { rolar: Box::new(move |f| if f == 1000 { cem += 1; if cem == 1 { 1000 } else if critico { 1 } else if cem == 2 { 1 } else { 1000 } } else if maximo { f } else { 1 }) };
        let r = faz(&mut m, "atacar", json!({})); let placas = r["x"]["placas"].as_array().unwrap(); assert_eq!(placas.len(), 2);
        for (i, (p, mae)) in placas.iter().zip([mae, mae]).enumerate() {
            let t = p["texto"].as_str().unwrap(); let linha = t.lines().find(|l| l.starts_with(&format!("{nome}: "))).unwrap_or_else(|| panic!("{nome}: {t}"));
            let grupo = r["x"]["linhas"][i]["grupos"].as_array().unwrap().iter().find(|g| g["nome"] == nome); let total: i32 = p["dano"].as_str().unwrap().split(' ').next().unwrap().parse().unwrap();
            if pc < 0 { assert!(linha.ends_with("sem dano, só o efeito") && grupo.is_none() && !t.contains("Total:"), "{t}"); continue; }
            let certo = if maximo { max } else { qtd } + meia(mae * pc as f64 / 100.0); assert!(linha.ends_with(&format!("= {certo}")), "{nome}, crítico {critico}: esperava {certo} em {linha}"); let visao_soma = if visao == "Dendro" && i == 0 { (mae / 2.0).floor() as i32 } else { 0 }; let vezes = if nome == "Aceleração" && i == 0 { 1.25 } else { 1.0 };
            assert_eq!(grupo.unwrap()["pecas"].as_array().unwrap().len() as i32, qtd, "{nome}"); let ataque: i32 = t.lines().find(|l| l.starts_with("Total: ")).unwrap().split(' ').nth(1).unwrap().parse().unwrap(); let adia = ["Colapso Estelar", "Horizonte de Eventos"].contains(&nome); assert_eq!(t.contains(&format!("e {certo} da reação ficam guardados")), adia); assert_eq!(total, meia((ataque + visao_soma + if adia { 0 } else { certo }) as f64 * vezes), "{nome}: soma"); assert_eq!(t.contains("do crítico"), critico || (i == 1 && false), "{t}");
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
    // das 45, só estas deixam alguma coisa no alvo
    let mut achei = Vec::new();
    for (a, b, nome, ..) in T { elem(&mut m, a, b); m.dado = cem(true); let v = faz(&mut m, "atacar", json!({})); let todos = m.p().alvo_efeitos.len(); let l: Vec<String> = m.p().alvo_efeitos.iter().filter(|c| !c.e("marcas") && !c.e("impedimento")).map(|c| format!("{}/{}{}/{}/{}/{}/{}", c.nome, c.dados, if !c.tipo.is_empty() { format!("{} ", c.tipo) } else if c.terreno { "terreno".to_string() } else if c.quebra.is_empty() { String::new() } else { format!("quebra {}", c.quebra) }, c.elemento, c.fixo, c.vida, c.turnos)).collect(); assert_eq!(v["v"]["combate"]["efeitos"].as_array().unwrap().len(), todos); for c in m.p().alvo_efeitos.clone() { faz(&mut m, "tirarEfeito", json!({"nome": c.nome})); } if !l.is_empty() { achei.push(format!("{nome}: {}", l.join(" "))); } }
    let q = format!("Queimadura/1d6/Pyro/{meia}/0/3"); assert_eq!(achei, ["Zero Absoluto: Zero Absoluto/metade /Cryo/0/0/2".to_string(), "Congelamento: Congelamento/quebra 2d6/Cryo/0/0/2".to_string(), "Prisão Glacial: Prisão Glacial/quebra 2d6/Cryo/0/0/1".to_string(), "Ruptura: Ruptura/ruptura_ataques /Quantum/0/0/3".to_string(), format!("Explosão Ígnea: {q}"), format!("Erupção: {q} Erupção/1d6/Pyro/0/0/2 Terreno difícil/terreno/Geo/0/0/2"), format!("Queimadura: {q}"), "Colapso Estelar: Colapso Estelar/adiado /Quantum/1/0/1".to_string(), "Eletricamente Carregado: Eletricamente Carregado/1d6/Electro/0/0/3".to_string(), format!("Colapso Tectônico: Terreno difícil/terreno/Geo/0/0/2 Divergência/divergencia /Quantum/{}/0/2", 25 * m.s.nivel), "Parasita Dimensional: Parasita Dimensional///0/5/3".to_string(), format!("Horizonte de Eventos: Divergência/divergencia /Quantum/{}/0/2 Horizonte de Eventos/acumulo /Quantum/2/0/2", 25 * m.s.nivel), "Singularidade: Singularidade/ruptura /Imaginário/0/0/2".to_string()]);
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

/// Terreno difícil: dois acertos para o inimigo, vale o maior, por dois turnos, mesmo se o alvo cair
#[test]
fn terreno_dificil() {
    let d = std::env::temp_dir().join(format!("astralis_terreno_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let mut m = Mesa::abrir(&d, false).unwrap(); let certo = |f: i32| if f == 1000 { 1 } else { f };
    for (c, v) in [("visao", "Geo"), ("alvoElemento", "Quantum")] { faz(&mut m, "escolher", json!({"campo": c, "valor": v})); } faz(&mut m, "escrever", json!({"campo": "bonusPrecisao", "texto": "200", "fim": true})); assert!(m.api("acertoInimigo", &json!({})).is_err(), "sem terreno não rola");
    m.dado = Dado { rolar: Box::new(certo) }; let v = faz(&mut m, "atacar", json!({})); let e = &v["v"]["combate"]["efeitos"]; assert_eq!((e.as_array().unwrap().len(), e[0]["nome"].as_str(), e[0]["turnos"].as_i64(), e[0]["terreno"].as_bool()), (2, Some("Terreno difícil"), Some(2), Some(true)));
    for (a, b) in [(20, 91), (91, 20), (100, 1), (7, 7)] { let mut n = 0; m.dado = Dado { rolar: Box::new(move |f| { assert_eq!(f, 100); n += 1; if n == 1 { a } else { b } }) }; let x = faz(&mut m, "acertoInimigo", json!({}))["x"].clone(); let k = a.max(b); assert_eq!(x["placas"][0]["dano"], format!("Tirou {k}")); assert!(x["placas"][0]["texto"].as_str().unwrap().contains(&format!("tirou {a} e {b}. Vale a maior: {k}."))); let p = x["linhas"][0]["grupos"][0]["pecas"].as_array().unwrap(); let vale: Vec<_> = p.iter().filter(|p| p["cor"] == "#C2622D").collect(); assert_eq!(vale.len(), 1); assert_eq!(vale[0]["final"], k.to_string()); } assert_eq!(m.p().alvo_efeitos[0].turnos, 2, "rolar não gasta turno"); faz(&mut m, "tirarEfeito", json!({"nome": "Divergência"}));
    assert!(m.salvar()); let guardado = m.p().alvo_efeitos.clone(); drop(m); let mut m = Mesa::abrir(&d, false).unwrap(); assert_eq!(m.p().alvo_efeitos, guardado); m.dado = Dado { rolar: Box::new(certo) };
    // o alvo cai, a Queimadura dele acaba e o terreno continua para os outros; depois de dois turnos, some
    faz(&mut m, "escolher", json!({"campo": "visao", "valor": "Pyro"})); faz(&mut m, "escolher", json!({"campo": "alvoElemento", "valor": "Dendro"})); faz(&mut m, "atacar", json!({})); assert_eq!(m.p().alvo_efeitos.len(), 2); faz(&mut m, "escrever", json!({"campo": "alvoVida", "texto": "1", "fim": true}));
    faz(&mut m, "passarTurno", json!({})); assert_eq!((m.p().alvo_vida, m.p().alvo_efeitos.len(), m.p().alvo_efeitos[0].terreno, m.p().alvo_efeitos[0].turnos), (0, 1, true, 1)); faz(&mut m, "passarTurno", json!({})); assert!(m.p().alvo_efeitos.is_empty()); assert!(m.api("acertoInimigo", &json!({})).is_err());
    drop(m); let _ = std::fs::remove_dir_all(d);
}

/// Aceleração: +25% no dano final de quem aplicou; o Memosprite só recebe quando o usuário erra
#[test]
fn aceleracao() {
    let d = std::env::temp_dir().join(format!("astralis_acelera_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let mut m = Mesa::abrir(&d, false).unwrap();
    for (c, v) in [("classe", "Recordação"), ("visao", "Electro"), ("rank", "SS")] { faz(&mut m, "escolher", json!({"campo": c, "valor": v})); } faz(&mut m, "escrever", json!({"campo": "bonusMaestria", "texto": "13", "fim": true})); faz(&mut m, "escrever", json!({"campo": "bonusDano", "texto": "10", "fim": true}));
    let n = |l: &str, i: usize| l.split(' ').nth(i).unwrap().parse::<i32>().unwrap();
    // quem acerta: o usuário (e o Memosprite junto), só o Memosprite, ninguém
    for alvo in ["Dendro", "Hydro"] { faz(&mut m, "escolher", json!({"campo": "alvoElemento", "valor": alvo})); for (quem, sobe) in [(1, [true, false]), (2, [false, true]), (0, [false, false])] {
        faz(&mut m, "escrever", json!({"campo": "alvoVida", "texto": "100000", "fim": true})); faz(&mut m, "escrever", json!({"campo": "bonusPrecisao", "texto": if quem == 1 { "200" } else { "-100" }, "fim": true})); let mut k = 0; m.dado = Dado { rolar: Box::new(move |f| if f == 1000 { k += 1; if quem == 2 && k == 4 { 1 } else { 1000 } } else { f }) };
        let r = faz(&mut m, "atacar", json!({})); let mut total = 0;
        for (i, p) in r["x"]["placas"].as_array().unwrap().iter().enumerate() { let t = p["texto"].as_str().unwrap(); assert_eq!(p["acertou"], quem == 1 || (quem == 2 && i == 1)); let sobe = sobe[i] && alvo == "Dendro"; assert_eq!(t.contains("no dano final"), sobe, "{quem} {i}: {t}"); if p["acertou"] == false { continue; }
            let l = t.lines().find(|l| l.starts_with("Total: ")).unwrap(); let antes = n(l, 1) + n(l, 5); let certo = if sobe { (antes as f64 * 1.25 + 0.5 + 1e-9).floor() as i32 } else { antes }; assert_eq!(n(p["dano"].as_str().unwrap(), 0), certo); total += certo;
            if sobe { assert!(t.ends_with(&format!("Aceleração: +25% no dano final, {antes} × 1,25 = {certo}")), "{t}"); } }
        assert_eq!(100000 - m.p().alvo_vida, total, "a Vida do alvo perde o valor aumentado");
    } }
    let com: Vec<&str> = m.r.reacoes.iter().filter(|x| nucleo::turnos::aumento(x) > 0).map(|x| x.nome.as_str()).collect(); assert_eq!(com, ["Aceleração"]);
    drop(m); let _ = std::fs::remove_dir_all(d);
}

/// Estilhaçar: 2d6 + o atributo da arma, uma vez, e o congelamento acaba
#[test]
fn estilhacar() {
    let d = std::env::temp_dir().join(format!("astralis_gelo_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let mut m = Mesa::abrir(&d, false).unwrap();
    let campo = |m: &mut Mesa, c: &str, t: &str| { faz(m, "escrever", json!({"campo": c, "texto": t, "fim": true})); }; let esc = |m: &mut Mesa, c: &str, v: &str| { faz(m, "escolher", json!({"campo": c, "valor": v})); };
    // `quem`: 0 ninguém acerta, 1 o usuário, 2 só o Memosprite. Os dados de dano tiram o máximo
    let golpe = |m: &mut Mesa, quem: i32| { campo(m, "bonusPrecisao", if quem == 1 { "200" } else { "-100" }); let mut n = 0; m.dado = Dado { rolar: Box::new(move |f| if f == 1000 { n += 1; if quem == 2 && n == 4 { 1 } else { 1000 } } else { f }) }; faz(m, "atacar", json!({}))["x"].clone() };
    esc(&mut m, "classe", "Recordação"); esc(&mut m, "visao", "Hydro"); esc(&mut m, "rank", "SS"); campo(&mut m, "bonusMaestria", "13"); campo(&mut m, "bonusAtaque", "8"); campo(&mut m, "alvoVida", "9000000");
    for (tipo, rotulo) in [("Ataque", "Ataque"), ("Maestria Elemental", "Maestria Elemental"), ("Maestria Elemental e Ataque", "Ataque e Maestria Elemental")] { for (alvo, nome) in [("Cryo", "Congelamento"), ("Geo", "")] {
        if nome.is_empty() { esc(&mut m, "visao", "Cryo"); } else { esc(&mut m, "visao", "Hydro"); } let nome = if nome.is_empty() { "Prisão Glacial" } else { nome };
        esc(&mut m, "tipoDano", tipo); let base = match tipo { "Ataque" => m.s.ataque, "Maestria Elemental" => m.s.maestria, _ => m.s.ataque + m.s.maestria }; let fixo = (base * m.r.escala["SS"] + 0.5 + 1e-9).floor() as i32; let certo = 12 + fixo;
        esc(&mut m, "alvoElemento", alvo); let x = golpe(&mut m, 1); for p in x["placas"].as_array().unwrap() { assert!(!p["texto"].as_str().unwrap().contains("Estilhaçar"), "não quebra na mesma rodada"); } assert_eq!(m.p().alvo_efeitos.len(), 1); assert_eq!(m.p().alvo_efeitos[0].nome, nome);
        esc(&mut m, "alvoElemento", "Nenhum"); let v = faz(&mut m, "passarTurno", json!({})); assert!(v["v"]["combate"]["efeitos"][0]["texto"].as_str().unwrap().ends_with(&format!("2d6 + {fixo} de {rotulo}")), "ainda vale na rodada seguinte: {v}");
        golpe(&mut m, 0); assert_eq!(m.p().alvo_efeitos.len(), 1, "errar não quebra"); assert!(m.salvar()); let guardado = m.p().alvo_efeitos.clone(); let outra = Mesa::abrir(&d, false).unwrap(); assert_eq!(outra.p().alvo_efeitos, guardado); drop(outra);
        for quem in [1, 2] {
            let antes = m.p().alvo_vida; let x = golpe(&mut m, quem); let k = quem as usize - 1; let t = x["placas"][k]["texto"].as_str().unwrap(); assert!(t.contains(&format!("Estilhaçar: 2d6 (6, 6) + {fixo} de {rotulo} = {certo}. {nome} quebrou.")), "{t}"); assert!(x["linhas"][k]["grupos"].as_array().unwrap().iter().any(|g| g["nome"] == "Estilhaçar"));
            if quem == 1 { assert!(!x["placas"][1]["texto"].as_str().unwrap().contains("Estilhaçar"), "só um quebra"); } assert!(m.p().alvo_efeitos.is_empty(), "o congelamento acaba");
            let somas: i32 = x["placas"].as_array().unwrap().iter().filter_map(|p| p["dano"].as_str().unwrap().split(' ').next().unwrap().parse::<i32>().ok()).sum(); assert_eq!(antes - m.p().alvo_vida, somas); let de = golpe(&mut m, quem); assert!(!de["placas"][k]["texto"].as_str().unwrap().contains("Estilhaçar")); let sem: i32 = de["placas"][k]["dano"].as_str().unwrap().split(' ').next().unwrap().parse().unwrap(); let com: i32 = x["placas"][k]["dano"].as_str().unwrap().split(' ').next().unwrap().parse().unwrap(); assert_eq!(com - sem, certo, "{tipo}, {nome}");
            if quem == 1 { esc(&mut m, "alvoElemento", alvo); golpe(&mut m, 1); esc(&mut m, "alvoElemento", "Nenhum"); }
        }
    } }
    // sem ataque, acaba sozinho: a rodada em que entrou não conta. E atacar de novo com a mesma reação quebra e congela outra vez
    esc(&mut m, "visao", "Hydro"); esc(&mut m, "alvoElemento", "Cryo"); golpe(&mut m, 1); let x = golpe(&mut m, 1); assert!(x["placas"][0]["texto"].as_str().unwrap().contains("Congelamento quebrou")); assert_eq!(m.p().alvo_efeitos.len(), 1);
    for resta in [2, 1, 0] { faz(&mut m, "passarTurno", json!({})); assert_eq!(m.p().alvo_efeitos.first().map_or(0, |c| c.turnos), resta); }
    drop(m); let _ = std::fs::remove_dir_all(d);
}

/// Defesa do alvo, Divergência, Dano de Ruptura e o dano guardado das reações de Quantum
#[test]
fn divergencia() {
    let d = std::env::temp_dir().join(format!("astralis_diverge_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let mut m = Mesa::abrir(&d, false).unwrap();
    let campo = |m: &mut Mesa, c: &str, t: &str| { faz(m, "escrever", json!({"campo": c, "texto": t, "fim": true})); }; let elem = |m: &mut Mesa, a: &str, b: &str| { faz(m, "escolher", json!({"campo": "visao", "valor": a})); faz(m, "escolher", json!({"campo": "alvoElemento", "valor": b})); };
    // acerta sem crítico, com os dados no máximo
    let golpe = |m: &mut Mesa| { let mut n = 0; m.dado = Dado { rolar: Box::new(move |f| if f == 1000 { n += 1; if n % 3 == 2 { 1 } else { 1000 } } else { f }) }; let x = faz(m, "atacar", json!({}))["x"].clone(); let p = &x["placas"][0]; assert_eq!(p["acertou"], true); (p["dano"].as_str().unwrap().split(' ').next().unwrap().parse::<i32>().unwrap(), p["texto"].as_str().unwrap().to_string(), x) };
    let limpa = |m: &mut Mesa| for c in m.p().alvo_efeitos.clone() { faz(m, "tirarEfeito", json!({"nome": c.nome})); };
    faz(&mut m, "escolher", json!({"campo": "rank", "valor": "SS"})); campo(&mut m, "bonusPrecisao", "200"); campo(&mut m, "bonusAtaque", "60"); campo(&mut m, "bonusMaestria", "35"); campo(&mut m, "alvoVida", "100000"); elem(&mut m, "Hydro", "Nenhum");
    let (base, t, _) = golpe(&mut m); assert!(!t.contains("Defesa")); let div = 25 * m.s.nivel; assert!(base > 30 && div >= 25);
    // Defesa comum: subtrai, e nunca deixa o dano negativo
    campo(&mut m, "alvoDefesa", "30"); let (x, t, _) = golpe(&mut m); assert_eq!(x, base - 30); assert!(t.contains(&format!("Defesa do alvo: {base} − 30 = {x}")), "{t}"); campo(&mut m, "alvoDefesa", "99999"); assert!(golpe(&mut m).2["alvo"].is_null()); campo(&mut m, "alvoDefesa", "10");
    // Colapso Tectônico: a Divergência só vale a partir do próximo ataque, e a Defesa pode ficar negativa
    elem(&mut m, "Geo", "Quantum"); golpe(&mut m); assert_eq!(m.defesa_alvo(), 10 - div); elem(&mut m, "Hydro", "Nenhum"); let (x, t, _) = golpe(&mut m); assert_eq!(x, base + div - 10); assert!(t.contains(&format!("Defesa do alvo em −{}", div - 10)), "{t}");
    assert!(m.salvar()); let g = m.p().clone(); drop(m); let mut m = Mesa::abrir(&d, false).unwrap(); assert_eq!((m.p().alvo_defesa, &m.p().alvo_efeitos), (10, &g.alvo_efeitos)); faz(&mut m, "passarTurno", json!({})); assert_eq!(m.defesa_alvo(), 10 - div); faz(&mut m, "passarTurno", json!({})); assert_eq!(m.defesa_alvo(), 10); assert!(m.p().alvo_efeitos.is_empty());
    // Colapso Estelar: 3d8 + 75% da Maestria só no início do turno do inimigo, sem a Defesa
    for (a, b) in [("Pyro", "Quantum"), ("Quantum", "Pyro")] { elem(&mut m, a, b); let r = 24 + (m.s.maestria * 0.75 + 0.5 + 1e-9).floor() as i32; let v = m.p().alvo_vida; let (x, t, _) = golpe(&mut m); assert_eq!(x, base - 10, "{t}"); assert_eq!(v - m.p().alvo_vida, x); assert!(t.contains(&format!("{r} da reação ficam guardados")), "{t}"); campo(&mut m, "alvoDefesa", "5000"); let v = m.p().alvo_vida; let y = faz(&mut m, "passarTurno", json!({})); assert_eq!(v - m.p().alvo_vida, r); assert_eq!(y["x"]["placas"][0]["titulo"], "Colapso Estelar: início do turno do inimigo"); assert!(m.p().alvo_efeitos.is_empty()); campo(&mut m, "alvoDefesa", "10"); }
    // Horizonte de Eventos: guarda a reação e tudo o que vier, inclusive de outros efeitos; sai em dobro no fim da rodada seguinte, sem a Defesa
    elem(&mut m, "Quantum", "Quantum"); golpe(&mut m); let v = m.p().alvo_vida; elem(&mut m, "Hydro", "Nenhum"); let (x, _, y) = golpe(&mut m); assert_eq!(x, base + div - 10); assert_eq!(y["alvo"], format!("Horizonte de Eventos: {x} de dano guardados, {} no total", 32 + x)); assert_eq!(m.p().alvo_vida, v);
    faz(&mut m, "passarTurno", json!({})); assert_eq!(m.p().alvo_vida, v, "não sai na primeira"); let (z, ..) = golpe(&mut m); elem(&mut m, "Pyro", "Dendro"); let (q, ..) = golpe(&mut m); let queima = m.p().alvo_efeitos.iter().find(|c| c.nome == "Queimadura").unwrap().fixo + 6; m.dado = Dado { rolar: Box::new(|f| f) }; let y = faz(&mut m, "passarTurno", json!({})); let soma = 32 + x + z + q + queima; assert_eq!(v - m.p().alvo_vida, soma * 2); assert!(y["x"].to_string().contains(&format!("{soma} de dano guardado × 2 = {}", soma * 2))); assert!(!m.p().alvo_efeitos.iter().any(|c| c.e("acumulo") || c.e("divergencia"))); limpa(&mut m);
    // as outras reações que mexem na Defesa
    let mut achei = Vec::new(); for (a, b, nome, ..) in T { elem(&mut m, a, b); campo(&mut m, "alvoVida", "100000"); golpe(&mut m); for c in m.p().alvo_efeitos.iter().filter(|c| !c.tipo.is_empty() && !c.e("marcas") && !c.e("impedimento")) { achei.push(format!("{nome}: {} {}", c.tipo, c.turnos)); } limpa(&mut m); }
    println!("{achei:#?}"); assert_eq!(achei.len(), 7, "{achei:?}");
    let ruptura = m.r.reacoes.iter().find(|x| x.efeito.contains("próximos 3 ataques")).unwrap().clone(); elem(&mut m, &ruptura.e1, &ruptura.e2); golpe(&mut m); elem(&mut m, "Hydro", "Nenhum"); campo(&mut m, "alvoDefesa", "40"); for _ in 0..3 { let (x, t, _) = golpe(&mut m); assert_eq!(x, base); assert!(t.contains("Ignorou a Defesa")); } assert_eq!(golpe(&mut m).0, base - 40);
    // o alvo cai: a Divergência acaba junto
    elem(&mut m, "Geo", "Quantum"); campo(&mut m, "alvoVida", "1"); golpe(&mut m); assert!(m.p().alvo_efeitos.iter().all(|c| c.terreno)); assert_eq!(m.defesa_alvo(), 40);
    drop(m); let _ = std::fs::remove_dir_all(d);
}

//! O efeito próprio de cada uma das nove Visões, pela porta da tela.
use nucleo::{dado::Dado, Mesa};
use serde_json::{json, Value};
fn faz(m: &mut Mesa, n: &str, a: Value) -> Value { m.api(n, &a).unwrap_or_else(|e| panic!("{n}: {e}")) }
fn mesa(nome: &str) -> (Mesa, std::path::PathBuf) { let d = std::env::temp_dir().join(format!("astralis_visao_{nome}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let mut m = Mesa::abrir(&d, false).unwrap(); campo(&mut m, "bonusPrecisao", "200"); campo(&mut m, "bonusMaestria", "31"); campo(&mut m, "alvoVida", "100000"); esc(&mut m, "arma", "Espadão"); faz(&mut m, "xp", json!({"n": 300})); assert_eq!(m.s.nivel, 4 - (m.s.nivel == 3) as i32); (m, d) }
fn campo(m: &mut Mesa, c: &str, t: &str) { faz(m, "escrever", json!({"campo": c, "texto": t, "fim": true})); }
fn esc(m: &mut Mesa, c: &str, v: &str) { let ok = m.api("escolher", &json!({"campo": c, "valor": v})); assert!(ok.is_ok(), "{c} {v}: {ok:?}, {:?}", m.r.armas); }
/// ataca sem crítico, com os dados no máximo; devolve o dano, o texto e a resposta
fn golpe(m: &mut Mesa) -> (i32, String, Value) { let mut n = 0; m.dado = Dado { rolar: Box::new(move |f| if f == 1000 { n += 1; if n % 3 == 2 { 1 } else { 1000 } } else { f }) }; let x = faz(m, "atacar", json!({}))["x"].clone(); m.dado = Dado { rolar: Box::new(|f| f) }; let p = &x["placas"][0]; assert_eq!(p["acertou"], true); (p["dano"].as_str().unwrap().split(' ').next().unwrap().parse().unwrap(), p["texto"].as_str().unwrap().into(), x) }
fn erra(m: &mut Mesa) { m.dado = Dado { rolar: Box::new(|f| f) }; campo(m, "bonusPrecisao", "-100"); let x = faz(m, "atacar", json!({})); assert_eq!(x["x"]["placas"][0]["acertou"], false); campo(m, "bonusPrecisao", "200"); }
fn tipo(m: &Mesa, t: &str) -> Option<nucleo::turnos::Continuo> { m.p().alvo_efeitos.iter().find(|c| c.e(t)).cloned() }
fn catalizador(m: &mut Mesa) { let a = m.r.armas.iter().find(|a| a.contains("Cataliz")).unwrap().clone(); esc(m, "arma", &a); }
fn reabre(m: Mesa, d: &std::path::Path) -> Mesa { let mut m = m; assert!(m.salvar()); let a = m.p().clone(); drop(m); let m = Mesa::abrir(d, false).unwrap(); assert_eq!(*m.p(), a); m }

#[test]
fn pyro_e_quantum() {
    let (mut m, d) = mesa("pyro"); esc(&mut m, "visao", "Pyro");
    for k in 1..=7 { golpe(&mut m); let c = tipo(&m, "queimado").unwrap(); assert_eq!((c.guardado, c.dados), (k.min(6), format!("{}d6", k.min(6)))); }
    erra(&mut m); assert_eq!(m.p().alvo_efeitos.len(), 1); let mut m = reabre(m, &d); m.dado = Dado { rolar: Box::new(|f| f) };
    for _ in 0..5 { let v = m.p().alvo_vida; faz(&mut m, "passarTurno", json!({})); assert_eq!(v - m.p().alvo_vida, 36); } assert_eq!(tipo(&m, "queimado").unwrap().guardado, 6, "dura até o fim do combate");
    // com reação não é Pyro sozinho
    faz(&mut m, "fimCombate", json!({})); assert!(m.p().alvo_efeitos.is_empty()); esc(&mut m, "alvoElemento", "Hydro"); golpe(&mut m); assert!(tipo(&m, "queimado").is_none());
    esc(&mut m, "visao", "Quantum"); esc(&mut m, "alvoElemento", "Nenhum"); golpe(&mut m); let c = tipo(&m, "divergencia").unwrap(); assert_eq!((c.fixo, c.turnos), (25 * m.s.nivel, 2));
    // o alvo cai: nada novo fica nele
    faz(&mut m, "fimCombate", json!({})); esc(&mut m, "visao", "Pyro"); campo(&mut m, "alvoVida", "1"); golpe(&mut m); assert!(m.p().alvo_efeitos.is_empty()); drop(m); let _ = std::fs::remove_dir_all(d);
}
#[test]
fn electro() {
    let (mut m, d) = mesa("electro"); esc(&mut m, "visao", "Electro"); let (base, ..) = golpe(&mut m); for _ in 0..5 { golpe(&mut m); } assert_eq!(tipo(&m, "marcas").unwrap().guardado, 6);
    // espada sem reação não tem Dano Elétrico: as marcas esperam
    let (x, ..) = golpe(&mut m); assert_eq!((x, tipo(&m, "marcas").unwrap().guardado), (base, 6));
    // separar marcas soma 2% de Acerto cada, gasta acertando ou não
    for _ in 0..3 { faz(&mut m, "marca", json!({"d": 1})); } faz(&mut m, "marca", json!({"d": -1})); let c = tipo(&m, "marcas").unwrap(); assert_eq!((c.guardado, c.fixo), (4, 2)); assert!((m.acerto_marcas() - 0.04).abs() < 1e-9); let mut m = reabre(m, &d); erra(&mut m); let c = tipo(&m, "marcas").unwrap(); assert_eq!((c.guardado, c.fixo), (4, 0));
    for _ in 0..9 { faz(&mut m, "marca", json!({"d": 1})); } assert_eq!(tipo(&m, "marcas").unwrap().fixo, 4); erra(&mut m); assert!(tipo(&m, "marcas").is_none());
    // 6 marcas e uma reação: só o dano da reação é Elétrico; no Catalizador, o ataque inteiro
    for _ in 0..6 { golpe(&mut m); } esc(&mut m, "alvoElemento", "Dendro"); m.dado = Dado { rolar: Box::new(|f| f) }; let (_, t, _) = golpe(&mut m); let r: i32 = t.lines().find(|l| l.starts_with("Aceleração: ")).unwrap().rsplit(' ').next().unwrap().parse().unwrap(); assert!(t.contains(&format!("Dano Elétrico em dobro: +{r}")), "{t}"); assert!(tipo(&m, "marcas").is_none());
    esc(&mut m, "alvoElemento", "Nenhum"); catalizador(&mut m); let (base, ..) = golpe(&mut m); for _ in 0..5 { assert_eq!(golpe(&mut m).0, base); } assert_eq!(golpe(&mut m).0, base * 2); assert_eq!(tipo(&m, "marcas").unwrap().guardado, 1);
    // Tempestade Elétrica: 3 marcas, e a descarga é na hora ao chegar no limite
    faz(&mut m, "fimCombate", json!({})); esc(&mut m, "alvoElemento", "Electro"); golpe(&mut m); assert_eq!(tipo(&m, "marcas").unwrap().guardado, 3); let (_, t, _) = golpe(&mut m); assert!(t.contains("em dobro")); assert!(tipo(&m, "marcas").is_none());
    // "2d6 Electro + 2d6 Imaginário": só a parte Electro dobra
    esc(&mut m, "arma", "Espadão"); esc(&mut m, "alvoElemento", "Nenhum"); for _ in 0..6 { golpe(&mut m); } esc(&mut m, "alvoElemento", "Imaginário"); assert!(golpe(&mut m).1.contains("em dobro: +12")); assert_eq!(tipo(&m, "marcas").unwrap().guardado, 2); assert!(tipo(&m, "impedimento").is_some()); drop(m); let _ = std::fs::remove_dir_all(d);
}
#[test]
fn cryo_e_geo() {
    let (mut m, d) = mesa("cryo"); esc(&mut m, "visao", "Cryo"); esc(&mut m, "alvoElemento", "Cryo"); assert!(!golpe(&mut m).1.contains("Dano Físico"), "só enquanto está ativo"); faz(&mut m, "fimCombate", json!({}));
    let antes = m.s.defesa; let md = m.sm.defesa; let n = m.s.nivel; m.dado = Dado { rolar: Box::new(|f| f) }; let x = faz(&mut m, "ativarVisao", json!({})); assert_eq!(x["x"]["placas"][0]["dano"], format!("+{}", 12 * n)); assert_eq!(m.s.defesa - antes, (12 * n) as f64); assert_eq!(m.sm.defesa, md); assert_eq!(m.p().elemento_proprio, "Cryo"); let mut m = reabre(m, &d);
    // 4d6 Cryo ganha 2d6 Físico; 3d4 ganha 1d4; no Catalizador os dados da arma também contam
    campo(&mut m, "dados", "3d8"); let (_, t, x) = golpe(&mut m); assert!(t.contains("Dano Físico: 2d6 (6, 6) = 12") && t.contains(" + 12 de Dano Físico"), "{t}"); assert!(x["linhas"][0]["grupos"].to_string().contains("Dano Físico")); esc(&mut m, "alvoElemento", "Electro"); assert!(golpe(&mut m).1.contains("Dano Físico: 1d4 (4) = 4")); esc(&mut m, "alvoElemento", "Imaginário"); assert!(golpe(&mut m).1.contains("Dano Físico: 1d6 (6) = 6")); esc(&mut m, "alvoElemento", "Nenhum"); assert!(!golpe(&mut m).1.contains("Dano Físico")); catalizador(&mut m); assert!(golpe(&mut m).1.contains("Dano Físico: 1d8 (8) = 8"));
    faz(&mut m, "tirarVisao", json!({})); assert_eq!(m.s.defesa, { let mut a = m.p().clone(); a.passiva = 0; nucleo::calc::com_bonus(&nucleo::calc::status(&a, &m.r, n), &a).defesa }); faz(&mut m, "tirarElemento", json!({})); assert_eq!(m.p().elemento_proprio, "");
    // Geo: o HP temporário é gasto antes da Vida; ao acabar, o dado extra acaba junto. Trocar de Visão tira tudo
    esc(&mut m, "visao", "Geo"); m.dado = Dado { rolar: Box::new(|f| f) }; faz(&mut m, "ativarVisao", json!({})); let (h, v) = (12 * n, m.vida()); faz(&mut m, "ajuste", json!({"alvo": "vida", "n": -5})); assert_eq!((m.p().passiva, m.vida()), (h - 5, v)); assert_eq!(m.p().elemento_proprio, "Geo"); assert!(golpe(&mut m).1.contains("Dano Físico")); faz(&mut m, "ajuste", json!({"alvo": "vida", "n": -h})); assert_eq!((m.p().passiva, m.vida()), (0, v - 5)); assert!(!golpe(&mut m).1.contains("Dano Físico"));
    faz(&mut m, "ativarVisao", json!({})); esc(&mut m, "visao", "Pyro"); assert_eq!((m.p().passiva, m.p().elemento_proprio.as_str()), (0, "")); assert!(m.api("ativarVisao", &json!({})).is_err()); drop(m); let _ = std::fs::remove_dir_all(d);
}
#[test]
fn as_outras() {
    let (mut m, d) = mesa("outras"); let n = m.s.nivel;
    // Imaginário: duas aplicações enchem, a terceira impede por 1d2 + 1
    esc(&mut m, "visao", "Imaginário"); for k in 1..=2 { golpe(&mut m); assert_eq!(m.p().visao_carga, k); assert!(tipo(&m, "impedimento").is_none()); } erra(&mut m); assert_eq!(m.p().visao_carga, 2); let x = golpe(&mut m).2; assert_eq!(x["notas"][0], "Impedimento: 1d2 (2) + 1 = 3. O alvo não pode agir por 3 turnos."); assert_eq!((m.p().visao_carga, tipo(&m, "impedimento").unwrap().turnos), (0, 3)); for k in [2, 1, 0] { faz(&mut m, "passarTurno", json!({})); assert_eq!(tipo(&m, "impedimento").map_or(0, |c| c.turnos), k); }
    // o número de turnos escrito na reação vale: "por 2 turnos" e "por 1d6 + 2 turnos"
    for (a, t) in [("Anemo", 2), ("Imaginário", 8)] { faz(&mut m, "fimCombate", json!({})); esc(&mut m, "alvoElemento", a); golpe(&mut m); assert_eq!(tipo(&m, "impedimento").unwrap().turnos, t, "{a}"); }
    // Anemo: só elementos naturais, com os efeitos que estão no alvo
    faz(&mut m, "fimCombate", json!({})); esc(&mut m, "visao", "Pyro"); esc(&mut m, "alvoElemento", "Dendro"); golpe(&mut m); esc(&mut m, "visao", "Anemo"); esc(&mut m, "alvoElemento", "Pyro"); assert_eq!(golpe(&mut m).2["notas"][0], "Espalhar: Pyro passa para todos ao redor do alvo, com Queimadura."); for a in ["Nenhum", "Anemo", "Quantum"] { esc(&mut m, "alvoElemento", a); assert_eq!(golpe(&mut m).2["notas"], json!([])); }
    // Dendro: metade da Maestria só quando há dano elemental
    esc(&mut m, "visao", "Dendro"); esc(&mut m, "alvoElemento", "Nenhum"); let meia = (m.s.maestria / 2.0).floor() as i32; assert!(!golpe(&mut m).1.contains("Afinidade")); esc(&mut m, "alvoElemento", "Pyro"); { let t = golpe(&mut m).1; assert!(t.contains(&format!("Afinidade Elemental: +{meia}")), "{meia} {t}"); } esc(&mut m, "alvoElemento", "Imaginário"); assert!(!golpe(&mut m).1.contains("Afinidade"), "reação sem dano"); esc(&mut m, "alvoElemento", "Nenhum"); catalizador(&mut m); let meia = (m.s.maestria / 2.0).floor() as i32; assert!(golpe(&mut m).1.contains(&format!("Afinidade Elemental: +{meia}")));
    // Hydro: a cada três habilidades; Maré Suprema ativa na hora
    esc(&mut m, "visao", "Hydro"); let i = m.r.habilidades.iter().position(|h| h.classe == m.p().classe).unwrap(); for k in 1..=6 { faz(&mut m, "encher", json!({"alvo": "energia"})); let x = faz(&mut m, "habilidade", json!({"i": i})); let l = x["x"]["notas"].as_array().unwrap(); if k % 3 == 0 { assert_eq!(l[0], format!("Inundar: 3d6 (6, 6, 6) × {n} do nível = {}. Cure um aliado à sua escolha.", 18 * n)); } else { assert!(l.is_empty()); } } assert_eq!(m.p().elemento_proprio, ""); esc(&mut m, "alvoElemento", "Hydro"); assert!(golpe(&mut m).2["notas"][0].as_str().unwrap().starts_with("Inundar: "));
    // Cryo e Geo: usar habilidade também aplica o elemento em si
    for v in ["Cryo", "Geo"] { esc(&mut m, "visao", v); faz(&mut m, "encher", json!({"alvo": "energia"})); faz(&mut m, "habilidade", json!({"i": i})); assert_eq!(m.p().elemento_proprio, v); } drop(m); let _ = std::fs::remove_dir_all(d);
}
/// Cryo e Geo: o Memosprite tem o mesmo elemento e a passiva ativa vale para ele, mesmo quando o usuário erra
#[test]
fn memosprite_com_cryo_e_geo() {
    let (mut m, d) = mesa("memo"); esc(&mut m, "classe", "Recordação"); campo(&mut m, "memoDados", "5d8");
    let placa = |x: &Value| x["placas"][1].clone(); let num = |p: &Value| p["dano"].as_str().unwrap().split(' ').next().unwrap().parse::<i32>().unwrap();
    for v in ["Cryo", "Geo"] {
        esc(&mut m, "visao", v); esc(&mut m, "alvoElemento", "Nenhum"); let sem = placa(&golpe(&mut m).2); assert!(!sem["texto"].as_str().unwrap().contains("Dano Físico"), "só com a passiva ativa"); faz(&mut m, "ativarVisao", json!({}));
        // 5d8 ganha 2d8; o Espadão do usuário continua sem dano do elemento
        let x = golpe(&mut m).2; let com = placa(&x); assert!(com["texto"].as_str().unwrap().contains("Dano Físico: 2d8 (8, 8) = 16"), "{com}"); assert_eq!(num(&com) - num(&sem), 16); assert!(!x["placas"][0]["texto"].as_str().unwrap().contains("Dano Físico")); assert!(x["linhas"][1]["grupos"].to_string().contains("Dano Físico"));
        // com reação, entram também os dados dela (3d6 em Geo + Geo, 4d6 Cryo em Cryo + Cryo)
        esc(&mut m, "alvoElemento", v); let n = if v == "Cryo" { "2d6 (6, 6) = 28" } else { "1d6 (6) = 22" }; let t = placa(&golpe(&mut m).2)["texto"].as_str().unwrap().to_string(); assert!(t.contains(&format!("2d8 (8, 8) + {n}")), "{t}");
        esc(&mut m, "alvoElemento", "Nenhum"); let mut k = 0; m.dado = Dado { rolar: Box::new(move |f| if f == 1000 { k += 1; if k == 4 { 1 } else { 1000 } } else { f }) }; campo(&mut m, "bonusPrecisao", "-100"); let x = faz(&mut m, "atacar", json!({}))["x"].clone(); campo(&mut m, "bonusPrecisao", "200"); assert_eq!((x["placas"][0]["acertou"].clone(), x["placas"][1]["acertou"].clone()), (json!(false), json!(true))); assert!(placa(&x)["texto"].as_str().unwrap().contains("Dano Físico"));
    }
    esc(&mut m, "visao", "Pyro"); assert!(!placa(&golpe(&mut m).2)["texto"].as_str().unwrap().contains("Dano Físico")); drop(m); let _ = std::fs::remove_dir_all(d);
}
/// Sobrecarga: gasta as marcas e soma 1d6 por marca, uma vez por ataque
#[test]
fn sobrecarga_gasta_as_marcas() {
    let (mut m, d) = mesa("sobre"); esc(&mut m, "visao", "Pyro"); esc(&mut m, "alvoElemento", "Electro"); let poe = |m: &mut Mesa, n: i32| for _ in 0..n { faz(m, "marcasAlvo", json!({"d": 1})); };
    let (base, t, _) = golpe(&mut m); assert!(!t.contains("Marcas"));
    for n in 1..=6 { poe(&mut m, n); let (x, t, v) = golpe(&mut m); assert_eq!(x, base + 6 * n); assert!(t.contains(&format!("Marcas Carregadas: {n}d6 (")) && t.contains(&format!("+ {} de Marcas Carregadas", 6 * n)), "{t}"); assert!(v["linhas"][0]["grupos"].to_string().contains("Marcas Carregadas")); assert!(tipo(&m, "marcas").is_none()); }
    poe(&mut m, 9); assert_eq!(m.marcas_alvo(), 6); for _ in 0..4 { faz(&mut m, "marcasAlvo", json!({"d": -1})); } assert_eq!(m.marcas_alvo(), 2);
    // errar não gasta; outra reação também não
    erra(&mut m); assert_eq!(m.marcas_alvo(), 2); esc(&mut m, "alvoElemento", "Hydro"); assert!(!golpe(&mut m).1.contains("Marcas")); assert_eq!(m.marcas_alvo(), 2); let v = faz(&mut m, "estado", json!({})); assert!(v["v"]["combate"]["marcasAlvo"].is_null());
    // com o Memosprite entra uma vez só: no ataque do usuário, ou no dele quando o usuário erra
    esc(&mut m, "alvoElemento", "Electro"); esc(&mut m, "classe", "Recordação"); let x = golpe(&mut m).2; let tem = |x: &Value, i: usize| x["placas"][i]["texto"].as_str().unwrap().contains("Marcas Carregadas: 2d6"); assert!(tem(&x, 0) && !tem(&x, 1));
    poe(&mut m, 2); let mut k = 0; m.dado = Dado { rolar: Box::new(move |f| if f == 1000 { k += 1; if k == 4 { 1 } else { 1000 } } else { f }) }; campo(&mut m, "bonusPrecisao", "-100"); let x = faz(&mut m, "atacar", json!({}))["x"].clone(); campo(&mut m, "bonusPrecisao", "200"); assert_eq!(x["placas"][0]["acertou"], false); assert!(tem(&x, 1)); assert_eq!(m.marcas_alvo(), 0);
    // Visão Electro num alvo com Pyro é a mesma reação
    let c = m.r.classes.iter().find(|c| *c != "Recordação").unwrap().clone(); esc(&mut m, "classe", &c); esc(&mut m, "visao", "Electro"); esc(&mut m, "alvoElemento", "Pyro"); poe(&mut m, 3); assert!(golpe(&mut m).1.contains("Marcas Carregadas: 3d6")); assert_eq!(m.marcas_alvo(), 0); drop(m); let _ = std::fs::remove_dir_all(d);
}
/// todos os Catalizadores batem com o elemento da Visão, inclusive no Estilhaçar; as outras armas, não
#[test]
fn catalizador_so_causa_dano_elemental() {
    let (mut m, d) = mesa("catal"); let cats: Vec<String> = m.r.armas.iter().filter(|a| a.contains("Cataliz")).cloned().collect(); assert_eq!(cats.len(), 3);
    let grupos = |x: &Value| x["linhas"][0]["grupos"].as_array().unwrap().iter().map(|g| (g["nome"].as_str().unwrap().to_string(), g["pecas"][0]["base"].as_str().unwrap().to_string())).collect::<Vec<_>>();
    // congela com Cryo num alvo com Hydro e, no turno seguinte, quebra com a Visão e a arma escolhidas
    let quebra = |m: &mut Mesa, arma: &str, v: &str, alvo: &str| { faz(m, "fimCombate", json!({})); esc(m, "arma", "Espadão"); esc(m, "visao", "Cryo"); esc(m, "alvoElemento", "Hydro"); golpe(m); m.dado = Dado { rolar: Box::new(|f| f) }; faz(m, "passarTurno", json!({})); esc(m, "arma", arma); esc(m, "visao", v); esc(m, "alvoElemento", alvo); golpe(m) };
    for c in &cats { for v in ["Pyro", "Cryo", "Geo", "Electro", "Hydro", "Anemo", "Dendro", "Quantum", "Imaginário"] {
        let (_, t, x) = quebra(&mut m, c, v, "Nenhum"); assert!(t.contains(&format!("\nDano {v}: ")) && t.contains(&format!("\nEstilhaçar ({v}): 2d6 (6, 6) + ")), "{c} {v}: {t}"); let cor = nucleo::calc::cor_elemento(v).to_string(); let g = grupos(&x); for n in [format!("Dano {v}"), "Estilhaçar".into()] { assert!(g.contains(&(n.clone(), cor.clone())), "{n}: {g:?}"); } } }
    let (_, t, _) = quebra(&mut m, "Espadão", "Pyro", "Nenhum"); assert!(t.contains("\nDano: ") && t.contains("\nEstilhaçar: 2d6"), "{t}");
    // Electro com 6 marcas: o Estilhaçar do Catalizador também é Dano Elétrico, então entra no dobro
    faz(&mut m, "fimCombate", json!({})); esc(&mut m, "arma", "Espadão"); esc(&mut m, "visao", "Cryo"); esc(&mut m, "alvoElemento", "Hydro"); golpe(&mut m); m.dado = Dado { rolar: Box::new(|f| f) }; faz(&mut m, "passarTurno", json!({})); for _ in 0..6 { faz(&mut m, "marcasAlvo", json!({"d": 1})); } esc(&mut m, "arma", &cats[0]); esc(&mut m, "visao", "Electro"); esc(&mut m, "alvoElemento", "Nenhum");
    let (x, t, _) = golpe(&mut m); let dobro: i32 = t.lines().find(|l| l.starts_with("Dano Elétrico em dobro: +")).unwrap().rsplit('+').next().unwrap().parse().unwrap(); assert_eq!(x, dobro * 2, "{t}"); drop(m); let _ = std::fs::remove_dir_all(d);
}

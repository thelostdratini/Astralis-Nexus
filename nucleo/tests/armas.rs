//! As passivas, os ataques especiais e a perícia Agilidade das sete armas, pela porta da tela.
use nucleo::{armas, calc, dado::Dado, Mesa};
use serde_json::{json, Value};
fn faz(m: &mut Mesa, n: &str, a: Value) -> Value { m.api(n, &a).unwrap_or_else(|e| panic!("{n}: {e}")) }
fn campo(m: &mut Mesa, c: &str, t: &str) { faz(m, "escrever", json!({"campo": c, "texto": t, "fim": true})); }
fn esc(m: &mut Mesa, c: &str, v: &str) { faz(m, "escolher", json!({"campo": c, "valor": v})); }
fn arma(m: &mut Mesa, t: &str) { let a = m.r.armas.iter().find(|a| armas::tipo(a) == t).unwrap().clone(); esc(m, "arma", &a); }
fn mesa(nome: &str) -> (Mesa, std::path::PathBuf) { let d = std::env::temp_dir().join(format!("astralis_arma_{nome}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let mut m = Mesa::abrir(&d, false).unwrap(); campo(&mut m, "bonusMaestria", "31"); campo(&mut m, "bonusAtaque", "17"); campo(&mut m, "alvoVida", "100000"); campo(&mut m, "alvoDesvio", "0"); esc(&mut m, "rank", "SSS"); esc(&mut m, "visao", "Hydro"); (m, d) }
/// `rol`: o que sai em cada d100 (em décimos); os outros dados tiram o máximo
fn ataca(m: &mut Mesa, modo: &str, rol: &[i32]) -> Value { let (r, mut n) = (rol.to_vec(), 0); m.dado = Dado { rolar: Box::new(move |f| if f == 1000 { n += 1; r[(n - 1).min(r.len() - 1)] } else { f }) }; faz(m, "atacar", json!({"modo": modo})) }
fn dano(v: &Value) -> i32 { v["x"]["placas"][0]["dano"].as_str().unwrap().split(' ').next().unwrap().parse().unwrap() }
fn texto(v: &Value) -> String { v["x"]["placas"][0]["texto"].as_str().unwrap().into() }

#[test]
fn passivas() {
    let (mut m, d) = mesa("passivas"); let quer = [("arco", 0.15, 0.1, 0.0, 0.0, 0.0), ("espada", 0.1, 0.0, 0.0, 0.0, 0.0), ("espadao", 0.0, 0.0, 0.0, 30.0, 0.0), ("lanca", 0.0, 0.0, 0.0, 0.0, 0.0), ("arcano", 0.15, 0.0, 0.0, 0.0, 0.0), ("conducao", 0.0, 0.0, 25.0, 0.0, 0.0), ("combate", 0.0, 0.0, 0.0, 0.0, 0.1)];
    assert_eq!(m.r.armas.len(), quer.len()); for a in m.r.armas.clone() { assert_ne!(armas::tipo(&a), "", "{a}"); }
    faz(&mut m, "zerarBonus", json!({}));
    for (t, precisao, critico, maestria, defesa, desvio) in quer {
        arma(&mut m, t); let puro = calc::status(m.p(), &m.r, m.s.nivel); let s = &m.s; for (a, b, c) in [(s.precisao, puro.precisao, precisao), (s.critico, puro.critico, critico), (s.maestria, puro.maestria, maestria), (s.defesa, puro.defesa, defesa), (s.desvio, puro.desvio, desvio), (s.ataque, puro.ataque, 0.0)] { assert!((a - b - c).abs() < 1e-9, "{t}: {a} {b} {c}"); } assert_eq!(m.sm, calc::memosprite(&puro), "não passa para o Memosprite");
        let v = faz(&mut m, "estado", json!({}))["v"]["efeitoArma"].clone(); assert!(!v["passivas"].as_array().unwrap().is_empty()); let c = t == "arcano" || t == "combate"; assert_eq!(v["condicao"] != "", c); assert_eq!(v["especial"].is_array(), ["arco", "arcano", "conducao"].contains(&t));
        if c { faz(&mut m, "armaCondicao", json!({"v": false})); assert_eq!((m.s.precisao, m.s.desvio), (puro.precisao, puro.desvio)); assert!(m.salvar()); let m2 = Mesa::abrir(&d, false).unwrap(); assert!(m2.p().arma_fora); faz(&mut m, "armaCondicao", json!({"v": true})); }
    } drop(m); let _ = std::fs::remove_dir_all(d);
}
#[test]
fn especiais() {
    let (mut m, d) = mesa("especiais"); campo(&mut m, "dados", "2d6"); campo(&mut m, "atri", "4");
    for (t, a, b) in [("arco", 1.0, 1.0), ("arcano", 0.0, 0.75), ("conducao", 0.0, 0.5)] {
        arma(&mut m, t); let certo = 16 + calc::arred(m.s.ataque * a) + calc::arred(m.s.maestria * b); for r in ["E", "SSS"] { esc(&mut m, "rank", r); let v = ataca(&mut m, "especial", &[1, 1000]); assert_eq!(dano(&v), certo, "{t} no Rank {r}: {}", texto(&v)); } assert!(texto(&ataca(&mut m, "especial", &[1, 1000])).contains("sem o Rank"));
        let v = ataca(&mut m, "especial", &[1, 1]); assert_eq!(dano(&v), calc::arred(certo as f64 * (1.0 + m.s.dano_critico)), "o crítico vale"); assert_eq!(v["x"]["notas"].as_array().unwrap().len(), (t != "arcano") as usize);
    }
    // Arco: só a Maestria do Ataque Extremo é Elemental, e ele aplica o efeito da Visão
    arma(&mut m, "arco"); esc(&mut m, "visao", "Electro"); for _ in 0..6 { ataca(&mut m, "especial", &[1, 1000]); } let v = ataca(&mut m, "especial", &[1, 1000]); assert!(texto(&v).contains(&format!("Dano Elétrico em dobro: +{}", calc::arred(m.s.maestria))), "{}", texto(&v)); esc(&mut m, "visao", "Dendro"); assert!(texto(&ataca(&mut m, "especial", &[1, 1000])).contains("Afinidade")); assert!(!texto(&ataca(&mut m, "", &[1, 1000])).contains("Afinidade"));
    for t in ["espada", "espadao", "lanca", "combate"] { arma(&mut m, t); assert!(m.api("atacar", &json!({"modo": "especial"})).is_err()); assert!(m.api("atacar", &json!({"modo": "reacao"})).is_err()); }
    esc(&mut m, "visao", "Hydro"); arma(&mut m, "combate"); let v = ataca(&mut m, "", &[1, 1000]); let n = dano(&v); assert_eq!(v["x"]["notas"][0], format!("Inimigos próximos: {} de dano em cada um (25% de {n}).", calc::arred(n as f64 / 4.0))); faz(&mut m, "armaCondicao", json!({"v": false})); assert_eq!(ataca(&mut m, "", &[1, 1000])["x"]["notas"], json!([])); drop(m); let _ = std::fs::remove_dir_all(d);
}
#[test]
fn lanca_e_espadao() {
    let (mut m, d) = mesa("lanca"); arma(&mut m, "lanca"); let base = m.s.precisao;
    for k in [1, 2, 3, 4, 4] { ataca(&mut m, "", &[1, 1000]); assert_eq!(m.p().arma_seguidos, k); assert!((m.s.precisao - base - 0.05 * k as f64).abs() < 1e-9); } assert!(m.salvar()); assert_eq!(Mesa::abrir(&d, false).unwrap().p().arma_seguidos, 4);
    ataca(&mut m, "", &[1000]); assert_eq!((m.p().arma_seguidos, m.s.precisao), (0, base)); ataca(&mut m, "", &[1, 1000]); faz(&mut m, "trocarAlvo", json!({})); assert_eq!(m.p().arma_seguidos, 0); ataca(&mut m, "", &[1, 1000]); campo(&mut m, "alvoVida", "1"); ataca(&mut m, "", &[1, 1000]); assert_eq!(m.p().arma_seguidos, 0, "o alvo caiu"); campo(&mut m, "alvoVida", "100000");
    // Espadão: a reação só existe depois de um erro, acerta sem rolar, sem crítico e com metade de tudo
    arma(&mut m, "espadao"); let cheio = { let v = ataca(&mut m, "", &[1, 1000]); assert_eq!(v["v"]["efeitoArma"]["reage"], false); dano(&v) }; let v = ataca(&mut m, "", &[1000]); assert_eq!(v["v"]["efeitoArma"]["reage"], true); let antes = m.p().alvo_vida; let v = ataca(&mut m, "reacao", &[1]); let t = texto(&v); assert_eq!(dano(&v), calc::arred(cheio as f64 / 2.0), "{t}"); assert_eq!(antes - m.p().alvo_vida, dano(&v)); assert!(t.contains(&format!("Metade do dano: {cheio} ÷ 2")) && !t.contains("2ª rolagem")); assert!(m.api("atacar", &json!({"modo": "reacao"})).is_err(), "uma vez por erro");
    // com reação elemental guardada, metade também; o Memosprite não ataca de novo, e o efeito da rodada não entra duas vezes
    esc(&mut m, "visao", "Pyro"); esc(&mut m, "alvoElemento", "Quantum"); ataca(&mut m, "", &[1000]); let v = ataca(&mut m, "reacao", &[1]); let r = 24 + calc::arred(m.s.maestria * 0.75); let g = m.p().alvo_efeitos.iter().find(|c| c.e("adiado")).unwrap().guardado; assert_eq!(g, calc::arred(r as f64 / 2.0)); assert!(texto(&v).contains(&format!("{g} da reação ficam guardados")));
    faz(&mut m, "fimCombate", json!({})); esc(&mut m, "alvoElemento", "Nenhum"); esc(&mut m, "classe", "Recordação"); let v = ataca(&mut m, "", &[1000, 1, 1000]); assert_eq!((v["x"]["placas"][0]["acertou"].clone(), v["x"]["placas"][1]["acertou"].clone()), (json!(false), json!(true))); let q = |m: &Mesa| m.p().alvo_efeitos.iter().find(|c| c.e("queimado")).map_or(0, |c| c.guardado); assert_eq!(q(&m), 1); let v = ataca(&mut m, "reacao", &[1]); assert_eq!(v["x"]["placas"].as_array().unwrap().len(), 1); assert_eq!(q(&m), 1); drop(m); let _ = std::fs::remove_dir_all(d);
}
#[test]
fn agilidade() {
    let (mut m, d) = mesa("agil"); arma(&mut m, "espada"); let sobe = |m: &mut Mesa, d: i32| m.api("agilidade", &json!({"d": d}));
    // gasta só o EXP de habilidades: o XP do personagem não conta nem muda
    faz(&mut m, "xp", json!({"n": 250})); faz(&mut m, "expHab", json!({"n": 99})); assert!(sobe(&mut m, 1).unwrap_err().contains("Faltam 1 "));
    faz(&mut m, "expHab", json!({"n": 51})); assert!(sobe(&mut m, 1).is_ok()); assert_eq!((m.s.nivel, m.p().xp, m.p().exp_hab, m.p().agilidade, armas::ataques(m.p())), (2, 250, 50, 1, 1)); assert!(sobe(&mut m, -1).is_ok()); assert_eq!((m.p().exp_hab, m.p().agilidade), (150, 0)); assert!(sobe(&mut m, -1).is_err());
    faz(&mut m, "expHab", json!({"n": 1_000_000})); for k in 1..=15 { assert!(sobe(&mut m, 1).is_ok()); assert_eq!(armas::ataques(m.p()), 1 + k / 5); } let xp = m.p().exp_hab; assert!(sobe(&mut m, 1).is_err()); assert_eq!(m.p().exp_hab, xp); assert_eq!(m.agilidade_texto(), "Nível 3, o máximo"); assert!(m.salvar()); assert_eq!(Mesa::abrir(&d, false).unwrap().p().agilidade, 15);
    // só vale com Espada, Lança e Catalizador de Combate, e não se perde ao trocar de arma
    for (t, n) in [("arco", 1), ("espadao", 1), ("arcano", 1), ("conducao", 1), ("lanca", 4), ("combate", 4), ("espada", 4)] { arma(&mut m, t); assert_eq!(armas::ataques(m.p()), n, "{t}"); } drop(m); let _ = std::fs::remove_dir_all(d);
}

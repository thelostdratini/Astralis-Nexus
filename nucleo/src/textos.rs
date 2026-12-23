//! Números como a ficha mostra: vírgula, sem casas à toa.
use crate::calc::arred;

fn casas(v: f64, n: i32) -> String {
    let m = 10f64.powi(n); let r = (v * m).round_ties_even() / m; let mut s = format!("{:.*}", n as usize, r);
    if s.contains('.') { s = s.trim_end_matches('0').trim_end_matches('.').to_string(); }
    if s == "-0" { s = "0".into(); } s.replace('.', ",")
}
pub fn nm(v: f64) -> String { casas(v, 2) }
pub fn nm4(v: f64) -> String { casas(v, 4) }
pub fn pc(v: f64) -> String { casas(v * 100.0, 2) + "%" }
/// porcentagem inteira: 5 ou mais sobe, menos de 5 desce
pub fn pci(v: f64) -> String { format!("{}%", arred(v * 100.0)) }
/// 1.250.000
pub fn mil(v: i64) -> String {
    let d = v.abs().to_string(); let mut s = String::new();
    for (i, c) in d.chars().enumerate() { if i > 0 && (d.len() - i) % 3 == 0 { s.push('.'); } s.push(c); }
    if v < 0 { format!("-{s}") } else { s }
}
/// só na tela: rolagem e chance viram inteiros e a conta usa o valor exato.
/// No empate por arredondamento o número mostrado acompanha o resultado: quem errou nunca aparece com "igual ou menos".
pub fn inteiros(tirou: f64, chance: f64, passou: bool) -> (i32, i32) {
    let mut t = arred(tirou).clamp(1, 100); let mut c = arred(chance * 100.0).clamp(0, 100);
    if passou { c = c.max(1); t = t.min(c); } else { c = c.min(99); if t <= c { t = c + 1; } }
    (t, c)
}
/// última linha do resultado: quanto sobrou no acerto ou faltou no erro
pub fn margem(tirou: i32, precisava: i32, acertou: bool) -> String {
    let n = (precisava - tirou).abs();
    match (acertou, n) { (true, 0) => "Acertou no limite, sem sobra.".into(), (true, _) => format!("Acertou com {n} de sobra."), (false, 1) => "Errou: faltou 1.".into(), _ => format!("Errou: faltaram {n}.") }
}

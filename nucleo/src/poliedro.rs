//! Corpos dos dados: as faces saem dos vértices, cada uma com seu eixo "para cima" para o número ficar em pé.
use serde_json::{json, Value};
type V3 = [f64; 3];
fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V3, k: f64) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }
fn soma(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn cruz(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn tam(a: V3) -> f64 { dot(a, a).sqrt() }
fn uni(a: V3) -> V3 { mul(a, 1.0 / tam(a)) }

/// v: cantos, n: para fora, u e cima: eixos do número, c: centro, plano: cantos na figura da face (0 a 1), dentro: espaço livre para o número, viz: faces vizinhas
#[derive(Clone, Debug)]
pub struct Face { pub v: Vec<V3>, pub n: V3, pub u: V3, pub cima: V3, pub c: V3, pub dentro: f64, pub raio: f64, pub viz: Vec<usize> }

/// d100 usa o corpo do d10
pub fn corpo(lados: i32) -> i32 { match lados { ..=4 => 4, 5..=6 => 6, 7..=8 => 8, 9..=10 => 10, 11..=12 => 12, 13..=20 => 20, _ => 10 } }

fn vertices(t: i32) -> Vec<V3> {
    let f = (1.0 + 5f64.sqrt()) / 2.0; let s = [-1.0, 1.0]; let mut r: Vec<V3> = Vec::new(); let pi5 = std::f64::consts::PI / 5.0;
    if t == 4 { r = vec![[1.0, 1.0, 1.0], [1.0, -1.0, -1.0], [-1.0, 1.0, -1.0], [-1.0, -1.0, 1.0]]; }
    if t == 6 || t == 12 { for a in s { for b in s { for c in s { r.push([a, b, c]); } } } }
    if t == 8 { for a in s { r.extend([[a, 0.0, 0.0], [0.0, a, 0.0], [0.0, 0.0, a]]); } }
    if t == 10 { let c = (1.0 - pi5.cos()) / (1.0 + pi5.cos()); r.extend([[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]]); for k in 0..10 { let a = k as f64 * pi5; r.push([a.cos(), a.sin(), if k % 2 == 0 { c } else { -c }]); } }
    if t == 12 { for a in s { for b in s { r.extend([[0.0, a / f, b * f], [a / f, b * f, 0.0], [a * f, 0.0, b / f]]); } } }
    if t == 20 { for a in s { for b in s { r.extend([[0.0, a, b * f], [a, b * f, 0.0], [a * f, 0.0, b]]); } } }
    let m = r.iter().map(|p| tam(*p)).fold(0.0, f64::max); r.iter().map(|p| mul(*p, 1.0 / m)).collect()
}
pub fn faces(t: i32) -> Vec<Face> {
    let v = vertices(t); let mut fs: Vec<Face> = Vec::new();
    for i in 0..v.len() { for j in i + 1..v.len() { for k in j + 1..v.len() {
        let n = cruz(sub(v[j], v[i]), sub(v[k], v[i])); if tam(n) < 1e-6 { continue; } let mut n = uni(n); let mut d = dot(n, v[i]); if d < 0.0 { n = mul(n, -1.0); d = -d; }
        if v.iter().any(|p| dot(n, *p) > d + 1e-6) || fs.iter().any(|f| dot(f.n, n) > 1.0 - 1e-6) { continue; }
        fs.push(nova(v.iter().copied().filter(|p| dot(n, *p) > d - 1e-6).collect(), n));
    } } }
    let viz: Vec<Vec<usize>> = (0..fs.len()).map(|i| (0..fs.len()).filter(|&j| j != i && fs[i].v.iter().filter(|a| fs[j].v.iter().any(|b| tam(sub(**a, *b)) < 1e-6)).count() == 2).collect()).collect();
    for (f, z) in fs.iter_mut().zip(viz) { f.viz = z; } fs
}
fn nova(mut p: Vec<V3>, n: V3) -> Face {
    let c = mul(p.iter().copied().fold([0.0; 3], soma), 1.0 / p.len() as f64); let raio = p.iter().map(|x| tam(sub(*x, c))).fold(0.0, f64::max);
    let longe = *p.iter().find(|x| tam(sub(**x, c)) > raio - 1e-9).unwrap(); let mut cima = uni(sub(longe, c)); let mut u = cruz(cima, n);
    if p.len() == 4 && p.iter().all(|x| (tam(sub(*x, c)) - raio).abs() < 1e-6) { cima = uni(soma(cima, u)); u = cruz(cima, n); } // quadrado: número alinhado ao lado
    let ang = |x: &V3| dot(sub(*x, c), cima).atan2(dot(sub(*x, c), u)); p.sort_by(|a, b| ang(a).total_cmp(&ang(b)));
    let dentro = (0..p.len()).map(|i| { let a = p[i]; let b = p[(i + 1) % p.len()]; tam(cruz(sub(b, a), sub(c, a))) / tam(sub(b, a)) }).fold(f64::MAX, f64::min);
    Face { v: p, n, u, cima, c, dentro, raio, viz: Vec::new() }
}
/// os seis corpos, para a tela desenhar
pub fn todos() -> Value {
    let m: serde_json::Map<String, Value> = [4, 6, 8, 10, 12, 20].iter().map(|&t| (t.to_string(), Value::Array(faces(t).iter().map(|f| json!({"v": f.v, "n": f.n, "u": f.u, "cima": f.cima, "c": f.c, "dentro": f.dentro, "raio": f.raio, "viz": f.viz})).collect()))).collect();
    Value::Object(m)
}

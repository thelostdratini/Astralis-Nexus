//! Som sintetizado de dados numa mesa de madeira: estalo do plástico + ressonância do tampo.
use rand::{rngs::StdRng, Rng, SeedableRng};
pub const TAXA: usize = 44100;
/// nove batidas, da mais grave (0,78) à mais aguda (1,22)
fn golpe(tom: f64, r: &mut StdRng) -> Vec<f64> {
    let n = TAXA * 22 / 100; let mut s = vec![0.0; n]; let (mut lento, mut antes) = (0.0, 0.0);
    let fr = [2150.0 * tom, 3480.0 * tom, 5200.0 * tom, 185.0, 412.0 * (0.9 + 0.1 * tom), 790.0 * (0.85 + 0.15 * tom)]; let dec = [0.014, 0.008, 0.004, 0.046, 0.030, 0.017]; let vol = [0.34, 0.22, 0.12, 0.60, 0.42, 0.26];
    for (i, x) in s.iter_mut().enumerate() {
        let t = i as f64 / TAXA as f64; let ruido = r.gen::<f64>() * 2.0 - 1.0; let agudo = ruido - antes; antes = ruido; lento += (ruido - lento) * 0.09;
        let mut v = agudo * 0.42 * (-t / 0.0022f64).exp() + lento * 1.5 * (-t / 0.018f64).exp();
        for k in 0..6 { v += vol[k] * (2.0 * std::f64::consts::PI * fr[k] * t).sin() * (-t / dec[k] as f64).exp(); } *x = v * (t / 0.0004).min(1.0);
    }
    let (e1, e2) = (TAXA * 11 / 1000, TAXA * 24 / 1000); (0..n).map(|i| s[i] + if i >= e1 { s[i - e1] * 0.16 } else { 0.0 } + if i >= e2 { s[i - e2] * 0.08 } else { 0.0 }).collect()
}
fn wav(s: &[f64]) -> Vec<u8> {
    let n = (s.len() * 2) as u32; let mut w = Vec::with_capacity(44 + n as usize); let t = TAXA as u32;
    w.extend(b"RIFF"); w.extend((36 + n).to_le_bytes()); w.extend(b"WAVEfmt "); w.extend(16u32.to_le_bytes()); w.extend(1u16.to_le_bytes()); w.extend(1u16.to_le_bytes()); w.extend(t.to_le_bytes()); w.extend((t * 2).to_le_bytes()); w.extend(2u16.to_le_bytes()); w.extend(16u16.to_le_bytes()); w.extend(b"data"); w.extend(n.to_le_bytes());
    for v in s { w.extend((((v * 0.62).tanh() * 0.8 * 32767.0) as i16).to_le_bytes()); } w
}
pub fn batidas() -> Vec<Vec<u8>> { let mut r = StdRng::seed_from_u64(7); (0..9).map(|i| wav(&golpe(0.78 + i as f64 * 0.055, &mut r))).collect() }

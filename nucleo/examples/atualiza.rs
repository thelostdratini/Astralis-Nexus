//! Teste do atualizador com a release de verdade: rode uma cópia deste programa numa pasta vazia; ele se troca pelo publicado.
fn main() {
    #[cfg(windows)]
    { let n = nucleo::atualizacao::procurar_desde("1.0").unwrap().expect("devia haver versão nova"); let mut ruim = n.clone(); ruim.sha = "0".repeat(64); println!("arquivo errado: {:?}", nucleo::atualizacao::instalar(&ruim)); println!("{} {:?}", n.versao, nucleo::atualizacao::instalar(&n)); }
}

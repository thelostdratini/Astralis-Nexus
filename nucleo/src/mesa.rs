//! O estado do programa aberto e tudo o que dá para fazer com ele.
use crate::calc::{self, arred, lim, Status};
use crate::dado::{self, Dado, Golpe, Rolagem};
use crate::loja::{Anotado, Artefato, Config, Loja, NivelXp, Personagem};
use crate::regras::{self, Reacao, Regras};
use crate::textos::{inteiros, margem, mil, nm, nm4};
use crate::{turnos, atualizacao, poliedro, som, troca, visao};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

/// o disco: quem grava segura esta trava; dentro dela fica o resultado da última gravação feita ao fundo
type Disco = Arc<Mutex<Option<Result<(), String>>>>;
fn trava<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

pub struct Linha { pub n: u64, pub hora: String, pub titulo: String, pub det: String }

pub struct Mesa {
    pub loja: Loja, pub cfg: Config, pub r: Regras, pub lista: Vec<Personagem>, pub i: usize, pub dado: Dado,
    /// status com bônus, status puro do Memosprite
    pub s: Status, pub sm: Status,
    pub log: Vec<Linha>, conta: u64, pub avisos: Vec<String>, pub erro_salvar: Option<String>, sujo: Option<Instant>, disco: Disco, hora: String,
    /// como estava antes de "Todos os artefatos": dono, resultado e as peças
    set_antes: Option<(String, [Artefato; 5], [Artefato; 5])>, nova: Option<atualizacao::Nova>, pub celular: bool,
}

/// limites e formato de cada campo de número
pub struct Campo { pub min: f64, pub max: f64, pub pct: bool, pub inteiro: bool, pub milhar: bool }
const fn campo(min: f64, max: f64) -> Campo { Campo { min, max, pct: false, inteiro: false, milhar: false } }
const fn pct(min: f64, max: f64) -> Campo { Campo { pct: true, ..campo(min, max) } }
const fn int(min: f64, max: f64) -> Campo { Campo { inteiro: true, ..campo(min, max) } }
impl Campo {
    pub fn texto(&self, v: f64) -> String { if self.milhar { mil(v as i64) } else { nm4(v * if self.pct { 100.0 } else { 1.0 }) } }
    pub fn dica(&self) -> String { let k = if self.pct { 100.0 } else { 1.0 }; format!("De {} a {}{}", nm(self.min * k), nm(self.max * k), if self.pct { " (em %)" } else { "" }) }
    fn ler(&self, t: &str) -> Option<f64> {
        let t = t.trim(); let t = if self.milhar { t.replace('.', "") } else { t.trim_end_matches('%').trim().replace(',', ".") };
        if t.is_empty() || !t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+')) { return None; }
        let mut v: f64 = t.parse().ok()?; if self.inteiro && v != v.floor() { return None; } if self.pct { v /= 100.0; }
        (v >= self.min - 1e-12 && v <= self.max + 1e-12).then_some(v)
    }
}

fn txt<'a>(a: &'a Value, k: &str) -> Result<&'a str, String> { a[k].as_str().ok_or_else(|| format!("Faltou {k}.")) }
fn num(a: &Value, k: &str) -> Result<i64, String> { a[k].as_i64().ok_or_else(|| format!("Faltou {k}.")) }
fn indice(a: &Value, k: &str, n: usize) -> Result<usize, String> { a[k].as_u64().map(|v| v as usize).filter(|v| *v < n).ok_or_else(|| format!("{k} fora da lista.")) }

impl Mesa {
    pub fn abrir(pasta: &Path, celular: bool) -> Result<Mesa, String> {
        let loja = Loja::nova(pasta).map_err(|e| format!("Não consegui usar a pasta {}.\n{e}", pasta.display()))?; let (mut cfg, mut lista, mut avisos) = loja.abrir();
        let originais = || Regras::de_texto(regras::ORIGINAIS).expect("regras originais");
        let r = match &cfg.regras { None => originais(), Some(t) => Regras::de_texto(t).unwrap_or_else(|_| { avisos.push("As regras importadas estavam com problema. Voltei às regras originais.".into()); originais() }) };
        if avisos.iter().any(|a| a.starts_with("As regras")) { cfg.regras = None; }
        if lista.is_empty() { lista.push(novo(&r)); } for p in &mut lista { ajustar(p, &r); }
        let i = lista.iter().position(|p| p.id == cfg.ultimo_id).unwrap_or(0);
        let mut m = Mesa { loja, cfg, r, lista, i, dado: Dado::default(), s: Status::default(), sm: Status::default(), log: Vec::new(), conta: 0, avisos, erro_salvar: None, sujo: None, disco: Disco::default(), hora: String::new(), set_antes: None, nova: None, celular };
        m.calcular(); Ok(m)
    }
    pub fn p(&self) -> &Personagem { &self.lista[self.i] }
    fn pm(&mut self) -> &mut Personagem { &mut self.lista[self.i] }
    pub fn nome_de(p: &Personagem) -> String { let n = p.nome.trim(); if n.is_empty() { "Sem nome".into() } else { n.into() } }
    pub fn nome_memo(&self) -> String { let n = self.p().memo_nome.trim(); if n.is_empty() { "Memosprite".into() } else { n.into() } }
    pub fn tem_memo(&self) -> bool { self.p().classe == "Recordação" }
    pub fn escala(&self) -> f64 { self.r.escala.get(&self.p().rank).copied().unwrap_or(0.0) }
    pub fn vida(&self) -> i32 { self.s.vida_max() - self.p().vida_perdida }
    pub fn energia(&self) -> i32 { self.s.energia_max() - self.p().energia_gasta }
    pub fn vida_memo(&self) -> i32 { self.sm.vida_max() - self.p().memo_vida_perdida }
    pub fn pontos(&self) -> i32 { calc::pontos(&self.cfg.niveis, self.s.nivel, self.p(), self.cfg.pontos_iniciais) }
    pub fn reacao(&self) -> Option<&Reacao> { let p = self.p(); if p.alvo_elemento.is_empty() { None } else { self.r.achar(&regras::elem(&p.visao), &p.alvo_elemento) } }
    pub fn pode_desfazer_set(&self) -> bool { self.set_antes.as_ref().is_some_and(|(id, depois, _)| *id == self.p().id && *depois == self.p().artefatos) }

    fn calcular(&mut self) {
        let p = &self.lista[self.i]; let puro = calc::status(p, &self.r, calc::nivel(&self.cfg.niveis, p.xp)); self.s = calc::com_bonus(&puro, p); self.sm = calc::memosprite(&puro);
        let (v, e, m) = (self.s.vida_max(), self.s.energia_max(), self.sm.vida_max()); let p = self.pm();
        p.vida_perdida = lim(p.vida_perdida, 0, v.max(0)); p.energia_gasta = lim(p.energia_gasta, 0, e.max(0)); p.memo_vida_perdida = lim(p.memo_vida_perdida, 0, m.max(0));
    }
    fn mudou(&mut self) { self.calcular(); self.sujo.get_or_insert_with(Instant::now); }
    fn anotar(&mut self, titulo: String, det: String) { self.conta += 1; self.log.insert(0, Linha { n: self.conta, hora: self.hora.clone(), titulo, det }); self.log.truncate(60); }

    // ---- salvar
    pub fn salvar(&mut self) -> bool {
        self.cfg.ultimo_id = self.p().id.clone(); let disco = self.disco.clone(); let mut d = trava(&disco); *d = None;
        match Loja::gravar_tudo(&self.loja.preparar(self.p(), &self.cfg)) { Ok(()) => { self.sujo = None; self.erro_salvar = None; true } Err(e) => { self.sujo = None; self.erro_salvar = Some(format!("Não consegui salvar em {}.\n{e}", self.loja.pasta.display())); false } }
    }
    /// chamado de tempos em tempos: salva meio segundo depois da primeira mudança
    /// a ficha é copiada num instante e o disco trabalha com o programa já solto; as gravações saem sempre na ordem
    pub fn salvar_se_mudou(m: &Mutex<Mesa>) {
        let mut s = trava(m); if !s.sujo.is_some_and(|t| t.elapsed().as_millis() >= 500) { return; }
        s.cfg.ultimo_id = s.p().id.clone(); let (l, onde, disco) = (s.loja.preparar(s.p(), &s.cfg), s.loja.pasta.clone(), s.disco.clone()); let mut d = trava(&disco); s.sujo = None; drop(s);
        *d = Some(Loja::gravar_tudo(&l).map_err(|e| format!("Não consegui salvar em {}.\n{e}", onde.display())));
    }
    fn colher(&mut self, r: Option<Result<(), String>>) { if let Some(r) = r { self.erro_salvar = r.err(); } }
    /// espera a gravação em andamento, se houver, antes de responder
    pub fn salvar_pendente(&mut self) -> bool { let r = trava(&self.disco).take(); self.colher(r); self.sujo.is_none() && self.erro_salvar.is_none() || self.salvar() }
    fn exigir_salvo(&mut self) -> Result<(), String> { if self.salvar_pendente() { Ok(()) } else { Err(self.erro_salvar.clone().unwrap_or_default()) } }

    // ---- campos de número
    pub fn campo(&self, nome: &str) -> Option<(Campo, f64)> {
        let p = self.p(); let (n, k) = match nome.split_once('.') { Some((n, k)) => (n, k.parse::<usize>().ok()?), None => (nome, 0) };
        const B: Campo = campo(-9999.0, 99999.0); const BP: Campo = pct(-1.0, 5.0);
        Some(match n {
            "atributo" => (int(1.0, 40.0), *p.atributos.get(k)? as f64), "atri" => (campo(0.0, 9999.0), p.atri),
            "alvoDesvio" => (pct(0.0, 1.0), p.alvo_desvio), "alvoVida" => (int(0.0, 9999999.0), p.alvo_vida as f64), "alvoVidaMax" => (int(0.0, 9999999.0), p.alvo_vida_max as f64),
            "bonusAtaque" => (B, p.bonus_ataque), "bonusMaestria" => (B, p.bonus_maestria), "bonusDefesa" => (B, p.bonus_defesa),
            "bonusPrecisao" => (BP, p.bonus_precisao), "bonusCritico" => (BP, p.bonus_critico), "bonusDesvio" => (BP, p.bonus_desvio), "bonusDanoCritico" => (BP, p.bonus_dano_critico), "bonusDano" => (BP, p.bonus_dano),
            "artTotal" => (int(0.0, 9999.0), p.artefatos.get(k)?.total as f64), "itemQtd" => (int(0.0, 999999.0), p.itens.iter().find(|x| x.num == k)?.quantidade as f64), "pontosIniciais" => (int(0.0, 1000.0), self.cfg.pontos_iniciais as f64),
            "nivelXp" => (Campo { milhar: true, ..int(0.0, 1e8) }, self.cfg.niveis.get(k)?.xp as f64), "nivelPontos" => (int(0.0, 1000.0), self.cfg.niveis.get(k)?.pontos as f64),
            _ => return None,
        })
    }
    fn gravar_numero(&mut self, nome: &str, v: f64) {
        let (n, k) = match nome.split_once('.') { Some((n, k)) => (n, k.parse::<usize>().unwrap_or(0)), None => (nome, 0) }; let i = v as i32;
        match n { "pontosIniciais" => self.cfg.pontos_iniciais = i, "nivelXp" => self.cfg.niveis[k].xp = i, "nivelPontos" => self.cfg.niveis[k].pontos = i, _ => { let p = self.pm(); match n {
            "atributo" => p.atributos[k] = i, "atri" => p.atri = v, "alvoDesvio" => p.alvo_desvio = v, "alvoVida" => { p.alvo_vida = i; p.alvo_vida_max = if p.alvo_efeitos.is_empty() { i } else { p.alvo_vida_max.max(i) }; } "alvoVidaMax" => p.alvo_vida_max = i, "artTotal" => p.artefatos[k].total = i, "itemQtd" => if let Some(x) = p.itens.iter_mut().find(|x| x.num == k) { x.quantidade = i },
            "bonusAtaque" => p.bonus_ataque = v, "bonusMaestria" => p.bonus_maestria = v, "bonusDefesa" => p.bonus_defesa = v, "bonusPrecisao" => p.bonus_precisao = v, "bonusCritico" => p.bonus_critico = v, "bonusDesvio" => p.bonus_desvio = v, "bonusDanoCritico" => p.bonus_dano_critico = v, "bonusDano" => p.bonus_dano = v, _ => {} } } }
        self.mudou();
    }
    fn texto_mut(&mut self, nome: &str) -> Option<&mut String> { let p = self.pm(); Some(match nome { "nome" => &mut p.nome, "titulo" => &mut p.titulo, "idade" => &mut p.idade, "altura" => &mut p.altura, "anotacoes" => &mut p.anotacoes, "armaDescricao" => &mut p.arma_descricao, "memoNome" => &mut p.memo_nome, "dados" => &mut p.dados, "memoDados" => &mut p.memo_dados, _ => {
        let (n, k) = nome.split_once('.')?; let k: usize = k.parse().ok()?; let l = if n.starts_with("hab") { &mut p.personalizadas } else { &mut p.itens }; let x = l.iter_mut().find(|x| x.num == k)?;
        match n { "habNome" | "itemNome" => &mut x.nome, "habDescricao" | "itemDescricao" => &mut x.descricao, _ => return None }
    } }) }
    fn imagem_mut(&mut self, nome: &str) -> Option<&mut String> { let p = self.pm(); Some(match nome { "retrato" => &mut p.retrato, "arma" => &mut p.arma_imagem, "memo" => &mut p.memo_imagem, _ => p.set_imagens.get_mut(nome.strip_prefix("set.")?.parse::<usize>().ok()?)? }) }

    /// escreve num campo; Ok(false) quando o texto ainda não vale e o campo fica vermelho. `fim`: a pessoa saiu do campo, e vazio vale zero
    fn escrever(&mut self, nome: &str, t: &str, fim: bool) -> Result<bool, String> {
        if let Some((c, atual)) = self.campo(nome) {
            let v = if fim && t.trim().is_empty() { Some(c.min.max(0.0)) } else { c.ler(t) };
            if let Some(v) = v { if (v - atual).abs() > 1e-9 { self.gravar_numero(nome, v); } } return Ok(v.is_some());
        }
        if nome == "dados" || nome == "memoDados" { let t = if fim && t.trim().is_empty() { "0" } else { t }; if !dado::valido(t) { return Ok(false); } }
        let c = self.texto_mut(nome).ok_or("Campo desconhecido.")?; if c != t && !(fim && t.trim().is_empty() && matches!(nome, "dados" | "memoDados")) { *c = t.chars().take(20000).collect(); self.mudou(); } else if fim && t.trim().is_empty() && matches!(nome, "dados" | "memoDados") && c != "0" { *c = "0".into(); self.mudou(); }
        Ok(true)
    }
    fn escolher(&mut self, nome: &str, v: &str) -> Result<(), String> {
        let (r, ok) = (&self.r, |l: &[String]| l.iter().any(|x| x == v));
        let vale = match nome { "arma" => ok(&r.armas), "classe" => ok(&r.classes), "visao" => ok(&r.visoes), "rank" => ok(&r.ranks), "sexo" => ["Masculino", "Feminino"].contains(&v), "alvoElemento" => v == "Nenhum" || ok(&r.elementos), "tipoDano" => calc::TIPOS_DANO.contains(&v), _ => false };
        if !vale { return Err("Essa opção não existe.".into()); }
        let da_arma = r.status_arma.get(&self.p().arma).is_some_and(|x| x == v); let p = self.pm(); let v = v.to_string();
        match nome { "arma" => { if p.arma != v { p.arma = v; p.status_dano.clear(); } } "classe" => p.classe = v, "visao" => p.visao = v, "rank" => p.rank = v, "sexo" => p.sexo = v, "alvoElemento" => p.alvo_elemento = if v == "Nenhum" { String::new() } else { v }, _ => p.status_dano = if da_arma { String::new() } else { v } }
        self.mudou(); Ok(())
    }

    // ---- combate
    fn atacar(&mut self) -> Value {
        let p = self.lista[self.i].clone(); let esc = self.escala(); let re = self.reacao().cloned(); let (nome, memo) = (Self::nome_de(&p), self.nome_memo());
        let g = self.dado.atacar(&self.s, &calc::dados_arma(&p), esc, p.alvo_desvio, p.bonus_dano, re.as_ref().map(|x| (x, self.s.maestria)), false);
        let h = (self.tem_memo() && p.memo_ataca && self.vida_memo() > 0).then(|| self.dado.atacar(&self.sm, &calc::dados_memo(&p), esc, p.alvo_desvio, 0.0, re.as_ref().map(|x| (x, self.s.maestria)), g.acertou));
        let mut linhas = vec![json!({"nome": if h.is_some() { nome.as_str() } else { "" }, "grupos": self.etapas(&g)})]; let mut placas = vec![self.mostrar(&nome, &g)]; let mut total = if g.acertou { g.soma() } else { 0 };
        if let Some(h) = &h { linhas.push(json!({"nome": memo, "grupos": self.etapas(h)})); placas.push(self.mostrar(&memo, h)); total += if h.acertou { h.soma() } else { 0 }; }
        // o que a reação causa nos turnos seguintes entra uma vez por rodada, venha do usuário ou do Memosprite, sempre com a Maestria do usuário
        if let Some(x) = re.as_ref().filter(|_| g.acertou || h.as_ref().is_some_and(|h| h.acertou)) { let novos = turnos::deixa(x, &self.r.reacoes, self.s.maestria); turnos::juntar(&mut self.pm().alvo_efeitos, novos); }
        let alvo = self.ferir_alvo(total);
        self.mudou(); json!({"linhas": linhas, "placas": placas, "alvo": alvo})
    }
    /// tira da Vida do alvo, se ela estiver sendo acompanhada; quando ele cai, os efeitos acabam
    fn ferir_alvo(&mut self, dano: i32) -> Value {
        let p = self.pm(); if p.alvo_vida <= 0 || dano <= 0 { return Value::Null; }
        p.alvo_vida = (p.alvo_vida - dano).max(0); if p.alvo_vida == 0 { p.alvo_efeitos.clear(); return json!("O alvo caiu."); } json!(format!("Vida do alvo: {}", p.alvo_vida))
    }
    /// fim do turno (Queimadura e parecidos) e começo do próximo (Parasita Dimensional): rola, tira da Vida do alvo e conta um turno
    fn passar_turno(&mut self) -> Result<Value, String> {
        let mut l = self.p().alvo_efeitos.clone(); if l.is_empty() { return Err("O alvo não tem efeitos.".into()); } l.sort_by_key(|c| c.no_inicio());
        let (mut grupos, mut placas, mut alvo) = (Vec::new(), Vec::new(), Value::Null);
        for c in l {
            let quando = if c.no_inicio() { "início do turno" } else { "fim do turno" }; let (maxima, atual) = (self.p().alvo_vida_max, self.p().alvo_vida); let (dano, mut texto);
            if c.vida > 0 {
                dano = calc::arred(maxima as f64 * c.vida as f64 / 100.0); texto = if maxima > 0 { format!("{}% de {maxima} de Vida Máxima = {dano}", c.vida) } else { "Sem dano: preencha a Vida máxima do alvo.".into() };
                let feito = if atual > 0 { dano.min(atual) } else { dano }; let cura = calc::arred(feito as f64 / 2.0).min(self.p().vida_perdida).max(0); if maxima > 0 { self.pm().vida_perdida -= cura; texto += &format!("\nVocê recuperou {cura} de Vida."); }
            } else {
                let r = self.dado.avaliar(&c.dados, 0.0); dano = r.total + c.fixo; texto = if c.fixo > 0 { format!("{} + {} de Maestria = {dano}", r.texto, c.fixo) } else { format!("{} = {dano}", r.texto) };
                let pc: Vec<Value> = r.dados.iter().take(12).map(|(f, v, _)| json!({"faces": f, "valor": v, "final": v.to_string(), "cor": null, "base": calc::cor_elemento(&c.elemento), "elementar": true})).collect(); grupos.push(json!({"nome": c.nome, "fase": 2, "total": r.dados.len(), "pecas": pc}));
            }
            let resta = c.turnos - 1; { let p = self.pm(); if let Some(x) = p.alvo_efeitos.iter_mut().find(|x| x.nome == c.nome) { x.turnos = resta; } p.alvo_efeitos.retain(|x| x.turnos > 0); }
            texto += &match resta { 0 => "\nO efeito acabou.".to_string(), 1 => "\nFalta 1 turno.".into(), n => format!("\nFaltam {n} turnos.") };
            let t = format!("{}: {quando}", c.nome); self.anotar(t.clone(), texto.replace('\n', "   •   ")); placas.push(json!({"titulo": t, "dano": if dano > 0 { format!("{dano} de dano") } else { String::new() }, "cor": "#35508C", "texto": texto, "margem": "", "acertou": true}));
            let a = self.ferir_alvo(dano); if !a.is_null() { alvo = a; } if atual > 0 && self.p().alvo_vida == 0 { break; }
        }
        self.mudou(); Ok(json!({"linhas": [{"nome": "", "grupos": grupos}], "placas": placas, "alvo": alvo}))
    }
    fn etapas(&self, g: &Golpe) -> Vec<Value> {
        let mut r = Vec::new(); let cem = |nome: &str, fase: i32, n: i32, cor: Option<&str>| json!({"nome": nome, "fase": fase, "total": 1, "pecas": [{"faces": 100, "valor": 0, "final": n.to_string(), "cor": cor, "base": "#35508C"}]});
        if g.rolou_desvio { r.push(cem("Desvio", -1, inteiros(g.dado_desvio, g.desvio, g.desviou).0, Some(if g.desviou { "#2F8F8A" } else { "#8C8780" }))); }
        if !g.automatico { r.push(cem("Acerto", 0, inteiros(g.dado_acerto, g.chance, g.acertou).0, Some(if g.acertou { "#4E8A3E" } else { "#8C8780" }))); }
        if !g.acertou { return r; }
        r.push(cem("Crítico", 1, inteiros(g.dado_critico, g.chance_critico, g.critico).0, if g.critico { Some("#C2622D") } else { None }));
        if !g.dano.dados.is_empty() { r.push(json!({"nome": "Dano", "fase": 2, "total": g.dano.dados.len(), "pecas": comuns(&g.dano)})); }
        if let Some(x) = &g.reacao { if !g.dano_reacao.dados.is_empty() {
            let pc: Vec<Value> = g.dano_reacao.dados.iter().take(12).map(|(f, v, t)| json!({"faces": f, "valor": v, "final": v.to_string(), "cor": null, "base": calc::cor_reacao(t, x, &self.r.elementos), "elementar": true})).collect();
            r.push(json!({"nome": x.nome, "fase": 2, "total": g.dano_reacao.dados.len(), "pecas": pc}));
        } }
        r
    }
    /// monta o quadro do resultado e anota no Registro
    fn mostrar(&mut self, quem: &str, g: &Golpe) -> Value {
        let (ia, ic, id) = (inteiros(g.dado_acerto, g.chance, g.acertou), inteiros(g.dado_critico, g.chance_critico, g.critico), inteiros(g.dado_desvio, g.desvio, g.desviou)); let mut d = String::new();
        if g.rolou_desvio { d += &format!("Desvio do alvo: tirou {}, precisava de {} ou menos. {}\n", id.0, id.1, if g.desviou { format!("Desviou: −{}% no acerto.", id.1) } else { "Não desviou.".into() }); }
        d += &if g.automatico { "1ª rolagem (acerto): automática".to_string() } else { format!("1ª rolagem (acerto): tirou {}, precisava de {} ou menos", ia.0, ia.1) };
        let mg = if g.automatico { String::new() } else { margem(ia.0, ia.1, g.acertou) }; let no_log = |d: &str| (if mg.is_empty() { d.to_string() } else { format!("{d}\n{mg}") }).replace('\n', "   •   ");
        if !g.acertou { let t = format!("{quem} errou"); self.anotar(t.clone(), no_log(&d)); return json!({"titulo": t, "dano": "", "cor": "#8C8780", "texto": d, "margem": mg, "acertou": false}); }
        d += &format!("\n2ª rolagem (crítico): tirou {}, precisava de {} ou menos. {}\nDano: {} + {} = {}", ic.0, ic.1, if g.critico { "Crítico!" } else { "Não foi crítico." }, g.dano.texto, g.fixo, g.dano.total + g.fixo);
        if g.critico { d += &format!(" × {} do crítico", nm(g.mult_critico)); } if g.mult_bonus != 1.0 { d += &format!(" × {} do bônus", nm(g.mult_bonus)); } if g.critico || g.mult_bonus != 1.0 { d += &format!(" = {}", g.total); }
        if let Some(x) = &g.reacao { d += &if x.dano == "-" { format!("\n{}: sem dano, só o efeito", x.nome) } else { format!("\n{}: {} = {}", x.nome, g.dano_reacao.texto, g.dano_reacao.total) }; }
        let t = format!("{quem}{}", if g.critico { ": crítico" } else { " acertou" }); self.anotar(format!("{t}, {} de dano", g.soma()), no_log(&d));
        if g.reacao.as_ref().is_some_and(|x| x.dano != "-") { d += &format!("\nTotal: {} do ataque + {} da reação", g.total, g.dano_reacao.total); }
        json!({"titulo": t, "dano": format!("{} de dano", g.soma()), "cor": if g.critico { "#C2622D" } else { "#2F3A5A" }, "texto": d, "margem": mg, "acertou": true})
    }

    // ---- porta de entrada da tela
    pub fn api(&mut self, nome: &str, a: &Value) -> Result<Value, String> {
        if let Some(h) = a["hora"].as_str() { self.hora = h.chars().take(5).collect(); }
        let r = self.disco.try_lock().ok().and_then(|mut d| d.take()); self.colher(r); let mut extra = Value::Null;
        match nome {
            "estado" => { extra = json!({"avisos": std::mem::take(&mut self.avisos)}); }
            "corpos" => return Ok(poliedro::todos()),
            "sons" => return Ok(json!(som::batidas().iter().map(|b| B64.encode(b)).collect::<Vec<_>>())),
            "escrever" => { let ok = self.escrever(txt(a, "campo")?, txt(a, "texto")?, a["fim"].as_bool().unwrap_or(false))?; extra = json!({"ok": ok}); }
            "escolher" => self.escolher(txt(a, "campo")?, txt(a, "valor")?)?,
            "passo" => { let k = indice(a, "k", 6)?; let d = num(a, "d")?.signum() as i32; let p = self.pm(); p.atributos[k] = lim(p.atributos[k] + d, 1, 40); self.mudou(); }
            "ajuste" => {
                let n = num(a, "n")?; if n.abs() >= 1_000_000 { return Err("Número grande demais.".into()); } let n = n as i32; let (v, e, m) = (self.s.vida_max(), self.s.energia_max(), self.sm.vida_max()); let p = self.pm();
                match txt(a, "alvo")? { "vida" => p.vida_perdida = lim(p.vida_perdida - n, 0, v), "energia" => p.energia_gasta = lim(p.energia_gasta - n, 0, e), "memo" => p.memo_vida_perdida = lim(p.memo_vida_perdida - n, 0, m), _ => return Err("Alvo desconhecido.".into()) } self.mudou();
            }
            "encher" => { let p = self.pm(); match txt(a, "alvo")? { "vida" => p.vida_perdida = 0, "energia" => p.energia_gasta = 0, "memo" => p.memo_vida_perdida = 0, _ => return Err("Alvo desconhecido.".into()) } self.mudou(); }
            "zerarBonus" => { let p = self.pm(); p.bonus_ataque = 0.0; p.bonus_precisao = 0.0; p.bonus_critico = 0.0; p.bonus_maestria = 0.0; p.bonus_defesa = 0.0; p.bonus_desvio = 0.0; p.bonus_dano_critico = 0.0; p.bonus_dano = 0.0; self.mudou(); }
            "memoAtaca" => { self.pm().memo_ataca = a["v"].as_bool().unwrap_or(true); self.mudou(); }
            "atacar" => extra = self.atacar(), "passarTurno" => extra = self.passar_turno()?,
            "tirarEfeito" => { let n = txt(a, "nome")?.to_string(); self.pm().alvo_efeitos.retain(|c| c.nome != n); self.mudou(); }
            "rolar" => {
                let e = txt(a, "expr")?.trim().to_string(); if !dado::valido(&e) { return Ok(json!({"ok": false})); } let r = self.dado.avaliar(&e, 0.0); self.anotar(format!("{e} = {}", r.total), r.texto.clone());
                let grupos = if r.dados.is_empty() { vec![] } else { vec![json!({"nome": e, "fase": 0, "total": r.dados.len(), "pecas": comuns(&r)})] }; extra = json!({"ok": true, "linhas": [{"nome": "", "grupos": grupos}], "total": format!("Total: {}", r.total)});
            }
            "habilidade" => {
                let h = self.r.habilidades.get(num(a, "i")? as usize).cloned().ok_or("Habilidade desconhecida.")?; if h.classe != self.p().classe { return Err("Essa habilidade é de outra classe.".into()); } if self.energia() < h.custo { return Err("Sem energia.".into()); }
                let t = calc::efeito(&h.efeito, &self.s); let r = self.dado.rolar_no_texto(&t); self.pm().energia_gasta += h.custo;
                self.anotar(if h.custo > 0 { format!("{}, {} de energia", h.nome, h.custo) } else { h.nome }, if r.is_empty() { "Sem dados para rolar.".into() } else { r }); self.mudou();
            }
            // habilidades personalizadas e inventário
            "anotarNovo" | "anotarApagar" => {
                let l = match txt(a, "lista")? { "hab" => &mut self.pm().personalizadas, "item" => &mut self.pm().itens, _ => return Err("Lista desconhecida.".into()) };
                if nome == "anotarNovo" { if l.len() >= 300 { return Err("A lista está cheia: o limite é 300.".into()); } let x = Anotado::default(); extra = json!({"num": x.num}); l.push(x); } else { let k = num(a, "num")?; l.retain(|x| x.num as i64 != k); } self.mudou();
            }
            "itemPasso" => { let (k, d) = (num(a, "num")?, num(a, "d")?.signum() as i32); if let Some(x) = self.pm().itens.iter_mut().find(|x| x.num as i64 == k) { x.quantidade = lim(x.quantidade + d, 0, 999_999); } self.mudou(); }
            "xp" => { let n = num(a, "n")?; if n == 0 || n.abs() > 10_000_000 { return Err("Quantidade de XP inválida.".into()); } let antes = self.s.nivel;
                // tirar XP para no começo do nível atual: nunca fica abaixo de 0 nem volta de nível
                let piso = if n > 0 { 0 } else { self.cfg.niveis.iter().find(|x| x.nivel == antes).map_or(0, |x| x.xp).max(0) }; let p = self.pm(); p.xp = lim(p.xp + n as i32, piso.min(p.xp.max(0)), 100_000_000); self.mudou(); if self.s.nivel > antes { self.anotar(format!("Subiu para o nível {}", self.s.nivel), String::new()); } }
            "nivelMais" => { let u = *self.cfg.niveis.iter().max_by_key(|n| n.nivel).ok_or("Tabela vazia.")?; self.cfg.niveis.push(NivelXp { nivel: u.nivel + 1, xp: (u.xp + 100 * u.nivel).min(100_000_000), pontos: u.pontos }); self.mudou(); }
            "nivelMenos" => { if self.cfg.niveis.len() > 1 { let m = self.cfg.niveis.iter().map(|n| n.nivel).max(); self.cfg.niveis.retain(|n| Some(n.nivel) != m); self.mudou(); } }
            "artefato" => {
                let k = indice(a, "k", 5)?; let art = &mut self.pm().artefatos[k];
                match txt(a, "que")? {
                    "estrelas" => art.estrelas = num(a, "v")? as i32, "principal" => art.principal = txt(a, "v")?.into(),
                    "secundario" => { let i = indice(a, "i", 5)?; art.secundarios[i] = txt(a, "v")?.into(); art.pontos[i] = 0; }
                    "ponto" => { let i = indice(a, "i", 5)?; let d = num(a, "d")?.signum() as i32; if art.secundarios[i].is_empty() || art.pontos[i] + d < 0 || d > 0 && calc::pontos_livres(art) < d { return self.resposta(Value::Null); } art.pontos[i] += d; }
                    "apagar" => self.pm().set[k * 9..k * 9 + 9].fill(0.0), _ => return Err("Mudança desconhecida.".into()),
                }
                calc::arrumar(self.pm()); self.mudou();
            }
            "todos" => { let e = num(a, "v")? as i32; if !(3..=5).contains(&e) { return Err("Estrelas inválidas.".into()); } let antes = self.p().artefatos.clone(); let p = self.pm(); for x in &mut p.artefatos { x.estrelas = e; } calc::arrumar(p); self.set_antes = Some((self.p().id.clone(), self.p().artefatos.clone(), antes)); self.mudou(); }
            "desfazerTodos" => { if self.pode_desfazer_set() { let (_, _, antes) = self.set_antes.take().unwrap(); self.pm().artefatos = antes; self.mudou(); } }
            "imagem" => return Ok(match self.loja.imagem(txt(a, "nome")?) { Some(b) => json!(B64.encode(b)), None => Value::Null }),
            "guardarImagem" => { let c = txt(a, "campo")?.to_string(); let b = B64.decode(txt(a, "dados")?).map_err(|_| "Não consegui abrir essa imagem.")?; self.imagem_mut(&c).ok_or("Lugar desconhecido.")?; let n = self.loja.guardar_imagem(&b)?; *self.imagem_mut(&c).unwrap() = n; self.mudou(); }
            "tirarImagem" => { let c = txt(a, "campo")?.to_string(); self.imagem_mut(&c).ok_or("Lugar desconhecido.")?.clear(); self.mudou(); }
            "trocar" => { let i = indice(a, "i", self.lista.len())?; self.exigir_salvo()?; self.i = i; self.mudou(); }
            "novo" => { self.exigir_salvo()?; let p = novo(&self.r); self.lista.push(p); self.i = self.lista.len() - 1; self.calcular(); self.salvar(); }
            "excluir" => { if !self.salvar() { return Err(self.erro_salvar.clone().unwrap_or_default()); } self.loja.excluir(&self.p().id).map_err(|e| format!("Não consegui excluir.\n{e}"))?; let i = self.i; self.lista.remove(i); if self.lista.is_empty() { self.lista.push(novo(&self.r)); } self.i = 0; self.calcular(); self.salvar(); }
            "exportar" => { let p = self.p(); return Ok(json!({"nome": troca::nome_do_arquivo(&p.nome), "dados": B64.encode(troca::criar(&self.loja, p, self.s.nivel))})); }
            "receber" => extra = self.receber(txt(a, "dados")?, a["modo"].as_str())?,
            "salvar" => { let ok = self.salvar(); extra = json!({"ok": ok}); }
            "pausa" => { self.salvar_pendente(); return Ok(Value::Null); }
            "som" => { self.cfg.som = a["v"].as_bool().unwrap_or(true); self.mudou(); }
            "bordas" => { let v = txt(a, "v")?; self.cfg.bordas = if ["sem", "pretas"].contains(&v) { v.into() } else { String::new() }; self.mudou(); }
            "importar" => { let b = B64.decode(txt(a, "dados")?).map_err(|e| e.to_string())?; let r = Regras::de_planilha(&b).map_err(|e| format!("Não consegui importar. As regras atuais foram mantidas.\n{e}"))?; self.cfg.regras = Some(r.para_texto()); self.trocar_regras(r); }
            "originais" => { self.cfg.regras = None; let r = Regras::de_texto(regras::ORIGINAIS)?; self.trocar_regras(r); }
            _ => return Err(format!("Comando desconhecido: {nome}")),
        }
        self.resposta(extra)
    }
    /// abre uma ficha enviada; se ela já existe aqui, pergunta antes (modo "trocar" ou "outra")
    fn receber(&mut self, dados: &str, modo: Option<&str>) -> Result<Value, String> {
        let r = troca::ler(&B64.decode(dados).map_err(|_| "Não consegui ler o arquivo.")?)?; let ja = self.lista.iter().position(|p| p.id == r.p.id);
        if let (Some(i), None) = (ja, modo) { return Ok(json!({"existe": Self::nome_de(&self.lista[i]), "nova": Self::nome_de(&r.p)})); }
        self.exigir_salvo()?; let nivel = r.nivel; let mut p = r.guardar(&self.loja)?; let (arma, classe) = (p.arma.clone(), p.classe.clone()); ajustar(&mut p, &self.r);
        let mut avisos = Vec::new(); if p.arma != arma || p.classe != classe { avisos.push("A arma ou a classe desta ficha não existe nas regras deste aparelho e foi trocada. Importe a mesma planilha aqui na aba Regras."); }
        match ja {
            // a ficha que estava aqui vai para Excluidos, então dá para recuperar
            Some(i) if modo == Some("trocar") => { self.loja.excluir(&p.id).map_err(|e| format!("Não consegui trocar a ficha.\n{e}"))?; self.lista[i] = p; self.i = i; }
            _ => { if ja.is_some() { p.id = crate::loja::novo_id(); } self.lista.push(p); self.i = self.lista.len() - 1; }
        }
        self.calcular(); if !self.salvar() { return Err(self.erro_salvar.clone().unwrap_or_default()); }
        if nivel.is_some_and(|n| n != self.s.nivel as i64) { avisos.push("O nível mudou porque a tabela de níveis deste aparelho é diferente. Você pode acertar na aba Nível e XP."); }
        Ok(json!({"ok": true, "avisos": avisos}))
    }
    fn resposta(&self, extra: Value) -> Result<Value, String> { Ok(json!({"v": visao::montar(self), "x": extra})) }
    fn trocar_regras(&mut self, r: Regras) { self.r = r; for p in &mut self.lista { ajustar(p, &self.r); } self.mudou(); }
    pub fn guardar_nova(&mut self, n: Option<atualizacao::Nova>) { self.nova = n; }
    pub fn nova(&self) -> Option<atualizacao::Nova> { self.nova.clone() }
}
fn comuns(r: &Rolagem) -> Vec<Value> { r.dados.iter().take(12).map(|(f, v, _)| json!({"faces": f, "valor": v, "final": v.to_string(), "cor": null, "base": "#35508C"})).collect() }
fn novo(r: &Regras) -> Personagem { let mut p = Personagem { arma: r.armas[0].clone(), visao: r.visoes[0].clone(), classe: r.classes[0].clone(), rank: r.ranks[r.ranks.len() - 1].clone(), desvio_base: true, ..Default::default() }; ajustar(&mut p, r); p }
fn ajustar(p: &mut Personagem, r: &Regras) {
    p.xp = p.xp.max(0);
    if !p.desvio_base { p.desvio_base = true; if p.alvo_desvio == 0.0 { p.alvo_desvio = 0.05; } } calc::arrumar(p);
    if !r.linha_arma.contains_key(&p.arma) { p.arma = r.armas[0].clone(); } if !r.bonus_classe.contains_key(&p.classe) { p.classe = r.classes[0].clone(); } if !r.visoes.contains(&p.visao) { p.visao = r.visoes[0].clone(); }
    if !r.escala.contains_key(&p.rank) { p.rank = r.ranks[r.ranks.len() - 1].clone(); } if !p.alvo_elemento.is_empty() && !r.elementos.contains(&p.alvo_elemento) { p.alvo_elemento.clear(); }
}
/// "2d6 + 8", a rolagem da arma ou do Memosprite com a conta já feita
pub fn rolagem(dados: &str, s: &Status, escala: f64) -> String { format!("{dados} + {}", arred(s.base() * escala)) }

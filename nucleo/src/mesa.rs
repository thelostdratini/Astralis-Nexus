//! O estado do programa aberto e tudo o que dá para fazer com ele.
use crate::loja::{DINHEIRO_MAX, EXP_HAB, EXP_MAX};
use crate::calc::{self, arred, lim, Status};
use crate::dado::{self, Dado, Golpe, Rolagem};
use crate::loja::{Anotado, Artefato, Config, Loja, NivelXp, Personagem};
use crate::regras::{self, Reacao, Regras};
use crate::textos::{inteiros, margem, mil, nm, nm4};
use crate::{armas, turnos, atualizacao, poliedro, som, troca, visoes};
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
    /// Espadão: errou o último ataque; `true` quando o Memosprite acertou nele e a reação elemental já entrou
    errou: Option<bool>,
    pub nuvem: crate::nuvem::Nuvem, pub online: Option<crate::nuvem::Online>, /** a ficha de um jogador, aberta pelo mestre */ pub visita: Option<crate::mestre::Visita>,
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
        let nuvem = crate::nuvem::Nuvem::abrir(&loja.pasta); let _ = std::fs::remove_dir_all(crate::mestre::pasta(&loja.pasta)); let mut m = Mesa { nuvem, online: None, visita: None, loja, cfg, r, lista, i, dado: Dado::default(), s: Status::default(), sm: Status::default(), log: Vec::new(), conta: 0, avisos, erro_salvar: None, sujo: None, disco: Disco::default(), hora: String::new(), set_antes: None, nova: None, errou: None, celular };
        m.calcular(); Ok(m)
    }
    pub fn p(&self) -> &Personagem { &self.lista[self.i] }
    pub(crate) fn pm(&mut self) -> &mut Personagem { &mut self.lista[self.i] }
    pub fn nome_de(p: &Personagem) -> String { let n = p.nome.trim(); if n.is_empty() { "Sem nome".into() } else { n.into() } }
    pub fn nome_memo(&self) -> String { let n = self.p().memo_nome.trim(); if n.is_empty() { "Memosprite".into() } else { n.into() } }
    pub fn tem_memo(&self) -> bool { self.p().classe == "Recordação" }
    pub fn escala(&self) -> f64 { self.r.escala.get(&self.p().rank).copied().unwrap_or(0.0) }
    pub fn vida(&self) -> i32 { self.s.vida_max() - self.p().vida_perdida }
    pub fn energia(&self) -> i32 { self.s.energia_max() - self.p().energia_gasta }
    pub fn vida_memo(&self) -> i32 { self.sm.vida_max() - self.p().memo_vida_perdida }
    pub fn pontos(&self) -> i32 { calc::pontos(&self.cfg.niveis, self.s.nivel, self.p(), self.cfg.pontos_iniciais) }
    /// com a Mesa online ligada, o jogador não apaga habilidades: só o mestre, na ficha dele ou na do jogador
    pub fn apaga_habilidade(&self) -> bool { self.nuvem.sala.is_empty() || !self.nuvem.mestre.is_empty() }
    /// rola cada dado da lista: o número grande (só com um dado), as contas e os dados para a tela
    fn rolar_lista(&mut self, l: &[String]) -> (String, String, Vec<Value>) {
        let r: Vec<_> = l.iter().map(|e| (e, self.dado.avaliar(e, 0.0))).collect(); let conta: Vec<String> = r.iter().map(|(_, x)| format!("{} = {}", x.texto, x.total)).collect();
        (if r.len() == 1 { r[0].1.total.to_string() } else { String::new() }, conta.join("\n"), r.iter().filter(|(_, x)| !x.dados.is_empty()).map(|(e, x)| json!({"nome": e, "fase": 2, "total": x.dados.len(), "pecas": comuns(x)})).collect())
    }
    pub fn reacao(&self) -> Option<&Reacao> { let p = self.p(); if p.alvo_elemento.is_empty() { None } else { self.r.achar(&regras::elem(&p.visao), &p.alvo_elemento) } }
    pub fn pode_desfazer_set(&self) -> bool { self.set_antes.as_ref().is_some_and(|(id, depois, _)| *id == self.p().id && *depois == self.p().artefatos) }

    fn calcular(&mut self) {
        self.alinhar();
        let p = &self.lista[self.i]; let puro = calc::status(p, &self.r, calc::nivel(&self.cfg.niveis, p.xp)); self.s = calc::com_bonus(&puro, p); self.sm = calc::memosprite(&puro);
        let (v, e, m) = (self.s.vida_max(), self.s.energia_max(), self.sm.vida_max()); let p = self.pm();
        p.vida_perdida = lim(p.vida_perdida, 0, v.max(0)); p.energia_gasta = lim(p.energia_gasta, 0, e.max(0)); p.memo_vida_perdida = lim(p.memo_vida_perdida, 0, m.max(0));
    }
    /// a lista de fichas mudou por fora (nuvem)
    pub(crate) fn refazer(&mut self) { if let Some(o) = &mut self.online { o.dono.clear(); } self.errou = None; self.mudou(); }
    pub(crate) fn mudou(&mut self) { self.calcular(); self.sujo.get_or_insert_with(Instant::now); }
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
            "alvoDesvio" => (pct(0.0, 1.0), p.alvo_desvio), "alvoVida" => (int(0.0, 9999999.0), p.alvo_vida as f64), "alvoVidaMax" => (int(0.0, 9999999.0), p.alvo_vida_max as f64), "alvoDefesa" => (int(0.0, 999999.0), p.alvo_defesa as f64),
            "bonusAtaque" => (B, p.bonus_ataque), "bonusMaestria" => (B, p.bonus_maestria), "bonusDefesa" => (B, p.bonus_defesa),
            "bonusPrecisao" => (BP, p.bonus_precisao), "bonusCritico" => (BP, p.bonus_critico), "bonusDesvio" => (BP, p.bonus_desvio), "bonusDanoCritico" => (BP, p.bonus_dano_critico), "bonusDano" => (BP, p.bonus_dano),
            "artTotal" => (int(0.0, 9999.0), p.artefatos.get(k)?.total as f64), "itemQtd" => (int(0.0, 999999.0), p.itens.iter().find(|x| x.num == k)?.quantidade as f64), "habValor" => { let x = p.personalizadas.iter().find(|x| x.num == k)?; (if calc::em_porcento(&x.efeito_status) { BP } else { B }, x.efeito_valor) } "dinheiro" => (Campo { milhar: true, ..int(0.0, DINHEIRO_MAX as f64) }, p.dinheiro as f64), "pontosIniciais" => (int(0.0, 1000.0), self.cfg.pontos_iniciais as f64),
            "nivelXp" => (Campo { milhar: true, ..int(0.0, 1e8) }, self.cfg.niveis.get(k)?.xp as f64), "nivelPontos" => (int(0.0, 1000.0), self.cfg.niveis.get(k)?.pontos as f64),
            _ => return None,
        })
    }
    fn gravar_numero(&mut self, nome: &str, v: f64) {
        let (n, k) = match nome.split_once('.') { Some((n, k)) => (n, k.parse::<usize>().unwrap_or(0)), None => (nome, 0) }; let i = v as i32;
        match n { "pontosIniciais" => self.cfg.pontos_iniciais = i, "nivelXp" => self.cfg.niveis[k].xp = i, "nivelPontos" => self.cfg.niveis[k].pontos = i, _ => { let p = self.pm(); match n {
            "atributo" => p.atributos[k] = i, "atri" => p.atri = v, "alvoDesvio" => p.alvo_desvio = v, "alvoVida" => { p.alvo_vida = i; p.alvo_vida_max = if p.alvo_efeitos.is_empty() { i } else { p.alvo_vida_max.max(i) }; } "alvoVidaMax" => p.alvo_vida_max = i, "alvoDefesa" => p.alvo_defesa = i, "artTotal" => p.artefatos[k].total = i, "dinheiro" => p.dinheiro = i, "itemQtd" => if let Some(x) = p.itens.iter_mut().find(|x| x.num == k) { x.quantidade = i }, "habValor" => if let Some(x) = p.personalizadas.iter_mut().find(|x| x.num == k) { x.efeito_valor = v },
            "bonusAtaque" => p.bonus_ataque = v, "bonusMaestria" => p.bonus_maestria = v, "bonusDefesa" => p.bonus_defesa = v, "bonusPrecisao" => p.bonus_precisao = v, "bonusCritico" => p.bonus_critico = v, "bonusDesvio" => p.bonus_desvio = v, "bonusDanoCritico" => p.bonus_dano_critico = v, "bonusDano" => p.bonus_dano = v, _ => {} } } }
        self.mudou();
    }
    fn texto_mut(&mut self, nome: &str) -> Option<&mut String> { let p = self.pm(); Some(match nome { "nome" => &mut p.nome, "titulo" => &mut p.titulo, "idade" => &mut p.idade, "altura" => &mut p.altura, "anotacoes" => &mut p.anotacoes, "armaDescricao" => &mut p.arma_descricao, "memoNome" => &mut p.memo_nome, "dados" => &mut p.dados, "memoDados" => &mut p.memo_dados, _ => {
        let (n, k) = nome.split_once('.')?; let k: usize = k.parse().ok()?; let l = if n.starts_with("hab") { &mut p.personalizadas } else { &mut p.itens }; let x = l.iter_mut().find(|x| x.num == k)?;
        match n { "habNome" | "itemNome" => &mut x.nome, "habDescricao" | "itemDescricao" => &mut x.descricao, "habDado" => &mut x.dado, "habEfeito" => &mut x.efeito, _ => return None }
    } }) }
    fn imagem_mut(&mut self, nome: &str) -> Option<&mut String> { let p = self.pm(); Some(match nome { "retrato" => &mut p.retrato, "arma" => &mut p.arma_imagem, "memo" => &mut p.memo_imagem, _ if nome.starts_with("item.") => { let k: usize = nome[5..].parse().ok()?; &mut p.itens.iter_mut().find(|x| x.num == k)?.imagem } _ => p.set_imagens.get_mut(nome.strip_prefix("set.")?.parse::<usize>().ok()?)? }) }

    /// escreve num campo; Ok(false) quando o texto ainda não vale e o campo fica vermelho. `fim`: a pessoa saiu do campo, e vazio vale zero
    fn escrever(&mut self, nome: &str, t: &str, fim: bool) -> Result<bool, String> {
        if let Some((c, atual)) = self.campo(nome) {
            let v = if fim && t.trim().is_empty() { Some(c.min.max(0.0)) } else { c.ler(t) };
            if let Some(v) = v { if (v - atual).abs() > 1e-9 { self.gravar_numero(nome, v); } } return Ok(v.is_some());
        }
        if nome == "dados" || nome == "memoDados" { let t = if fim && t.trim().is_empty() { "0" } else { t }; if !dado::valido(t) { return Ok(false); } }
        if nome.starts_with("habDado.") && !t.trim().is_empty() && !dado::valido(t) { return Ok(false); }
        let c = self.texto_mut(nome).ok_or("Campo desconhecido.")?; if c != t && !(fim && t.trim().is_empty() && matches!(nome, "dados" | "memoDados")) { *c = t.chars().take(20000).collect(); self.mudou(); } else if fim && t.trim().is_empty() && matches!(nome, "dados" | "memoDados") && c != "0" { *c = "0".into(); self.mudou(); }
        Ok(true)
    }
    fn escolher(&mut self, nome: &str, v: &str) -> Result<(), String> {
        let (r, ok) = (&self.r, |l: &[String]| l.iter().any(|x| x == v));
        let vale = match nome { "arma" => ok(&r.armas), "classe" => ok(&r.classes), "visao" => ok(&r.visoes), "rank" => ok(&r.ranks), "sexo" => ["Masculino", "Feminino"].contains(&v), "alvoElemento" => v == "Nenhum" || ok(&r.elementos), "tipoDano" => calc::TIPOS_DANO.contains(&v), _ => false };
        if !vale { return Err("Essa opção não existe.".into()); }
        let da_arma = r.status_arma.get(&self.p().arma).is_some_and(|x| x == v); let p = self.pm(); let v = v.to_string();
        match nome { "arma" => { if p.arma != v { p.arma = v; p.status_dano.clear(); p.arma_seguidos = 0; p.arma_fora = false; } } "classe" => p.classe = v, "visao" => { if p.visao != v { p.passiva = 0; p.visao_carga = 0; p.elemento_proprio.clear(); } p.visao = v } "rank" => p.rank = v, "sexo" => p.sexo = v, "alvoElemento" => p.alvo_elemento = if v == "Nenhum" { String::new() } else { v }, _ => p.status_dano = if da_arma { String::new() } else { v } }
        self.mudou(); Ok(())
    }

    // ---- combate
    /// o dano físico usa o mesmo atributo da arma: Ataque, Maestria Elemental ou os dois, vezes o Rank
    pub fn fisico(&self) -> (i32, String) { let v = arred(self.s.base() * self.escala()); (v, format!("{v} de {}", match self.s.status_dano.as_str() { "Maestria Elemental e Ataque" => "Ataque e Maestria Elemental", "" => "atributo da arma", x => x })) }
    /// `modo`: "" é o ataque comum; "especial", o ataque carregado da arma; "reacao", o Espadão transformando o erro em acerto
    fn atacar(&mut self, modo: &str) -> Result<Value, String> {
        let tipo = armas::tipo(&self.p().arma); let especial = if modo == "especial" { Some(armas::especial(tipo).ok_or("Essa arma não tem ataque especial.")?) } else { None };
        // o que a reação elemental deixa no alvo entra uma vez por rodada: se o Memosprite já acertou nesta, a reação do Espadão não repete
        let reage = modo == "reacao"; let ja_entrou = if reage { self.errou.take().ok_or("Só dá para usar depois de errar um ataque.")? } else { self.errou = None; false };
        let p = self.lista[self.i].clone(); let esc = self.escala(); let re = self.reacao().cloned(); let (nome, memo) = (Self::nome_de(&p), self.nome_memo());
        let visao = regras::elem(&p.visao); let mut notas: Vec<String> = Vec::new(); let mut soltos: Vec<Value> = Vec::new();
        // Carregado: as marcas separadas valem neste ataque, acertando ou não
        let mut s = self.s.clone(); s.precisao += self.acerto_marcas(); for c in self.pm().alvo_efeitos.iter_mut().filter(|c| c.e("marcas")) { c.fixo = 0; } self.pm().alvo_efeitos.retain(|c| !c.e("marcas") || c.guardado > 0);
        let partes = especial.as_ref().map(|e| e.partes(&self.s)); let fixo = partes.map_or(arred(self.s.base() * esc), |(a, b)| a + b);
        let mut g = self.dado.atacar(&s, &calc::dados_arma(&p), fixo, if reage { 0.0 } else { p.alvo_desvio }, p.bonus_dano, re.as_ref().map(|x| (x, self.s.maestria)), reage, reage);
        if let (Some(e), Some((a, b))) = (&especial, partes) { g.especial = format!("{}: {}{b} de Maestria, sem o Rank", e.nome, if a > 0 { format!("{a} de Ataque + ") } else { String::new() }); if tipo == "arco" && g.acertou { g.especial_elemental = arred(b as f64 * if g.critico { g.mult_critico } else { 1.0 } * g.mult_bonus); } }
        let mut h = (!reage && self.tem_memo() && p.memo_ataca && self.vida_memo() > 0).then(|| self.dado.atacar(&self.sm, &calc::dados_memo(&p), arred(self.sm.base() * esc), p.alvo_desvio, 0.0, re.as_ref().map(|x| (x, self.s.maestria)), g.acertou, false));
        // todos os Catalizadores batem com o elemento da Visão; o Memosprite, só com Cryo e Geo
        let arma = visoes::arma_elemental(&p.arma); if arma && !visao.is_empty() { g.elemento = visao.clone(); g.quebra_elemental = true; }
        if let Some(h) = h.as_mut().filter(|_| visao == "Cryo" || visao == "Geo") { h.elemento = visao.clone(); }
        if tipo == "espadao" && !g.acertou { self.errou = Some(h.as_ref().is_some_and(|h| h.acertou)); }
        // Sequência Implacável: conta os acertos seguidos no mesmo alvo
        if tipo == "lanca" { let p = self.pm(); p.arma_seguidos = if g.acertou { (p.arma_seguidos + 1).min(armas::SEQUENCIA_MAX) } else { 0 }; }
        // Estilhaçar: o primeiro que acerta quebra o congelamento de uma rodada anterior
        if let Some(x) = if g.acertou { Some(&mut g) } else { h.as_mut().filter(|h| h.acertou) } { for c in p.alvo_efeitos.iter().filter(|c| !c.quebra.is_empty()) { let r = self.dado.avaliar(&c.quebra, 0.0); x.quebras.push((c.nome.clone(), r, self.fisico().0)); } self.pm().alvo_efeitos.retain(|c| c.quebra.is_empty()); }
        // Aceleração: aumenta só o ataque de quem aplicou. É o usuário; o Memosprite, apenas quando o usuário errou
        if let Some(n) = re.as_ref().map(turnos::aumento).filter(|_| !ja_entrou) { if g.acertou { g.aumento = n; } else if let Some(h) = h.as_mut().filter(|h| h.acertou) { h.aumento = n; } }
        // Cryo e Geo: o Memosprite tem o mesmo elemento, então os dados dele são desse elemento e a passiva ativa vale para ele
        if (visao == "Cryo" || visao == "Geo") && p.passiva > 0 { if let Some(h) = h.as_mut().filter(|h| h.acertou) { if let Some(r) = visoes::fisico(h, &visao, true, &mut self.dado) { h.extras.push(("Dano Físico".into(), r, 0)); } } }
        // Sobrecarga: gasta as marcas do alvo e soma 1d6 por marca, uma vez, no ataque do usuário ou no do Memosprite se só ele acertou
        if let Some(d) = re.as_ref().and_then(visoes::por_marca) { let n = self.marcas_alvo(); if n > 0 { if let Some(x) = if g.acertou { Some(&mut g) } else { h.as_mut().filter(|h| h.acertou) } { let r = self.dado.avaliar(&d.repete(n), 0.0); x.extras.push(("Marcas Carregadas".into(), r, 0)); self.pm().alvo_efeitos.retain(|c| !c.e("marcas")); } } }
        // os outros efeitos da Visão no dano são só do usuário
        let mut ganha = match re.as_ref() { Some(x) => visoes::marcas(x), None if visao == "Electro" => 1, None => 0 };
        if g.acertou { match visao.as_str() {
            "Cryo" | "Geo" if p.passiva > 0 => if let Some(r) = visoes::fisico(&g, &visao, arma, &mut self.dado) { g.extras.push(("Dano Físico".into(), r, 0)); },
            "Dendro" => { let n = visoes::metade_maestria(self.s.maestria); if n > 0 && (arma || g.especial_elemental > 0 || re.as_ref().is_some_and(|x| x.dano != "-")) { g.extras.push(("Afinidade Elemental".into(), Rolagem::default(), n)); } }
            "Electro" => { let tem = p.alvo_efeitos.iter().find(|c| c.e("marcas")).map_or(0, |c| c.guardado); let ja = tem < visoes::LIMITE && re.as_ref().is_some_and(visoes::descarga_ja) && tem + ganha >= visoes::LIMITE; let n = visoes::elemental(&g, &visao, arma) + g.especial_elemental;
                if n > 0 && (ja || tem >= visoes::LIMITE) { g.extras.push(("Dano Elétrico em dobro".into(), Rolagem::default(), n)); self.pm().alvo_efeitos.retain(|c| !c.e("marcas")); if ja { ganha = 0; } } }
            _ => {} } }
        // a Defesa do alvo, com a Divergência já descontada; Dano de Ruptura ignora a que houver
        let (defesa, ruptura) = (self.defesa_alvo(), p.alvo_efeitos.iter().any(|c| c.e("ruptura") || c.e("ruptura_ataques"))); let adiada = re.as_ref().is_some_and(turnos::guarda);
        for x in [Some(&mut g), h.as_mut()].into_iter().flatten().filter(|x| x.acertou) { x.adiada = adiada; x.defesa = if ruptura { defesa.min(0) } else { defesa }; }
        let guardado = if adiada { [Some(&g), h.as_ref()].into_iter().flatten().filter(|x| x.acertou).map(|x| if x.metade { arred(x.dano_reacao.total as f64 / 2.0) } else { x.dano_reacao.total }).sum() } else { 0 };
        for c in self.pm().alvo_efeitos.iter_mut().filter(|c| c.e("ruptura_ataques")) { c.turnos -= 1; } self.pm().alvo_efeitos.retain(|c| c.turnos > 0);
        let mut linhas = vec![json!({"nome": if h.is_some() { nome.as_str() } else { "" }, "grupos": self.etapas(&g)})]; let mut placas = vec![self.mostrar(&nome, &g)]; let mut total = if g.acertou { g.soma() } else { 0 };
        if let Some(h) = &h { linhas.push(json!({"nome": memo, "grupos": self.etapas(h)})); placas.push(self.mostrar(&memo, h)); total += if h.acertou { h.soma() } else { 0 }; }
        let alvo; let nivel = self.s.nivel; let acertou = !ja_entrou && (g.acertou || h.as_ref().is_some_and(|h| h.acertou)); let vivo_antes = p.alvo_vida > 0;
        // o que a reação causa nos turnos seguintes entra uma vez por rodada, venha do usuário ou do Memosprite, sempre com a Maestria do usuário
        if let Some(x) = re.as_ref().filter(|_| acertou || (ja_entrou && guardado > 0)) {
            // o dano deste ataque sai antes: a Divergência e o acúmulo só valem a partir do próximo
            let vivo = p.alvo_vida > 0; alvo = self.ferir_alvo(total); let caiu = vivo && self.p().alvo_vida == 0;
            let mut novos = turnos::deixa(x, &self.r.reacoes, self.s.maestria, self.s.nivel, guardado); if caiu { novos.retain(|c| c.fica()); } turnos::juntar(&mut self.pm().alvo_efeitos, novos);
        } else { alvo = self.ferir_alvo(total); }
        // o efeito da Visão no alvo também entra uma vez por rodada, depois do dano
        if acertou {
            let de_pe = !(vivo_antes && self.p().alvo_vida == 0); let mut novos: Vec<turnos::Continuo> = Vec::new(); let mut impede = re.as_ref().and_then(visoes::impede);
            if re.is_none() && visao == "Quantum" { novos.push(turnos::Continuo { nome: "Divergência".into(), elemento: visao.clone(), tipo: "divergencia".into(), turnos: 2, fixo: 25 * nivel, ..Default::default() }); }
            if visao == "Imaginário" { let q = self.p().visao_carga; if q >= visoes::ENERGIA_IMPEDIMENTO { impede = impede.or(Some("1d2 + 1".into())); self.pm().visao_carga = 0; } else { self.pm().visao_carga = q + 1; } }
            if de_pe { if re.is_none() && visao == "Pyro" { self.acumular("Queimado", "queimado", "Pyro", 1); } if ganha > 0 { self.acumular("Carregado", "marcas", "Electro", ganha); }
                if let Some(e) = impede { let r = self.dado.avaliar(&e, 0.0); notas.push(format!("Impedimento: {} = {}. O alvo não pode agir por {} turnos.", r.texto, r.total, r.total)); if !r.dados.is_empty() { soltos.push(self.grupo_de("Impedimento", &r, "Imaginário")); } novos.push(turnos::Continuo { nome: "Impedimento".into(), elemento: "Imaginário".into(), tipo: "impedimento".into(), turnos: r.total, ..Default::default() }); }
                turnos::juntar(&mut self.pm().alvo_efeitos, novos); }
            if visao == "Anemo" && visoes::natural(&p.alvo_elemento) { let l: Vec<&str> = p.alvo_efeitos.iter().filter(|c| !c.fica()).map(|c| c.nome.as_str()).collect(); notas.push(format!("Espalhar: {} passa para todos ao redor do alvo{}.", p.alvo_elemento, if l.is_empty() { String::new() } else { format!(", com {}", l.join(", ")) })); }
            if re.as_ref().is_some_and(visoes::inunda) { let (n, gr) = self.inundar(); notas.push(n); soltos.push(gr); }
        }
        if tipo == "combate" && g.acertou && !p.arma_fora { let n = arred(g.total as f64 * 0.25); notas.push(format!("Inimigos próximos: {n} de dano em cada um (25% de {}).", g.total)); }
        if modo == "especial" { notas.push(match tipo { "arco" => "Ataque Extremo: seu turno acaba aqui.", "conducao" => "Descarga Elemental: vale para todos os inimigos na área.", _ => "" }.into()); notas.retain(|n| !n.is_empty()); }
        if tipo == "lanca" && self.p().alvo_vida == 0 && vivo_antes { self.pm().arma_seguidos = 0; }
        if !soltos.is_empty() { linhas.push(json!({"nome": if h.is_some() { "Efeitos" } else { "" }, "grupos": soltos})); } for n in &notas { let (t, d) = n.split_once(": ").unwrap_or((n, "")); self.anotar(t.into(), d.into()); }
        self.mudou(); Ok(json!({"linhas": linhas, "placas": placas, "alvo": alvo, "notas": notas}))
    }
    /// EXP já gasto numa habilidade de classe
    pub fn exp_da_classe(&self, h: &regras::Habilidade) -> i32 { self.p().exp_classe.iter().find(|x| x.0 == h.classe && x.1 == h.nome).map_or(0, |x| x.2) }
    pub fn agilidade_texto(&self) -> String { let a = self.p().agilidade; let n = a / armas::RANKS; if a >= armas::AGILIDADE_MAX { format!("Nível {n}, o máximo") } else { format!("Nível {n}, rank {} de {}", a % armas::RANKS, armas::RANKS) } }
    pub fn pode_reagir(&self) -> bool { self.errou.is_some() && armas::tipo(&self.p().arma) == "espadao" }
    /// +2% de Acerto por marca separada para o próximo ataque
    pub fn acerto_marcas(&self) -> f64 { self.p().alvo_efeitos.iter().filter(|c| c.e("marcas")).map(|c| c.fixo as f64 * visoes::ACERTO_MARCA).sum() }
    pub fn marcas_alvo(&self) -> i32 { self.p().alvo_efeitos.iter().filter(|c| c.e("marcas")).map(|c| c.guardado).sum() }
    /// Queimado e Carregado: soma até o limite de 6
    fn acumular(&mut self, nome: &str, tipo: &str, elemento: &str, n: i32) {
        let l = &mut self.pm().alvo_efeitos; let i = l.iter().position(|c| c.e(tipo)).unwrap_or_else(|| { l.push(turnos::Continuo { nome: nome.into(), elemento: elemento.into(), tipo: tipo.into(), turnos: 1, ..Default::default() }); l.len() - 1 });
        l[i].guardado = (l[i].guardado + n).min(visoes::LIMITE); if tipo == "queimado" { l[i].dados = format!("{}d6", l[i].guardado); }
    }
    fn grupo_de(&self, nome: &str, r: &Rolagem, elemento: &str) -> Value { json!({"nome": nome, "fase": 3, "total": r.dados.len(), "pecas": r.dados.iter().take(12).map(|(f, v, _)| json!({"faces": f, "valor": v, "final": v.to_string(), "cor": null, "base": calc::cor_elemento(elemento), "elementar": true})).collect::<Vec<_>>()}) }
    fn inundar(&mut self) -> (String, Value) { let n = self.s.nivel; let r = self.dado.avaliar("3d6", 0.0); (format!("Inundar: {} × {n} do nível = {}. Cure um aliado à sua escolha.", r.texto, r.total * n), self.grupo_de("Inundar", &r, "Hydro")) }
    /// Gelo Sólido (Defesa temporária) e Estruturado (HP temporário): 2d6 × nível, até o fim do combate
    fn ativar_visao(&mut self) -> Result<Value, String> {
        let e = regras::elem(&self.p().visao); if e != "Cryo" && e != "Geo" { return Err("Essa Visão não tem o que ativar.".into()); } let nome = visoes::efeito(&e).map_or("", |x| x.0); let n = self.s.nivel; let r = self.dado.avaliar("2d6", 0.0); let v = r.total * n; self.aplicar_em_si(); let p = self.pm(); p.passiva = v; p.passiva_total = v;
        let t = format!("{} × {n} do nível = {v} de {}", r.texto, if e == "Cryo" { "Defesa temporária" } else { "HP temporário" }); self.anotar(nome.into(), t.clone()); self.mudou();
        Ok(json!({"linhas": [{"nome": "", "grupos": [self.grupo_de(nome, &r, &e)]}], "placas": [{"titulo": nome, "dano": format!("+{v}"), "cor": "#2F3A5A", "texto": t, "margem": "", "acertou": true}], "alvo": null}))
    }
    /// Cryo e Geo também aplicam o elemento em quem usa a habilidade
    fn aplicar_em_si(&mut self) { let e = regras::elem(&self.p().visao); if e == "Cryo" || e == "Geo" { self.pm().elemento_proprio = e; } }
    /// o que a Visão está fazendo agora
    pub fn estado_visao(&self) -> String {
        let p = self.p(); let memo = if self.tem_memo() { ". O Dano Físico extra vale também para o Memosprite" } else { "" }; match regras::elem(&p.visao).as_str() {
            "Cryo" if p.passiva > 0 => format!("Ativo: +{} de Defesa{memo}", p.passiva), "Geo" if p.passiva > 0 => format!("Ativo: {} de {} de HP temporário{memo}", p.passiva, p.passiva_total),
            "Imaginário" => if p.visao_carga >= visoes::ENERGIA_IMPEDIMENTO { "Energia cheia: o próximo ataque que acertar aplica Impedimento".into() } else { format!("Energia: {} de {}", p.visao_carga, visoes::ENERGIA_IMPEDIMENTO) },
            "Hydro" => format!("Habilidades usadas: {} de {}", p.visao_carga, visoes::HABILIDADES_INUNDAR), "Dendro" => format!("+{} no dano elemental", visoes::metade_maestria(self.s.maestria)), "Quantum" => format!("−{} de Defesa", 25 * self.s.nivel), _ => String::new() }
    }
    /// tira da Vida do alvo, se ela estiver sendo acompanhada; quando ele cai, os efeitos acabam
    fn ferir_alvo(&mut self, dano: i32) -> Value {
        let p = self.pm(); if let Some(c) = p.alvo_efeitos.iter_mut().find(|c| c.e("acumulo") && dano > 0) { c.guardado += dano; return json!(format!("{}: {dano} de dano guardados, {} no total", c.nome, c.guardado)); }
        if p.alvo_vida <= 0 || dano <= 0 { return Value::Null; }
        p.alvo_vida = (p.alvo_vida - dano).max(0); if p.alvo_vida == 0 { p.alvo_efeitos.retain(|c| c.fica()); return json!("O alvo caiu."); } json!(format!("Vida do alvo: {}", p.alvo_vida))
    }
    /// a Defesa do alvo agora: a que foi preenchida, com os efeitos. Pode ficar negativa
    pub fn defesa_alvo(&self) -> i32 { let p = self.p(); let tira: i32 = p.alvo_efeitos.iter().filter(|c| c.e("divergencia")).map(|c| c.fixo).sum(); (if p.alvo_efeitos.iter().any(|c| c.e("metade")) { arred(p.alvo_defesa as f64 / 2.0) } else { p.alvo_defesa }) - tira }
    /// fim do turno (Queimadura e parecidos) e começo do próximo (Parasita Dimensional): rola, tira da Vida do alvo e conta um turno
    fn passar_turno(&mut self) -> Result<Value, String> {
        let mut l = self.p().alvo_efeitos.clone(); if l.is_empty() { return Err("O alvo não tem efeitos.".into()); } l.retain(|c| !c.e("ruptura_ataques") && !c.e("marcas")); l.sort_by_key(|c| (!c.fica(), c.ordem())); // o que é da área conta o turno mesmo se o alvo cair
        let (mut grupos, mut placas, mut alvo) = (Vec::new(), Vec::new(), Value::Null);
        for mut c in l {
            if let Some(x) = self.p().alvo_efeitos.iter().find(|x| x.nome == c.nome) { c.guardado = x.guardado; } // pode ter crescido neste mesmo turno
            let quando = if c.e("adiado") { "início do turno do inimigo" } else if c.no_inicio() { "início do turno" } else { "fim do turno" }; let (maxima, atual) = (self.p().alvo_vida_max, self.p().alvo_vida); let (dano, mut texto);
            if c.e("adiado") { dano = c.guardado; texto = format!("{dano} de dano guardado.\n{}.", turnos::Continuo::irredutivel()); }
            else if c.e("acumulo") { if c.turnos > 1 { dano = 0; texto = format!("{} de dano guardado até agora.", c.guardado); } else { dano = c.guardado * c.fixo.max(1); texto = format!("{} de dano guardado{}.\n{}.", c.guardado, if c.fixo > 1 { format!(" × {} = {dano}", c.fixo) } else { String::new() }, turnos::Continuo::irredutivel()); } }
            else if !c.tipo.is_empty() && !c.e("queimado") { dano = 0; let d = c.descricao(""); texto = if d.is_empty() { d } else { format!("{d}.") }; }
            else if c.terreno { dano = 0; texto = "Vale para todos os inimigos na área.".to_string(); } else if !c.quebra.is_empty() {
                if c.novo { if let Some(x) = self.pm().alvo_efeitos.iter_mut().find(|x| x.nome == c.nome) { x.novo = false; } continue; }
                dano = 0; texto = "O alvo não foi atacado.".to_string();
            } else if c.vida > 0 {
                dano = calc::arred(maxima as f64 * c.vida as f64 / 100.0); texto = if maxima > 0 { format!("{}% de {maxima} de Vida Máxima = {dano}", c.vida) } else { "Sem dano: preencha a Vida máxima do alvo.".into() };
                let feito = if atual > 0 { dano.min(atual) } else { dano }; let cura = calc::arred(feito as f64 / 2.0).min(self.p().vida_perdida).max(0); if maxima > 0 { self.pm().vida_perdida -= cura; texto += &format!("\nVocê recuperou {cura} de Vida."); }
            } else {
                let r = self.dado.avaliar(&c.dados, 0.0); dano = r.total + c.fixo; texto = if c.fixo > 0 { format!("{} + {} de Maestria = {dano}", r.texto, c.fixo) } else { format!("{} = {dano}", r.texto) };
                let pc: Vec<Value> = r.dados.iter().take(12).map(|(f, v, _)| json!({"faces": f, "valor": v, "final": v.to_string(), "cor": null, "base": calc::cor_elemento(&c.elemento), "elementar": true})).collect(); grupos.push(json!({"nome": c.nome, "fase": 2, "total": r.dados.len(), "pecas": pc}));
            }
            let resta = if c.sem_fim() { c.turnos } else { c.turnos - 1 }; { let p = self.pm(); if let Some(x) = p.alvo_efeitos.iter_mut().find(|x| x.nome == c.nome) { x.turnos = resta; } p.alvo_efeitos.retain(|x| x.turnos > 0); }
            texto += &match resta { _ if c.sem_fim() => "\nContinua até o fim do combate.".to_string(), 0 if !c.quebra.is_empty() => "\nO efeito acabou sem quebrar.".to_string(), 0 => "\nO efeito acabou.".to_string(), 1 => "\nFalta 1 turno.".into(), n => format!("\nFaltam {n} turnos.") };
            let texto = texto.trim_start().to_string(); let t = format!("{}: {quando}", c.nome); self.anotar(t.clone(), texto.replace('\n', "   •   ")); placas.push(json!({"titulo": t, "dano": if dano > 0 { format!("{dano} de dano") } else { String::new() }, "cor": "#35508C", "texto": texto, "margem": "", "acertou": true}));
            let a = self.ferir_alvo(dano); if !a.is_null() { alvo = a; } if atual > 0 && self.p().alvo_vida == 0 { break; }
        }
        if placas.is_empty() { alvo = json!("O turno passou."); }
        self.mudou(); Ok(json!({"linhas": [{"nome": "", "grupos": grupos}], "placas": placas, "alvo": alvo}))
    }
    /// Terreno difícil: o inimigo rola o acerto duas vezes e fica com a maior. Quanto maior, pior: só acerta quem tira até a própria chance
    fn acerto_inimigo(&mut self) -> Result<Value, String> {
        if !self.p().alvo_efeitos.iter().any(|c| c.terreno) { return Err("Não há terreno difícil.".into()); }
        let (a, b) = ((self.dado.rolar)(100), (self.dado.rolar)(100)); let maior = a.max(b); let t = "Acerto do inimigo".to_string(); let d = format!("Terreno difícil: tirou {a} e {b}. Vale a maior: {maior}.\nO inimigo acerta se a chance de acerto dele for {maior}% ou mais."); self.anotar(format!("{t}: {maior}"), d.replace('\n', "   •   "));
        let peca = |v: i32, vale: bool| json!({"faces": 100, "valor": 0, "final": v.to_string(), "cor": if vale { "#C2622D" } else { "#8C8780" }, "base": "#35508C"});
        Ok(json!({"linhas": [{"nome": "", "grupos": [{"nome": "Acerto do inimigo", "fase": 0, "total": 2, "pecas": [peca(a, a >= b), peca(b, b > a)]}]}], "placas": [{"titulo": t, "dano": format!("Tirou {maior}"), "cor": "#2F3A5A", "texto": d, "margem": "", "acertou": true}], "alvo": null}))
    }
    fn etapas(&self, g: &Golpe) -> Vec<Value> {
        let mut r = Vec::new(); let cem = |nome: &str, fase: i32, n: i32, cor: Option<&str>| json!({"nome": nome, "fase": fase, "total": 1, "pecas": [{"faces": 100, "valor": 0, "final": n.to_string(), "cor": cor, "base": "#35508C"}]});
        if g.rolou_desvio { r.push(cem("Desvio", -1, inteiros(g.dado_desvio, g.desvio, g.desviou).0, Some(if g.desviou { "#2F8F8A" } else { "#8C8780" }))); }
        if !g.automatico { r.push(cem("Acerto", 0, inteiros(g.dado_acerto, g.chance, g.acertou).0, Some(if g.acertou { "#4E8A3E" } else { "#8C8780" }))); }
        if !g.acertou { return r; }
        if !g.metade { r.push(cem("Crítico", 1, inteiros(g.dado_critico, g.chance_critico, g.critico).0, if g.critico { Some("#C2622D") } else { None })); }
        if !g.dano.dados.is_empty() { r.push(if g.elemento.is_empty() { json!({"nome": "Dano", "fase": 2, "total": g.dano.dados.len(), "pecas": comuns(&g.dano)}) } else { let mut x = self.grupo_de(&format!("Dano {}", g.elemento), &g.dano, &g.elemento); x["fase"] = json!(2); x }); }
        if let Some(x) = &g.reacao { if !g.dano_reacao.dados.is_empty() {
            let pc: Vec<Value> = g.dano_reacao.dados.iter().take(12).map(|(f, v, t)| json!({"faces": f, "valor": v, "final": v.to_string(), "cor": null, "base": calc::cor_reacao(t, x, &self.r.elementos), "elementar": true})).collect();
            r.push(json!({"nome": x.nome, "fase": 2, "total": g.dano_reacao.dados.len(), "pecas": pc}));
        } }
        for (nome, q, _) in g.extras.iter().filter(|x| !x.1.dados.is_empty()) { r.push(json!({"nome": nome, "fase": 2, "total": q.dados.len(), "pecas": q.dados.iter().take(12).map(|(f, v, _)| json!({"faces": f, "valor": v, "final": v.to_string(), "cor": null, "base": "#5F6B7A", "elementar": true})).collect::<Vec<_>>()})); }
        for (_, q, _) in &g.quebras { r.push(json!({"nome": "Estilhaçar", "fase": 2, "total": q.dados.len(), "pecas": q.dados.iter().take(12).map(|(f, v, _)| json!({"faces": f, "valor": v, "final": v.to_string(), "cor": null, "base": if g.quebra_elemental { calc::cor_elemento(&g.elemento) } else { "#5F6B7A" }, "elementar": true})).collect::<Vec<_>>()})); }
        r
    }
    /// monta o quadro do resultado e anota no Registro
    fn mostrar(&mut self, quem: &str, g: &Golpe) -> Value {
        let (ia, ic, id) = (inteiros(g.dado_acerto, g.chance, g.acertou), inteiros(g.dado_critico, g.chance_critico, g.critico), inteiros(g.dado_desvio, g.desvio, g.desviou)); let mut d = String::new();
        if g.rolou_desvio { d += &format!("Desvio do alvo: tirou {}, precisava de {} ou menos. {}\n", id.0, id.1, if g.desviou { format!("Desviou: −{}% no acerto.", id.1) } else { "Não desviou.".into() }); }
        d += &if g.automatico { "1ª rolagem (acerto): automática".to_string() } else { format!("1ª rolagem (acerto): tirou {}, precisava de {} ou menos", ia.0, ia.1) };
        let mg = if g.automatico { String::new() } else { margem(ia.0, ia.1, g.acertou) }; let no_log = |d: &str| (if mg.is_empty() { d.to_string() } else { format!("{d}\n{mg}") }).replace('\n', "   •   ");
        if !g.acertou { let t = format!("{quem} errou"); self.anotar(t.clone(), no_log(&d)); return json!({"titulo": t, "dano": "", "cor": "#8C8780", "texto": d, "margem": mg, "acertou": false}); }
        d += &if g.metade { "\nReação do Espadão: o erro virou acerto, sem crítico".to_string() } else { format!("\n2ª rolagem (crítico): tirou {}, precisava de {} ou menos. {}", ic.0, ic.1, if g.critico { "Crítico!" } else { "Não foi crítico." }) };
        if !g.especial.is_empty() { d += &format!("\n{}", g.especial); }
        d += &format!("\nDano{}: {} + {} = {}", if g.elemento.is_empty() { String::new() } else { format!(" {}", g.elemento) }, g.dano.texto, g.fixo, g.dano.total + g.fixo);
        let ficha = self.p().alvo_defesa; if g.critico { d += &format!(" × {} do crítico", nm(g.mult_critico)); } if g.mult_bonus != 1.0 { d += &format!(" × {} do bônus", nm(g.mult_bonus)); } if g.critico || g.mult_bonus != 1.0 { d += &format!(" = {}", g.total); }
        if let Some(x) = &g.reacao { d += &if x.dano == "-" { format!("\n{}: sem dano, só o efeito", x.nome) } else { format!("\n{}: {} = {}", x.nome, g.dano_reacao.texto, g.dano_reacao.total) }; }
        for (nome, q, fixo) in &g.quebras { d += &format!("\nEstilhaçar{}: {} + {} = {}. {nome} quebrou.", if g.quebra_elemental { format!(" ({})", g.elemento) } else { String::new() }, q.texto, self.fisico().1, q.total + fixo); }
        for (nome, q, n) in &g.extras { d += &if q.dados.is_empty() { format!("\n{nome}: +{n}") } else { format!("\n{nome}: {} = {}", q.texto, q.total) }; }
        let t = format!("{quem}{}", if g.critico { ": crítico" } else { " acertou" }); self.anotar(format!("{t}, {} de dano", g.soma()), no_log(&d));
        let da_reacao = g.reacao.as_ref().is_some_and(|x| x.dano != "-"); if da_reacao || !g.quebras.is_empty() || !g.extras.is_empty() { d += &format!("\nTotal: {} do ataque", g.total); if da_reacao && g.adiada { d += &format!(", e {} da reação ficam guardados", if g.metade { arred(g.dano_reacao.total as f64 / 2.0) } else { g.dano_reacao.total }); } else if da_reacao { d += &format!(" + {} da reação", g.dano_reacao.total); } if !g.quebras.is_empty() { d += &format!(" + {} do Estilhaçar", g.dano_quebra()); } for (nome, q, n) in &g.extras { d += &format!(" + {} de {nome}", q.total + n); } }
        if let Some(x) = g.reacao.as_ref().filter(|_| g.aumento > 0) { d += &format!("\n{}: +{}% no dano final, {} × {} = {}", x.nome, g.aumento, g.sem_aumento(), nm(1.0 + g.aumento as f64 / 100.0), g.inteiro()); }
        if g.metade { d += &format!("\nMetade do dano: {} ÷ 2 = {}", g.inteiro(), g.sem_defesa()); }
        if g.defesa > 0 { d += &format!("\nDefesa do alvo: {} − {} = {}", g.sem_defesa(), g.defesa, g.soma()); } else if g.defesa < 0 { d += &format!("\nDefesa do alvo em −{}: {} + {} = {}", -g.defesa, g.sem_defesa(), -g.defesa, g.soma()); } else if ficha > 0 { d += "\nIgnorou a Defesa do alvo"; }
        json!({"titulo": t, "dano": format!("{} de dano", g.soma()), "cor": if g.critico { "#C2622D" } else { "#2F3A5A" }, "texto": d, "margem": mg, "acertou": true})
    }

    // ---- porta de entrada da tela
    pub fn api(&mut self, nome: &str, a: &Value) -> Result<Value, String> {
        if let Some(h) = a["hora"].as_str() { self.hora = h.chars().take(5).collect(); }
        let r = self.disco.try_lock().ok().and_then(|mut d| d.take()); self.colher(r); if let Some(r) = self.na_visita(nome, a) { return r; } if let Some(r) = self.mesa_online(nome, a).or_else(|| self.mestre(nome, a)) { let (x, tela) = r?; return if tela { self.resposta(x) } else { Ok(x) }; } let mut extra = Value::Null;
        match nome {
            "estado" => { extra = json!({"avisos": std::mem::take(&mut self.avisos)}); }
            "corpos" => return Ok(poliedro::todos()),
            "sons" => return Ok(json!(som::batidas().iter().map(|b| B64.encode(b)).collect::<Vec<_>>())),
            "escrever" => { let ok = self.escrever(txt(a, "campo")?, txt(a, "texto")?, a["fim"].as_bool().unwrap_or(false))?; extra = json!({"ok": ok}); }
            "escolher" => self.escolher(txt(a, "campo")?, txt(a, "valor")?)?,
            "passo" => { let k = indice(a, "k", 6)?; let d = num(a, "d")?.signum() as i32; let p = self.pm(); p.atributos[k] = lim(p.atributos[k] + d, 1, 40); self.mudou(); }
            "ajuste" => {
                let n = num(a, "n")?; if n.abs() >= 1_000_000 { return Err("Número grande demais.".into()); } let n = n as i32; let (v, e, m) = (self.s.vida_max(), self.s.energia_max(), self.sm.vida_max()); let p = self.pm();
                match txt(a, "alvo")? { "vida" => { let mut n = n; if n < 0 && p.passiva > 0 && regras::elem(&p.visao) == "Geo" { let tira = p.passiva.min(-n); p.passiva -= tira; n += tira; } p.vida_perdida = lim(p.vida_perdida - n, 0, v) } "energia" => p.energia_gasta = lim(p.energia_gasta - n, 0, e), "memo" => p.memo_vida_perdida = lim(p.memo_vida_perdida - n, 0, m), _ => return Err("Alvo desconhecido.".into()) } self.mudou();
            }
            "encher" => { let p = self.pm(); match txt(a, "alvo")? { "vida" => p.vida_perdida = 0, "energia" => p.energia_gasta = 0, "memo" => p.memo_vida_perdida = 0, _ => return Err("Alvo desconhecido.".into()) } self.mudou(); }
            "zerarBonus" => { let p = self.pm(); p.bonus_ataque = 0.0; p.bonus_precisao = 0.0; p.bonus_critico = 0.0; p.bonus_maestria = 0.0; p.bonus_defesa = 0.0; p.bonus_desvio = 0.0; p.bonus_dano_critico = 0.0; p.bonus_dano = 0.0; self.mudou(); }
            "memoAtaca" => { self.pm().memo_ataca = a["v"].as_bool().unwrap_or(true); self.mudou(); }
            "atacar" => extra = self.atacar(match a["modo"].as_str().unwrap_or("") { m @ ("" | "especial" | "reacao") => m, _ => return Err("Ataque desconhecido.".into()) })?,
            "armaCondicao" => { self.pm().arma_fora = !a["v"].as_bool().unwrap_or(true); self.mudou(); }
            "trocarAlvo" => { self.pm().arma_seguidos = 0; self.errou = None; self.mudou(); }
            // EXP de habilidades: separado do EXP do nível, então gastar nunca mexe no nível do personagem
            "expHab" => { let n = num(a, "n")?; if n == 0 || n.abs() > 10_000_000 { return Err("Quantidade de EXP inválida.".into()); } let p = self.pm(); p.exp_hab = lim(p.exp_hab + n as i32, 0, EXP_MAX); self.mudou(); }
            // n positivo gasta na habilidade, negativo devolve; cada 500 é um nível, sem limite e sem mudar os números dela
            "investir" => {
                let n = num(a, "n")?; if n == 0 || n.abs() > EXP_MAX as i64 { return Err("Quantidade de EXP inválida.".into()); } let n = n as i32; let k = num(a, "k")?; let classe = match txt(a, "lista")? { "classe" => true, "hab" => false, _ => return Err("Lista desconhecida.".into()) };
                let livre = self.p().exp_hab; if n > livre { return Err(format!("Faltam {} de EXP de habilidades.", n - livre)); }
                let (titulo, antes) = if classe { let h = self.r.habilidades.get(k as usize).filter(|h| h.classe == self.p().classe).ok_or("Habilidade desconhecida.")?; (h.nome.clone(), self.exp_da_classe(h)) } else { let h = self.p().personalizadas.iter().find(|x| x.num as i64 == k).ok_or("Habilidade desconhecida.")?; (h.nome.clone(), h.exp) };
                if antes + n < 0 { return Err(format!("Só há {antes} de EXP para devolver.")); } let novo = antes + n; if novo > EXP_MAX || livre - n > EXP_MAX { return Err("Passou do limite de EXP.".into()); }
                let p = self.pm(); p.exp_hab = livre - n; if classe { let c = p.classe.clone(); p.exp_classe.retain(|x| !(x.0 == c && x.1 == titulo)); if novo > 0 { p.exp_classe.push((c, titulo.clone(), novo)); } } else if let Some(x) = p.personalizadas.iter_mut().find(|x| x.num as i64 == k) { x.exp = novo; }
                self.mudou(); if novo / EXP_HAB > antes / EXP_HAB { let t = titulo.trim(); self.anotar(format!("{} subiu para o nível {}", if t.is_empty() { "Habilidade" } else { t }, novo / EXP_HAB), String::new()); }
            }
            // Agilidade: cada rank gasta 100 do EXP de habilidades
            "agilidade" => {
                let d = num(a, "d")?.signum() as i32; let livre = self.p().exp_hab; let p = self.pm(); if d == 0 || !(0..=armas::AGILIDADE_MAX).contains(&(p.agilidade + d)) { return Err("A Agilidade já está no limite.".into()); }
                if d > 0 && livre < armas::EXP_RANK { return Err(format!("Faltam {} de EXP de habilidades.", armas::EXP_RANK - livre)); } p.agilidade += d; p.exp_hab = lim(p.exp_hab - d * armas::EXP_RANK, 0, EXP_MAX); let t = format!("Agilidade: {}", if d > 0 { "gastou 100 de EXP" } else { "devolveu 100 de EXP" }); let x = self.agilidade_texto(); self.anotar(t, x); self.mudou();
            } "passarTurno" => extra = self.passar_turno()?, "acertoInimigo" => extra = self.acerto_inimigo()?,
            "ativarVisao" => extra = self.ativar_visao()?, "tirarVisao" => { self.pm().passiva = 0; self.mudou(); } "tirarElemento" => { self.pm().elemento_proprio.clear(); self.mudou(); }
            // separa marcas para o acerto do próximo ataque, ou devolve
            // marcas que outro jogador deixou no alvo: a ficha de quem usa a Sobrecarga não sabe delas sozinha
            "marcasAlvo" => { let d = num(a, "d")?.signum() as i32; if d > 0 { self.acumular("Carregado", "marcas", "Electro", 1); } else if d < 0 { let l = &mut self.pm().alvo_efeitos; if let Some(c) = l.iter_mut().find(|c| c.e("marcas")) { c.guardado = (c.guardado - 1).max(0); } l.retain(|c| !c.e("marcas") || c.guardado > 0 || c.fixo > 0); } self.mudou(); }
            "marca" => { let d = num(a, "d")?.signum() as i32; if let Some(c) = self.pm().alvo_efeitos.iter_mut().find(|c| c.e("marcas")) { if (d > 0 && c.guardado > 0) || (d < 0 && c.fixo > 0) { c.guardado -= d; c.fixo += d; } } self.mudou(); }
            "fimCombate" => { let p = self.pm(); p.alvo_efeitos.clear(); p.arma_seguidos = 0; p.passiva = 0; p.visao_carga = 0; p.elemento_proprio.clear(); for h in &mut p.personalizadas { h.efeito_ativo = false; } self.anotar("Fim do combate".into(), "Os efeitos acabaram.".into()); self.mudou(); }
            "tirarEfeito" => { let n = txt(a, "nome")?.to_string(); self.pm().alvo_efeitos.retain(|c| c.nome != n); self.mudou(); }
            "rolar" => {
                let e = txt(a, "expr")?.trim().to_string(); if !dado::valido(&e) { return Ok(json!({"ok": false})); } let r = self.dado.avaliar(&e, 0.0); self.anotar(format!("{e} = {}", r.total), r.texto.clone());
                let grupos = if r.dados.is_empty() { vec![] } else { vec![json!({"nome": e, "fase": 0, "total": r.dados.len(), "pecas": comuns(&r)})] }; extra = json!({"ok": true, "linhas": [{"nome": "", "grupos": grupos}], "total": format!("Total: {}", r.total)});
            }
            "habilidade" => {
                let h = self.r.habilidades.get(num(a, "i")? as usize).cloned().ok_or("Habilidade desconhecida.")?; if h.classe != self.p().classe { return Err("Essa habilidade é de outra classe.".into()); } if self.energia() < h.custo { return Err("Sem energia.".into()); }
                let t = calc::efeito(&h.efeito, &self.s); let r = self.dado.rolar_no_texto(&t); self.pm().energia_gasta += h.custo;
                // cada rolagem do texto tem a sua soma: algumas só valem numa condição, então não são somadas entre si
                let contas: Vec<String> = r.iter().map(|(_, x)| format!("{} = {}", x.texto, x.total)).collect(); let conta = if contas.is_empty() { "Sem dados para rolar.".to_string() } else { contas.join("\n") };
                let mut notas = Vec::new(); let mut grupos: Vec<Value> = r.iter().map(|(t, x)| json!({"nome": t, "fase": 2, "total": x.dados.len(), "pecas": comuns(x)})).collect();
                self.aplicar_em_si(); let inunda = if regras::elem(&self.p().visao) == "Hydro" { let p = self.pm(); p.visao_carga += 1; p.visao_carga >= visoes::HABILIDADES_INUNDAR } else { false }; if inunda { self.pm().visao_carga = 0; let (n, gr) = self.inundar(); notas.push(n); grupos.push(gr); }
                extra = json!({"notas": notas, "linhas": [{"nome": "", "grupos": grupos}], "placas": [{"titulo": h.nome, "dano": if r.len() == 1 { r[0].1.total.to_string() } else { String::new() }, "cor": "#2F3A5A", "texto": conta, "margem": "", "acertou": true}], "alvo": null});
                self.anotar(if h.custo > 0 { format!("{}, {} de energia", h.nome, h.custo) } else { h.nome }, conta.replace('\n', "   •   ")); if let Some((t, d)) = notas.first().and_then(|n| n.split_once(": ")) { self.anotar(t.into(), d.into()); } self.mudou();
            }
            // habilidades personalizadas e inventário
            "anotarNovo" | "anotarApagar" => {
                let (apaga_hab, self_pode) = (nome == "anotarApagar" && txt(a, "lista")? == "hab", self.apaga_habilidade());
                let l = match txt(a, "lista")? { "hab" => &mut self.pm().personalizadas, "item" => &mut self.pm().itens, _ => return Err("Lista desconhecida.".into()) };
                if apaga_hab && !self_pode { return Err("Na mesa online, só o mestre apaga habilidades.".into()); } if nome == "anotarNovo" { if l.len() >= 300 { return Err("A lista está cheia: o limite é 300.".into()); } let x = Anotado::default(); extra = json!({"num": x.num}); l.push(x); } else { let k = num(a, "num")?; let volta: i32 = l.iter().filter(|x| x.num as i64 == k).map(|x| x.exp).sum(); l.retain(|x| x.num as i64 != k); let p = self.pm(); p.exp_hab = lim(p.exp_hab + volta, 0, EXP_MAX); } self.mudou();
            }
            // o que a habilidade personalizada causa
            "habRolar" => {
                let k = num(a, "num")?; let x = self.p().personalizadas.iter().find(|x| x.num as i64 == k).ok_or("Habilidade desconhecida.")?; let (n, l) = (x.titulo(), x.rolagens()); if l.is_empty() { return Err("Escreva o dado antes. Exemplos: 1d20 ou 2d6 + 3.".into()); }
                let (dano, conta, grupos) = self.rolar_lista(&l);
                extra = json!({"notas": [], "linhas": [{"nome": "", "grupos": grupos}], "placas": [{"titulo": n, "dano": dano, "cor": "#2F3A5A", "texto": conta, "margem": "", "acertou": true}], "alvo": null}); self.anotar(n, conta);
            }
            "habStatus" => {
                let (k, v) = (num(a, "num")?, txt(a, "valor")?.to_string()); if !v.is_empty() && !calc::STATUS_BONUS.contains(&v.as_str()) { return Err("Essa opção não existe.".into()); }
                // 10 de Ataque não vira 1000% de Crítico: entre número e porcentagem, o valor recomeça
                let x = self.pm().personalizadas.iter_mut().find(|x| x.num as i64 == k).ok_or("Habilidade desconhecida.")?; if v.is_empty() || calc::em_porcento(&v) != calc::em_porcento(&x.efeito_status) { x.efeito_valor = 0.0; } x.efeito_status = v; self.mudou();
            }
            // quantos turnos de um efeito a habilidade aplica no alvo; 0 tira
            "habAplica" => {
                let (k, q, n) = (num(a, "num")?, num(a, "turnos")?, txt(a, "nome")?.to_string()); if !turnos::da_lista(&n) { return Err("Efeito desconhecido.".into()); } let x = self.pm().personalizadas.iter_mut().find(|x| x.num as i64 == k).ok_or("Habilidade desconhecida.")?;
                if q <= 0 { x.aplica.retain(|y| y.0 != n); } else { let q = q.min(turnos::maximo(&n) as i64) as i32; match x.aplica.iter_mut().find(|y| y.0 == n) { Some(y) => y.1 = q, None => x.aplica.push((n, q)) } } self.mudou();
            }
            // usar no combate: rola o dado, ativa o efeito temporário e aplica os efeitos no alvo
            "habUsar" => {
                let k = num(a, "num")?; let h = self.p().personalizadas.iter().find(|x| x.num as i64 == k).ok_or("Habilidade desconhecida.")?.clone(); if !h.pode_ativar() { return Err("Escreva o nome ou o que a habilidade faz antes.".into()); }
                let (n, l, t) = (h.titulo(), h.rolagens(), h.efeito_texto()); let (mut linhas, mut dano, mut grupos, mut notas) = (Vec::new(), String::new(), Vec::new(), Vec::new());
                if !l.is_empty() { let conta; (dano, conta, grupos) = self.rolar_lista(&l); linhas.push(conta); }
                if !h.efeito_ativo && (!t.is_empty() || (l.is_empty() && h.aplica.is_empty())) { if let Some(x) = self.pm().personalizadas.iter_mut().find(|x| x.num as i64 == k) { x.efeito_ativo = true; } linhas.push(if t.is_empty() { "Ativada.".into() } else { format!("Ativada: {t}") }); }
                let fisico = self.fisico().1; for (nome, q) in &h.aplica { let Some(c) = turnos::da_habilidade(nome, *q, &self.r.reacoes, self.s.maestria, self.s.nivel) else { continue }; notas.push(if c.descricao("").is_empty() { format!("{nome}: {q} {} no alvo", turnos::unidade(nome, *q)) } else if c.e("marcas") { format!("{nome}: +{q} {} no alvo", turnos::unidade(nome, *q)) } else { format!("{nome}, {q} {}: {}", turnos::unidade(nome, *q), c.descricao(&fisico)) }); if c.e("marcas") { self.acumular("Carregado", "marcas", "Electro", *q); } else { turnos::juntar(&mut self.pm().alvo_efeitos, vec![c]); } }
                if linhas.is_empty() && notas.is_empty() { linhas.push("Já está ativada.".into()); } if linhas.is_empty() { linhas.push("Efeitos aplicados no alvo.".into()); }
                extra = json!({"notas": notas, "linhas": [{"nome": "", "grupos": grupos}], "placas": [{"titulo": n, "dano": dano, "cor": "#2F3A5A", "texto": linhas.join("\n"), "margem": "", "acertou": true}], "alvo": null}); self.anotar(n, linhas.iter().chain(&notas).cloned().collect::<Vec<_>>().join("   •   ")); self.mudou();
            }
            "habAtivar" => {
                let (k, liga) = (num(a, "num")?, a["liga"].as_bool().unwrap_or(false)); let x = self.pm().personalizadas.iter_mut().find(|x| x.num as i64 == k).ok_or("Habilidade desconhecida.")?; let t = x.efeito_texto(); if liga && !x.pode_ativar() { return Err("Escreva o nome ou o que a habilidade faz antes.".into()); }
                if x.efeito_ativo != liga { x.efeito_ativo = liga; let n = x.titulo(); self.anotar(format!("{n}: {}", if liga { "ativada" } else { "encerrada" }), t); self.mudou(); }
            }
            "itemPasso" => { let (k, d) = (num(a, "num")?, num(a, "d")?.signum() as i32); if let Some(x) = self.pm().itens.iter_mut().find(|x| x.num as i64 == k) { x.quantidade = lim(x.quantidade + d, 0, 999_999); } self.mudou(); }
            "informacoes" => return Ok(crate::visao::informacoes(&self.r)),
            "estoque" => return Ok(self.estoque()),
            "estoqueTirar" | "estoqueSalvar" | "estoqueApagar" | "estoqueImagem" => return self.mexer_estoque(nome, a),
            "estoqueCopia" => extra = self.por_copia(a)?,
            "estoqueItem" => { let c = self.copia_do_estoque(a)?; extra = self.por_copia(&c)?; }
            "dinheiroPasso" => { let d = num(a, "d")?.signum() as i32; let p = self.pm(); p.dinheiro = lim(p.dinheiro + d, 0, DINHEIRO_MAX); self.mudou(); }
            "xp" => { let n = num(a, "n")?; if n == 0 || n.abs() > 10_000_000 { return Err("Quantidade de XP inválida.".into()); } let antes = self.s.nivel;
                // tirar XP volta no máximo um nível por vez: para no começo do nível anterior e nunca fica abaixo de 0
                let xp = self.p().xp; let piso = if n > 0 { 0 } else { self.cfg.niveis.iter().filter(|x| x.nivel < antes && x.xp < xp).max_by_key(|x| x.nivel).map_or(0, |x| x.xp).max(0) }; self.pm().xp = lim(xp + n as i32, piso, 100_000_000); self.mudou(); let agora = self.s.nivel; if agora != antes { self.anotar(format!("{} para o nível {agora}", if agora > antes { "Subiu" } else { "Voltou" }), String::new()); } }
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
            "trocar" => { let i = indice(a, "i", self.lista.len())?; self.exigir_salvo()?; self.errou = None; self.i = i; self.mudou(); }
            "novo" => { self.exigir_salvo()?; self.errou = None; let p = novo(&self.r); self.lista.push(p); self.i = self.lista.len() - 1; self.calcular(); self.salvar(); }
            "excluir" => { if !self.salvar() { return Err(self.erro_salvar.clone().unwrap_or_default()); } self.loja.excluir(&self.p().id).map_err(|e| format!("Não consegui excluir.\n{e}"))?; if self.nuvem.itens.contains_key(&self.p().id) { let id = self.p().id.clone(); self.nuvem.apagar.push(id); self.nuvem.guardar(&self.loja.pasta)?; } let i = self.i; self.lista.remove(i); if self.lista.is_empty() { self.lista.push(novo(&self.r)); } self.i = 0; self.calcular(); self.salvar(); }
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
    fn resposta(&self, extra: Value) -> Result<Value, String> { Ok(json!({"v": self.tela(), "x": extra})) }
    fn trocar_regras(&mut self, r: Regras) { self.r = r; for p in &mut self.lista { ajustar(p, &self.r); } self.mudou(); }
    pub fn guardar_nova(&mut self, n: Option<atualizacao::Nova>) { self.nova = n; }
    pub fn nova(&self) -> Option<atualizacao::Nova> { self.nova.clone() }
}
fn comuns(r: &Rolagem) -> Vec<Value> { r.dados.iter().take(12).map(|(f, v, _)| json!({"faces": f, "valor": v, "final": v.to_string(), "cor": null, "base": "#35508C"})).collect() }
pub(crate) fn novo(r: &Regras) -> Personagem { let mut p = Personagem { arma: r.armas[0].clone(), visao: r.visoes[0].clone(), classe: r.classes[0].clone(), rank: r.ranks[r.ranks.len() - 1].clone(), desvio_base: true, ..Default::default() }; ajustar(&mut p, r); p }
pub(crate) fn ajustar(p: &mut Personagem, r: &Regras) {
    p.xp = p.xp.max(0);
    if !p.desvio_base { p.desvio_base = true; if p.alvo_desvio == 0.0 { p.alvo_desvio = 0.05; } } calc::arrumar(p);
    if !r.linha_arma.contains_key(&p.arma) { p.arma = r.armas[0].clone(); } if !r.bonus_classe.contains_key(&p.classe) { p.classe = r.classes[0].clone(); } if !r.visoes.contains(&p.visao) { p.visao = r.visoes[0].clone(); }
    if !r.escala.contains_key(&p.rank) { p.rank = r.ranks[r.ranks.len() - 1].clone(); } if !p.alvo_elemento.is_empty() && !r.elementos.contains(&p.alvo_elemento) { p.alvo_elemento.clear(); }
}
/// "2d6 + 8", a rolagem da arma ou do Memosprite com a conta já feita
pub fn rolagem(dados: &str, s: &Status, escala: f64) -> String { format!("{dados} + {}", arred(s.base() * escala)) }

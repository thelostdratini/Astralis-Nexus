//! O que a tela mostra, com todos os textos prontos.
use crate::calc::{self, arred, Status, SET_NOMES, SET_STATUS, TIPOS_DANO};
use crate::mesa::{rolagem, Mesa};
use crate::textos::{mil, nm, pc, pci};
use crate::{atualizacao, regras};
use serde_json::{json, Map, Value};

fn status(s: &Status, bonus: Option<[f64; 7]>) -> Vec<Value> {
    let l = [("Ataque", nm(s.ataque)), ("Precisão", pci(s.precisao)), ("Crítico", pc(s.critico)), ("Maestria Elemental", nm(s.maestria)), ("Defesa", nm(s.defesa)), ("Desvio", pc(s.desvio)), ("Dano Crítico", pc(s.dano_critico))];
    l.iter().enumerate().map(|(i, (n, v))| json!({"nome": n, "valor": v, "bonus": bonus.map_or(0, |b| if b[i] > 0.0 { 1 } else if b[i] < 0.0 { -1 } else { 0 })})).collect()
}
fn bonus_art(st: &str, v: f64) -> String { "+".to_string() + &if ["Precisão", "Desvio", "Crítico", "Dano Crítico"].contains(&st) { pc(v) } else { nm(v) } }

fn set(m: &Mesa) -> Value {
    let p = m.p();
    let pecas: Vec<Value> = (0..5).map(|k| {
        let a = &p.artefatos[k]; let q = calc::qtd_secundarios(a.estrelas); let livres = calc::pontos_livres(a);
        let antigos: Vec<String> = if a.estrelas == 0 { (0..9).filter(|j| p.set[k * 9 + j] != 0.0).map(|j| format!("{} {}", SET_STATUS[j], bonus_art(SET_STATUS[j], p.set[k * 9 + j]))).collect() } else { vec![] };
        let sec: Vec<Value> = (0..q).map(|i| {
            let st = &a.secundarios[i]; let b = calc::valor_artefato(st, a.estrelas, false); let n = a.pontos[i]; let tem = !st.is_empty();
            let op: Vec<&str> = SET_STATUS.iter().copied().filter(|x| *x != a.principal && !(0..q).any(|j| j != i && a.secundarios[j] == *x)).collect();
            json!({"nome": st, "opcoes": op, "pontos": if tem { n.to_string() } else { String::new() }, "valor": if tem { bonus_art(st, b * (1 + n) as f64) } else { String::new() },
                "cada": if !tem { String::new() } else if n == 0 { "base".into() } else { format!("{} + {}", &bonus_art(st, b)[1..], &bonus_art(st, b * n as f64)[1..]) }, "sobe": tem && livres > 0, "desce": tem && n > 0})
        }).collect();
        json!({"nome": SET_NOMES[k], "estrelas": a.estrelas, "principal": a.principal, "principais": calc::SET_PRINCIPAIS[k], "valor": bonus_art(&a.principal, calc::valor_artefato(&a.principal, a.estrelas, true)), "livres": livres,
            "livresTexto": if livres < 0 { format!("{} a mais, tire com ▼", -livres) } else if livres == 1 { "Resta 1".into() } else { format!("Restam {livres}") }, "antigos": antigos.join(", "), "secundarios": sec, "imagem": p.set_imagens[k]})
    }).collect();
    let total: Vec<String> = (0..9).map(|j| (j, (0..5).map(|k| calc::set_peca(p, k, j)).sum::<f64>())).filter(|(_, v)| *v != 0.0).map(|(j, v)| format!("{} {}", SET_STATUS[j], bonus_art(SET_STATUS[j], v))).collect();
    let e = p.artefatos[0].estrelas; let iguais = if p.artefatos.iter().all(|a| a.estrelas == e) { e } else { 0 };
    json!({"pecas": pecas, "total": total.join("  •  "), "todos": iguais, "desfazer": m.pode_desfazer_set()})
}

fn nivel(m: &Mesa) -> Value {
    let (p, n) = (m.p(), m.s.nivel); let mut o: Vec<(usize, _)> = m.cfg.niveis.iter().copied().enumerate().collect(); o.sort_by_key(|x| x.1.nivel);
    let prox = o.iter().find(|x| x.1.nivel > n).map(|x| x.1); let de = o.iter().find(|x| x.1.nivel == n).map_or(0, |x| x.1.xp); let pts = m.pontos();
    let linhas: Vec<Value> = o.iter().enumerate().map(|(i, (orig, x))| {
        let d = if i == 0 { 0 } else { x.xp - o[i - 1].1.xp };
        json!({"i": orig, "nivel": x.nivel, "sobe": if i == 0 { "–".to_string() } else if d > 0 { format!("+{}", mil(d as i64)) } else { mil(d as i64) }, "ruim": i > 0 && d <= 0, "atual": x.nivel == n, "passou": x.nivel <= n, "primeiro": i == 0})
    }).collect();
    json!({"titulo": format!("Nível {n}"), "pontos": if pts >= 0 { format!("Pontos de atributo para gastar: {pts}") } else { format!("Você gastou {} pontos a mais que o permitido.", -pts) },
        "barra": prox.map_or(1.0, |x| if x.xp <= de { 1.0 } else { ((p.xp - de) as f64 / (x.xp - de) as f64).clamp(0.0, 1.0) }), "barraTexto": prox.map_or(format!("{} XP (nível máximo)", mil(p.xp as i64)), |x| format!("{} / {} XP", mil(p.xp as i64), mil(x.xp as i64))), "linhas": linhas,
        "erro": (1..o.len()).find(|&k| o[k].1.xp <= o[k - 1].1.xp).map(|k| format!("O nível {} precisa de mais XP que o nível {}.", o[k].1.nivel, o[k - 1].1.nivel)).unwrap_or_default()})
}

pub fn nuvem(m: &Mesa) -> Value { json!({"codigo": m.nuvem.codigo, "sala": m.nuvem.sala, "mestre": m.nuvem.mestre}) }
pub fn cfg(m: &Mesa) -> Value { json!({"som": m.cfg.som, "bordas": m.cfg.bordas, "pasta": m.loja.pasta.display().to_string()}) }
pub fn montar(m: &Mesa) -> Value {
    let (p, s, r) = (m.p(), &m.s, &m.r); let esc = m.escala(); let pts = m.pontos(); let usados: i32 = p.atributos.iter().map(|a| a - 5).sum();
    let mut nomes: Vec<String> = ["atri", "alvoDesvio", "alvoVida", "alvoVidaMax", "alvoDefesa", "bonusAtaque", "bonusPrecisao", "bonusCritico", "bonusMaestria", "bonusDefesa", "bonusDesvio", "bonusDanoCritico", "bonusDano", "pontosIniciais", "dinheiro"].map(String::from).to_vec();
    nomes.extend((0..6).map(|i| format!("atributo.{i}"))); nomes.extend((0..5).map(|i| format!("artTotal.{i}"))); for i in 0..m.cfg.niveis.len() { nomes.push(format!("nivelXp.{i}")); nomes.push(format!("nivelPontos.{i}")); }
    nomes.extend(p.personalizadas.iter().map(|x| format!("habValor.{}", x.num))); nomes.extend(p.itens.iter().map(|x| format!("itemQtd.{}", x.num)));
    let (mut campos, mut dicas) = (Map::new(), Map::new());
    for (l, n) in [(&p.personalizadas, "hab"), (&p.itens, "item")] { for x in l { campos.insert(format!("{n}Nome.{}", x.num), json!(x.nome)); campos.insert(format!("{n}Descricao.{}", x.num), json!(x.descricao)); } }
    for x in &p.personalizadas { campos.insert(format!("habDado.{}", x.num), json!(x.dado)); campos.insert(format!("habEfeito.{}", x.num), json!(x.efeito)); }
    for n in nomes { if let Some((c, v)) = m.campo(&n) { campos.insert(n.clone(), json!(c.texto(v))); dicas.insert(n, json!(c.dica())); } }
    for (n, v) in [("nome", &p.nome), ("titulo", &p.titulo), ("idade", &p.idade), ("altura", &p.altura), ("anotacoes", &p.anotacoes), ("armaDescricao", &p.arma_descricao), ("memoNome", &p.memo_nome), ("dados", &p.dados), ("memoDados", &p.memo_dados)] { campos.insert(n.into(), json!(v)); }
    let conta = match s.status_dano.as_str() { "Ataque" => format!("{} de Ataque", nm(s.ataque)), "Maestria Elemental" => format!("{} de Maestria", nm(s.maestria)), _ => format!("({} de Ataque + {} de Maestria)", nm(s.ataque), nm(s.maestria)) };
    let com = calc::chance_acerto(s.precisao + m.acerto_marcas(), p.alvo_desvio); let rolagem_arma = rolagem(&calc::dados_arma(p), s, esc);
    json!({
        "nuvem": nuvem(m), "visita": null, "versao": atualizacao::curta(atualizacao::VERSAO), "celular": m.celular, "erroSalvar": m.erro_salvar,
        "cfg": cfg(m),
        "nomes": m.lista.iter().map(Mesa::nome_de).collect::<Vec<_>>(), "atual": m.i, "id": p.id, "campos": campos, "dicas": dicas,
        "escolhas": {"arma": p.arma, "classe": p.classe, "visao": p.visao, "sexo": p.sexo, "rank": p.rank, "tipoDano": s.status_dano, "alvoElemento": if p.alvo_elemento.is_empty() { "Nenhum" } else { &p.alvo_elemento }},
        "opcoes": {"arma": r.armas, "classe": r.classes, "visao": r.visoes, "sexo": ["Masculino", "Feminino"], "rank": r.ranks, "tipoDano": TIPOS_DANO, "habStatus": calc::STATUS_BONUS, "habAplica": crate::turnos::DA_HABILIDADE, "alvoElemento": std::iter::once("Nenhum".to_string()).chain(r.elementos.iter().cloned()).collect::<Vec<_>>()},
        "imagens": {"retrato": p.retrato, "arma": p.arma_imagem, "memo": p.memo_imagem},
        "cab": {"nome": Mesa::nome_de(p), "titulo": p.titulo.trim(), "linha": format!("Nível {}  •  {}  •  {}", s.nivel, p.classe, p.arma), "elemento": regras::elem(&p.visao)},
        "vida": [m.vida(), s.vida_max()], "energia": [m.energia(), s.energia_max()], "status": status(s, Some(calc::bonus_temporario(p))),
        "rolagem": format!("Rolagem: {rolagem_arma}"), "conta": format!("{conta} × {} (Rank {}) = {}", nm(esc), p.rank, arred(s.base() * esc)),
        "pontos": {"n": pts, "titulo": if pts < 0 { "Pontos gastos a mais" } else if pts == 1 { "Ponto para gastar" } else { "Pontos para gastar" }, "detalhe": format!("{} iniciais + {} dos níveis. Usou {usados}.", m.cfg.pontos_iniciais, pts + usados - m.cfg.pontos_iniciais)},
        "atributos": (0..6).map(|i| { let x = calc::modificador(p.atributos[i]); json!({"nome": calc::ATRIBUTOS[i], "mod": if x > 0 { format!("+{x}") } else { x.to_string() }}) }).collect::<Vec<_>>(),
        "memo": {"tem": m.tem_memo(), "nome": m.nome_memo(), "ataca": p.memo_ataca, "vida": [m.vida_memo(), m.sm.vida_max()], "status": std::iter::once(json!({"nome": "Vida", "valor": m.sm.vida_max().to_string(), "bonus": 0})).chain(status(&m.sm, None)).collect::<Vec<_>>(), "rolagem": format!("Rolagem: {}", rolagem(&calc::dados_memo(p), &m.sm, esc))},
        "efeitoVisao": efeito_visao(m), "efeitoArma": efeito_arma(m), "elementoProprio": p.elemento_proprio,
        "efeitosProprios": p.personalizadas.iter().filter(|x| x.efeito_ativo).map(|x| json!({"num": x.num, "nome": x.titulo(), "descricao": x.descricao.trim(), "dado": x.rolagens().join(", "), "texto": x.efeito_texto()})).collect::<Vec<_>>(), "personalizadasEfeito": p.personalizadas.iter().map(|x| json!({"status": x.efeito_status, "pc": calc::em_porcento(&x.efeito_status), "ativo": x.efeito_ativo, "texto": x.efeito_texto(), "tem": x.pode_ativar(), "rola": x.rolagens().join(", "), "aplica": x.aplica.iter().map(|(n, q)| json!({"nome": n, "turnos": q, "unidade": crate::turnos::unidade(n, *q), "texto": crate::turnos::da_habilidade(n, *q, &r.reacoes, s.maestria, s.nivel).map_or(String::new(), |c| if c.e("marcas") { "Marcas que a Visão Electro usa".into() } else { c.descricao(&m.fisico().1) })})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
        "combate": {"marcasAlvo": m.reacao().and_then(crate::visoes::por_marca).map(|d| json!({"n": m.marcas_alvo(), "max": crate::visoes::LIMITE, "dados": if m.marcas_alvo() > 0 { d.repete(m.marcas_alvo()) } else { String::new() }})), "defesa": defesa(m), "efeitos": p.alvo_efeitos.iter().map(|c| json!({"nome": c.nome, "texto": c.descricao(&m.fisico().1), "turnos": c.turnos, "falta": c.falta(), "terreno": c.terreno, "marcas": if c.e("marcas") { json!([c.guardado, c.fixo]) } else { Value::Null }, "cor": calc::cor_elemento(if c.elemento.is_empty() { "Quantum" } else { &c.elemento })})).collect::<Vec<_>>(), "arma": format!("{} (Rank {}):  {rolagem_arma}", p.arma, p.rank),
            "chance": format!("Acerto {}{}\nCrítico {}   •   Dano Crítico +{}", pci(calc::chance_acerto(s.precisao + m.acerto_marcas(), 0.0)), if p.alvo_desvio > 0.0 { format!(", ou {} se o alvo desviar", pci(com)) } else { String::new() }, pci(s.critico.clamp(0.0, 1.0)), pc(s.dano_critico)),
            "reacao": m.reacao().map(|x| json!({"nome": x.nome, "dano": if x.dano == "-" { String::new() } else { calc::com_maestria(&x.dano, s) }, "efeito": calc::com_maestria(&x.efeito, s), "e1": x.e1, "e2": x.e2, "c1": calc::cor_elemento(&x.e1), "c2": calc::cor_elemento(&x.e2)}))},
        "expHab": p.exp_hab, "personalizadasExp": p.personalizadas.iter().map(|x| exp_hab(x.exp)).collect::<Vec<_>>(), "personalizadas": p.personalizadas.iter().map(|x| x.num).collect::<Vec<_>>(), "itens": p.itens.iter().map(|x| x.num).collect::<Vec<_>>(), "itensFoto": p.itens.iter().map(|x| &x.imagem).collect::<Vec<_>>(), "itensTotal": crate::textos::mil(p.itens.iter().map(|x| x.quantidade as i64).sum()),
        "habilidades": r.habilidades.iter().enumerate().filter(|(_, h)| h.classe == p.classe).map(|(i, h)| json!({"i": i, "nome": h.nome, "tipo": h.tipo, "custo": h.custo, "efeito": calc::efeito(&h.efeito, s), "exp": exp_hab(m.exp_da_classe(h)), "pode": m.energia() >= h.custo})).collect::<Vec<_>>(),
        "set": set(m), "nivel": nivel(m),
        "regras": format!("{} armas, {} classes, {} habilidades e {} reações ({}).", r.armas.len(), r.classes.len(), r.habilidades.len(), r.reacoes.len(), if m.cfg.regras.is_none() { "originais" } else { "importadas da planilha" }),
        "log": m.log.iter().take(25).map(|l| json!([l.n, l.hora, l.titulo, l.det])).collect::<Vec<_>>(),
    })
}
/// a Defesa do alvo com a Divergência e os outros efeitos; vazio quando é a que foi preenchida
fn defesa(m: &Mesa) -> String { let d = m.defesa_alvo(); if d == m.p().alvo_defesa { String::new() } else { format!("Defesa agora: {}{}", if d < 0 { "−" } else { "" }, d.abs()) } }
/// o quadro da Visão: nome e texto do efeito, como está agora e o botão de ativar, quando há
fn efeito_visao(m: &Mesa) -> Value {
    let p = m.p(); let e = regras::elem(&p.visao); let Some((nome, texto)) = crate::visoes::efeito(&e) else { return Value::Null }; let ativa = e == "Cryo" || e == "Geo";
    json!({"elemento": e, "nome": nome, "texto": texto, "estado": m.estado_visao(), "ativa": ativa, "ligada": ativa && p.passiva > 0, "cor": calc::cor_elemento(&e)})
}
/// a aba Informações adicionais: cada pasta tem itens, e cada item tem linhas de rótulo e texto. Vem das regras em uso, originais ou importadas
pub fn informacoes(r: &regras::Regras) -> Value {
    let linha = |a: &str, b: String| json!([a, b]); let item = |nome: &str, sub: String, visao: &str, linhas: Vec<Value>| json!({"nome": nome, "sub": sub, "visao": visao, "linhas": linhas});
    let visoes: Vec<Value> = r.visoes.iter().map(|v| { let e = regras::elem(v); let ef = crate::visoes::efeito(&e); let mut l: Vec<Value> = ef.iter().map(|(n, t)| linha(n, t.to_string())).collect();
        let mut re: Vec<String> = Vec::new(); for x in &r.reacoes { let outro = if x.e1 == e { &x.e2 } else if x.e2 == e { &x.e1 } else { continue }; let t = format!("{outro}: {}", x.nome); if !re.contains(&t) { re.push(t); } } if !re.is_empty() { l.push(linha("Reações com", re.join("\n"))); }
        item(&e, ef.map_or(String::new(), |x| x.0.into()), &e, l) }).collect();
    let armas: Vec<Value> = r.armas.iter().map(|a| { let t = crate::armas::tipo(a); let mut l: Vec<Value> = crate::armas::passivas(t).iter().map(|(n, x)| linha(n, x.to_string())).collect(); if let Some(e) = crate::armas::especial(t) { l.push(linha(&format!("{} (ataque especial)", e.nome), e.texto.into())); }
        item(a, r.status_arma.get(a).map_or(String::new(), |s| format!("Dano com {s}")), "", l) }).collect();
    let caminhos: Vec<Value> = r.classes.iter().map(|c| { let b = r.bonus_classe.get(c).copied().unwrap_or_default(); let mais: Vec<String> = [("Vida", 0), ("Energia", 0), ("Precisão", 1), ("Maestria Elemental", 0), ("Defesa", 0), ("Dano Crítico", 1)].iter().zip(b).filter(|(_, v)| *v != 0.0).map(|((n, p), v)| format!("{}{} de {n}", if v > 0.0 { "+" } else { "" }, if *p == 1 { pc(v) } else { nm(v) })).collect();
        let mut l: Vec<Value> = if mais.is_empty() { vec![] } else { vec![linha("Bônus", mais.join("\n"))] }; l.extend(r.habilidades.iter().filter(|h| h.classe == *c).map(|h| linha(&h.nome, format!("{}{}\n{}", h.tipo, if h.custo > 0 { format!("  •  {} de energia", h.custo) } else { String::new() }, h.efeito))));
        item(c, mais.join("  •  "), "", l) }).collect();
    let reacoes: Vec<Value> = r.reacoes.iter().map(|x| { let mut l = vec![linha("Dano", if x.dano == "-" || x.dano.is_empty() { "Sem dano, só o efeito".into() } else { x.dano.clone() })]; if !x.efeito.is_empty() { l.push(linha("O que faz", x.efeito.clone())); }
        let mut i = item(&x.nome, format!("{} + {}", x.e1, x.e2), "", l); i["tags"] = json!([[x.e1, calc::cor_elemento(&x.e1)], [x.e2, calc::cor_elemento(&x.e2)]]); i }).collect();
    json!([{"nome": "Visões", "itens": visoes}, {"nome": "Armas", "itens": armas}, {"nome": "Caminhos", "itens": caminhos}, {"nome": "Reações", "itens": reacoes}])
}
/// a barra de EXP de uma habilidade: nível, quanto já tem no nível, quanto precisa e o total gasto
fn exp_hab(x: i32) -> Value { use crate::loja::EXP_HAB as N; json!({"nivel": x / N, "tem": x % N, "de": N, "total": x}) }

/// o quadro da arma: passivas, condição, Agilidade, sequência da Lança, ataque especial e a reação do Espadão
fn efeito_arma(m: &Mesa) -> Value {
    use crate::armas as a; let p = m.p(); let t = a::tipo(&p.arma); if t.is_empty() { return Value::Null; } let livre = p.exp_hab;
    json!({"arma": p.arma, "passivas": a::passivas(t), "condicao": a::condicao(t), "ligada": !p.arma_fora, "especial": a::especial(t).map(|e| json!([e.nome, e.texto])), "reage": m.pode_reagir(),
        "sequencia": if t == "lanca" { json!(format!("Acertos seguidos: {} (+{}% de Acerto)", p.arma_seguidos, p.arma_seguidos * 5)) } else { Value::Null },
        "agilidade": if a::agil(t) { json!({"texto": m.agilidade_texto(), "ataques": a::ataques(p), "pode": p.agilidade < a::AGILIDADE_MAX && livre >= a::EXP_RANK, "tem": p.agilidade > 0, "exp": if p.agilidade >= a::AGILIDADE_MAX { String::new() } else if livre >= a::EXP_RANK { format!("Você tem {livre} de EXP de habilidades.") } else { format!("Faltam {} de EXP de habilidades.", a::EXP_RANK - livre) }, "parte": if p.agilidade >= a::AGILIDADE_MAX { json!([a::RANKS, a::RANKS]) } else { json!([p.agilidade % a::RANKS, a::RANKS]) }}) } else { Value::Null }})
}

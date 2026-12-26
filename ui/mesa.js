// Mesa online (ao vivo, direto com o servidor) e fichas na nuvem. O que muda na ficha é decidido no núcleo.
'use strict';
const Online = { estado: 'fora', ws: null, n: 0, jogadores: [], rolagens: [], novo: true, tentativa: 0, eu: '', codigo: '', alvo: null, /* o último alvo da mesa */ atual: null, /* a ficha que o mestre abriu */ vis: null, /* os mestres que estão com a minha ficha aberta */ vendo: new Map() };
const comTraco = (c, n) => (c || '').replace(new RegExp(`(.{${n}})(?=.)`, 'g'), '$1-');
{
  let relogio = 0, vivo = 0, puxando = false, jogadorAntes = '', ultimaVida = 0, denovo = false, vez = Promise.resolve(), saida = Promise.resolve();
  const desenha = () => Online.desenha(), naVez = f => vez = vez.then(f).catch(e => console.error(e)), dorme = ms => new Promise(r => setTimeout(r, ms)), calmo = async () => { while (concluir) await dorme(150); };
  const manda = o => { if (Online.ws && Online.ws.readyState === 1) { Online.ws.send(JSON.stringify(o)); return true; } return false; };
  const mudar = muda => { if (muda && manda({ t: 'alvo', n: Online.n + 1, muda })) Online.n++; };
  const parar = () => { clearTimeout(relogio); clearInterval(vivo); const w = Online.ws; Online.ws = null; if (w) { w.onclose = w.onmessage = w.onerror = null; try { w.close(); } catch { } } };

  // entra na mesa e volta sozinho se a internet cair
  Online.entrar = async codigo => {
    parar(); const x = await api('mesaLigar', { codigo }); Online.vendo.clear(); if (x.codigo !== Online.codigo) { Online.jogadores = []; Online.rolagens = []; Online.novo = true; } Online.codigo = x.codigo; Online.eu = x.id; Online.estado = 'ligando'; desenha(); let abriu = false;
    return new Promise(ok => {
      const w = Online.ws = new WebSocket(x.endereco, ['astralis', x.codigo]);
      w.onopen = () => { abriu = true; Online.n = 0; jogadorAntes = JSON.stringify(x.jogador); w.send(JSON.stringify({ t: 'entrar', id: x.id, jogador: x.jogador, alvo: x.alvo, mestre: x.mestre || undefined, abre: true })); clearInterval(vivo); ultimaVida = Date.now(); vivo = setInterval(() => { if (Date.now() - ultimaVida > 70000) { w.close(); if (w.onclose) w.onclose({ code: 0 }); } else if (w.readyState === 1) w.send('oi'); }, 25000); };
      w.onmessage = e => { ultimaVida = Date.now(); if (e.data === 'oi') return; const m = JSON.parse(e.data);
        if (m.t === 'tudo') { Online.estado = 'dentro'; Online.tentativa = 0; Online.jogadores = m.jogadores; Online.rolagens = m.rolagens; Online.alvo = Online.atual = m.alvo; aplicar(); if (Online.vis) reabrir(); ok(true); }
        else if (m.t === 'jogadores') { const estava = noAr(); Online.jogadores = m.jogadores; quemSaiu(estava); } else if (m.t === 'rolagem') { Online.rolagens.unshift(m.rolagem); Online.rolagens.length = Math.min(60, Online.rolagens.length); }
        else if (m.t === 'alvo' && m.ack >= Online.n) { Online.alvo = Online.atual = m.alvo; aplicar(); } else if (m.corpo || m.t === 'abrir' || m.t === 'fechar') naVez(() => doOutro(m.t, m.de, m.corpo || {})); desenha(); };
      w.onclose = e => { clearInterval(vivo); if (Online.ws !== w) return; Online.ws = null; if (e.code === 4001 || e.code === 4003) { Online.estado = e.code === 4001 ? 'outro' : 'recusado'; desenha(); ok(false); return; }
        Online.estado = 'caiu'; if (!abriu) ok(false); desenha(); relogio = setTimeout(() => { if (V.nuvem.sala) Online.entrar(V.nuvem.sala).catch(() => { }); }, Math.min(30000, 1500 * 2 ** Online.tentativa++)); };
    });
  };
  Online.sair = async () => { if (Online.vis) await Online.fecharFicha(); manda({ t: 'sair' }); Online.vendo.clear(); Online.atual = null; parar(); Online.estado = 'fora'; Online.codigo = ''; Online.jogadores = []; Online.rolagens = []; Online.alvo = null; Online.tentativa = 0; await agir('mesaSair'); desenha(); };
  // o botão ao lado do nome, em qualquer aba
  Online.perguntarSair = async () => { if (!V.nuvem.mestre || await perguntar('Sair da sala?\nVocê é o mestre. Para voltar como mestre, copie antes o código do mestre, na aba Mesa online.', ['Sair', 'Cancelar']) === 0) await Online.sair(); };
  // o alvo da mesa entra na ficha; no meio de uma rolagem, espera os dados pararem
  let aplicando = false; async function aplicar() {
    if (aplicando || concluir || !Online.alvo) return; aplicando = true; const alvo = Online.alvo; Online.alvo = null;
    try { const o = await api('mesaReceber', { alvo }, false); if (o && o.v) { if (concluir) Online.depois = true; else receber(o.v); } else if (o && o.muda) mudar(o.muda); } catch (e) { console.error(e); } finally { aplicando = false; if (Online.alvo) aplicar(); }
  }
  // chamado depois de cada mudança na ficha
  Online.puxar = async () => {
    if (Online.estado !== 'dentro' || concluir) return; if (puxando) { denovo = true; return; } puxando = true;
    try { await fila; if (concluir || Online.estado !== 'dentro') return; if (V.visita && noAr()) { const y = await api('mesaVisitaPuxar'); if (y && y.muda) mandarMuda(y); } if (Online.vendo.size) await mandarFicha(); const x = await api('mesaPuxar'); if (!x) return; mudar(x.muda); const j = JSON.stringify(x.jogador); if (j !== jogadorAntes && manda({ t: 'jogador', jogador: x.jogador })) jogadorAntes = j; for (const r of x.rolagens) manda({ t: 'rolagem', ...r }); if (Online.alvo) aplicar(); } catch (e) { console.error(e); } finally { puxando = false; if (denovo) { denovo = false; setTimeout(Online.puxar, 0); } }
  };

  // ---- cargos: o mestre abre a ficha de um jogador, e ela continua sendo do aparelho dele. O servidor só deixa passar pedido de mestre
  const PEDACO = 500000, chegando = new Map(), esperando = new Map(), noAr = () => !!Online.vis && Online.jogadores.some(j => j.id === Online.vis.id && j.on);
  const mandarImagem = async (para, nome, dados) => { const n = dados ? Math.ceil(dados.length / PEDACO) : 0; if (!n) manda({ t: 'imagem', para, corpo: { nome, n: 0 } }); for (let i = 0; i < n; i++) { manda({ t: 'imagem', para, corpo: { nome, i, n, dados: dados.slice(i * PEDACO, (i + 1) * PEDACO) } }); if (n > 1) await dorme(70); } };
  // jogador: manda a ficha para quem está com ela aberta, só quando mudou
  const mandarFicha = async (so, sempre) => {
    const f = await api('mesaFicha'); for (const [para, x] of Online.vendo) { if (so && para !== so || !sempre && x.ficha === f.ficha && x.cfg === f.cfg) continue; const corpo = { n: x.n, id: f.id, ficha: f.ficha, cfg: x.cfg !== f.cfg || x.id !== f.id ? f.cfg : undefined }; if (manda({ t: 'ficha', para, corpo })) Object.assign(x, f); }
  };
  // mestre: as imagens novas vão antes da mudança que usa elas
  const mandarMuda = y => { const v = Online.vis; if (!v) return; const n = ++v.n; saida = saida.then(async () => { for (const x of Object.values(y.muda.por)) for (const [, nome] of x.matchAll(/>([^<>\s]+\.(?:png|jpg|gif|bmp))</g)) if (!v.tem.has(nome)) { v.tem.add(nome); const d = await chamar('imagem', { nome }); if (d) await mandarImagem(v.id, nome, d); } manda({ t: 'mudar', para: v.id, corpo: { n, id: y.id, muda: y.muda } }); }).catch(e => console.error(e)); };
  const reabrir = () => { Online.vis.n = 0; manda({ t: 'abrir', para: Online.vis.id }); };
  const quemSaiu = estava => { for (const k of Online.vendo.keys()) if (!Online.jogadores.some(j => j.id === k && j.on)) Online.vendo.delete(k); const v = Online.vis; if (!v) return; if (!Online.jogadores.some(j => j.id === v.id)) { if (V.visita) { const n = V.visita.nome; Online.fecharFicha().then(() => perguntar(n + ' saiu da mesa. A ficha foi fechada.', ['Fechar'])); } } else if (!estava && noAr()) reabrir(); };
  async function doOutro(t, de, c) {
    const v = Online.vis, x = Online.vendo.get(de);
    if (t === 'abrir') { Online.vendo.set(de, { n: 0 }); await calmo(); await mandarFicha(de, true); }
    else if (t === 'fechar') Online.vendo.delete(de);
    else if (t === 'mudar' && x) { await calmo(); await api('mesaMudar', { id: c.id, muda: c.muda }).catch(e => console.error(e)); x.n = c.n; await mandarFicha(de, true); }
    else if (t === 'querImagem' && x) await mandarImagem(de, c.nome, await api('mesaImagem', { nome: String(c.nome) }));
    else if (t === 'imagem' && (x || v && v.id === de)) {
      const nome = String(c.nome), pronto = d => { chegando.delete(nome); const f = esperando.get(nome); esperando.delete(nome); if (f) f(d); }; if (!c.n || c.n > 40) { pronto(null); return; }
      const l = chegando.get(nome) || []; l[c.i] = c.dados; chegando.set(nome, l); if (l.filter(Boolean).length < c.n) return; const dados = l.join(''); await api('mesaGuardarImagem', { nome, dados }); if (v) v.tem.add(nome); else imagens.delete(nome); pronto(dados);
    }
    else if (t === 'ficha' && v && v.id === de && c.n >= v.n) {
      await calmo(); if (Online.vis !== v || c.n < v.n) return; const nova = !V.visita; let y; try { y = await api('mesaVisitar', { jogador: de, corpo: c }); } catch (e) { if (v.falhou) v.falhou(e); else console.error(e); return; }
      if (y && y.muda) mandarMuda(y); if (nova) { Online.alvo = Online.atual; aplicar(); } if (v.abriu) v.abriu();
    }
    desenha();
  }
  // a imagem da ficha aberta que este aparelho ainda não tem
  Online.imagem = nome => !V.visita || !noAr() ? null : new Promise(ok => { const t = setTimeout(() => { esperando.delete(nome); imagens.delete(nome); ok(null); }, 20000); esperando.set(nome, d => { clearTimeout(t); ok(d); }); manda({ t: 'querImagem', para: Online.vis.id, corpo: { nome } }); });
  Online.abrirFicha = async id => {
    terminar(); await calmo(); if (Online.vis) await Online.fecharFicha(); await Online.puxar(); const v = Online.vis = { id, n: 0, tem: new Set() };
    try { await new Promise((ok, ruim) => { v.abriu = ok; v.falhou = ruim; setTimeout(() => ruim('A ficha não chegou. Peça para o jogador deixar o Astralis aberto e tente de novo.'), 12000); manda({ t: 'abrir', para: id }); }); v.abriu = v.falhou = null; ir('Ficha'); }
    catch (e) { if (Online.vis === v) { manda({ t: 'fechar', para: id }); Online.vis = null; } throw e; }
  };
  Online.fecharFicha = async () => {
    const v = Online.vis; if (document.activeElement) document.activeElement.blur(); terminar(); await calmo(); await fila; while (puxando) await dorme(30); await Online.puxar(); await saida; manda({ t: 'fechar', para: v.id }); Online.vis = null; await agir('mesaVisitaFechar'); Online.alvo = Online.atual; await aplicar(); desenha();
  };
  // a faixa embaixo do topo
  Online.faixa = () => {
    const f = $('visita'), v = V && V.visita, k = v ? JSON.stringify([v, noAr()]) : Online.vendo.size ? 'vendo' : ''; $('tudo').classList.toggle('visitando', !!v); if (f.dataset.k === k) return; f.dataset.k = k; f.hidden = !k; if (!k) return;
    f.replaceChildren(h('span', { textContent: !v ? 'O mestre está com a sua ficha aberta.' : 'Ficha de ' + v.nome + (noAr() ? '. O que você mudar aqui muda para o jogador.' : '. O jogador está sem ligação: as mudanças vão quando ele voltar.') }), ...(v ? [bt('Voltar para a minha ficha', () => Online.fecharFicha())] : []));
  };

  addEventListener('online', () => { if (Online.estado === 'caiu') { clearTimeout(relogio); Online.tentativa = 0; Online.entrar(V.nuvem.sala).catch(() => { }); } });
}

// ---- fichas na nuvem
const Nuvem = { estado: '', quando: 0, vez: false, relogio: 0 };
Nuvem.sincronizar = async pedido => {
  if (!V.nuvem.codigo || Nuvem.vez) return; Nuvem.vez = true; clearTimeout(Nuvem.relogio); Nuvem.relogio = 0; Nuvem.estado = 'Sincronizando...'; Online.desenha();
  try { const x = await chamar('nuvemSincronizar', {}); while (concluir) await new Promise(r => setTimeout(r, 300)); if (x.mudou) await api('estado'); Nuvem.quando = Date.now(); Nuvem.estado = ''; const t = x.avisos.join('\n\n'); if (t && (t !== Nuvem.aviso || pedido)) { Nuvem.aviso = t; perguntar(t, ['Fechar']); } }
  catch (e) { Nuvem.estado = String(e); } finally { Nuvem.vez = false; Online.desenha(); }
};
Online.desenha = () => { Online.faixa(); for (const f of Online.quadros || []) f(); };
Nuvem.mudou = () => { if (V.nuvem.codigo && !Nuvem.relogio) Nuvem.relogio = setTimeout(() => { Nuvem.relogio = 0; Nuvem.sincronizar(); }, 5000); };
const depoisDeReceber = () => { if (Online.estado === 'dentro') setTimeout(Online.puxar, 0); Nuvem.mudou(); };
function ligarOnline() {
  if (V.nuvem.sala) Online.entrar(V.nuvem.sala).catch(() => { }); Nuvem.sincronizar();
  setInterval(() => { if (!document.hidden) Nuvem.sincronizar(); }, 45000);
  document.addEventListener('visibilitychange', () => { Nuvem.sincronizar(); if (!document.hidden && Online.estado === 'caiu') { Online.tentativa = 0; Online.entrar(V.nuvem.sala).catch(() => { }); } });
}

// ---- a página
function pgMesa() {
  const todos = []; let onde = todos; const vivo = f => { onde.push(f); f(); }, copiar = (t, b) => navigator.clipboard.writeText(t).then(() => { const a = b.textContent; b.textContent = 'Copiado ✓'; setTimeout(() => b.textContent = a, 1500); }, () => perguntar('Não consegui copiar. O código é ' + t, ['Fechar']));
  const falhou = e => perguntar(String(e), ['Fechar']), codigo = (nome, exemplo) => h('input', { type: 'text', nome, placeholder: exemplo, autocomplete: 'off', autocapitalize: 'characters', spellcheck: false, className: 'codigo' });
  const parte = (chaveDe, faz) => { const s = h('div'); let antes, meus = []; vivo(() => { const k = chaveDe(); if (k === antes) { for (const f of meus) f(); return; } antes = k; const volta = onde; onde = meus = []; try { s.replaceChildren(...[faz()].flat().filter(Boolean)); } finally { onde = volta; } }); return s; };
  const trava = async (b, f) => { b.disabled = true; try { await f(); } catch (e) { falhou(e); } finally { b.disabled = false; } };

  const codigoMestre = () => { const cod = comTraco(V.nuvem.sala + V.nuvem.mestre, 5), c = bt('Copiar código do mestre', () => copiar(cod, c)); return [h('div.rot', { textContent: 'Código do mestre', style: 'margin-top:12px' }), h('div.fila', { style: 'margin-top:4px' }, c), dica('Serve para você entrar como mestre em outro aparelho. Não mande para os jogadores: quem tem ele também vira mestre.')]; };
  const mesa = parte(() => V.nuvem.sala + '/' + V.nuvem.mestre, () => {
    if (!V.nuvem.sala) { const e = codigo('Código da mesa', 'ABCD-EFGH'), entrar = bt('Entrar na mesa', () => trava(entrar, async () => { if (!await Online.entrar(e.value)) { await Online.sair(); throw 'Não encontrei essa mesa. Confira o código e a internet.'; } await api('estado'); })), criar = bt('Criar mesa', () => trava(criar, async () => { const x = await chamar('mesaCriar', {}); await Online.entrar(x.codigo + (x.mestre || '')); await api('estado'); }), { style: 'width:100%' });
      e.addEventListener('keydown', k => { if (k.key === 'Enter') entrar.click(); }); return [h('div', { textContent: 'Jogue com os outros ao vivo: todos veem as rolagens, a Vida e a Energia de cada um, e o alvo é o mesmo para todos.' }), h('div', { style: 'height:10px' }), criar, dica('Quem cria é o mestre: vê e muda a ficha dos jogadores. Mande o código da mesa para eles. O seu alvo de agora vira o alvo da mesa.'), h('div.rot', { textContent: 'Já tem um código?', style: 'margin-top:12px' }), h('div.fila', { style: 'margin-top:4px' }, e, entrar), dica('Com o código da mesa você entra como jogador e usa só a sua ficha. O mestre pode ver e mudar a ficha que você está usando. O alvo da mesa substitui o seu.')]; }
    const cod = comTraco(V.nuvem.sala, 4), c = bt('Copiar código', () => copiar(cod, c)), est = h('div.forte'); vivo(() => escreve(est, { dentro: V.nuvem.mestre ? 'Você é o mestre desta mesa' : 'Você está na mesa como jogador', recusado: 'O código do mestre não vale mais. Use Sair da sala, no topo, e entre de novo.', ligando: 'Entrando...', caiu: 'Sem ligação. Tentando de novo...', outro: 'A mesa foi aberta em outra janela com esta ficha.', fora: '' }[Online.estado]));
    return [est, h('div.grande.cod', { textContent: cod, nome: 'Código da mesa' }), h('div.fila', { style: 'margin:6px 0' }, c), dica(V.nuvem.mestre ? 'Mande este código para os jogadores. A mesa some depois de 30 dias sem ninguém entrar.' : 'O mestre pode ver e mudar a ficha que você está usando. Os outros jogadores não.'), ...(V.nuvem.mestre ? codigoMestre() : [])];
  });
  const abrir = j => { if (V.visita && V.visita.jogador === j.id) return dica('Esta ficha está aberta.'); if (!j.abre) return dica('Para o mestre abrir a ficha, este jogador precisa atualizar o Astralis.'); const b = bt('Abrir ficha', () => trava(b, () => Online.abrirFicha(j.id)), { nome: 'Abrir a ficha de ' + j.nome, style: 'margin-top:8px', disabled: !j.on }); return b; };
  const quem = parte(() => JSON.stringify([V.nuvem.sala, V.nuvem.mestre, V.visita, Online.jogadores]), () => Online.jogadores.length ? Online.jogadores.map(j => h('div.jog' + (j.on ? '' : '.fora'), { nome: 'Jogador ' + j.nome }, h('img', { src: 'visao_' + (['Anemo', 'Cryo', 'Dendro', 'Electro', 'Geo', 'Hydro', 'Pyro', 'Quantum'].includes(j.elemento) ? j.elemento : 'Imaginario') + '.png', alt: '' }), h('div', null, h('b', { textContent: (j.mestre ? 'Mestre' : j.nome) + (j.id === Online.eu ? ' (você)' : '') + (j.on ? '' : ' • fora') }), h('div.dica', { textContent: j.mestre ? 'Vê e muda a ficha dos jogadores' : j.linha, style: 'margin:0 0 4px' }), (j.mestre ? [] : [['verde', 'Vida', j.vida], ['ouro', 'Energia', j.energia], ...(j.memo ? [['verde', j.memo.nome, j.memo.vida]] : [])]).map(([cor, n, [a, b]]) => h('div.barra', null, h('i.' + cor, { style: `transform:translateX(${Math.max(0, Math.min(100, 100 * a / Math.max(1, b))) - 100}%)` }), h('b', { textContent: n + '  ' + a + ' / ' + b }))), V.nuvem.mestre && !j.mestre ? abrir(j) : null))) : dica('Quem entrar na mesa aparece aqui.'));
  const alvo = parte(() => JSON.stringify([V.nuvem.sala, V.campos.alvoVida, V.campos.alvoVidaMax, V.campos.alvoDefesa, V.escolhas.alvoElemento, V.combate.efeitos, V.combate.defesa]), () => [h('div.forte', { textContent: 'Vida: ' + V.campos.alvoVida + (V.campos.alvoVidaMax !== '0' ? ' / ' + V.campos.alvoVidaMax : '') + '   •   Defesa: ' + V.campos.alvoDefesa + '   •   Elemento: ' + V.escolhas.alvoElemento }), V.combate.defesa ? dica(V.combate.defesa) : null, ...V.combate.efeitos.map(x => h('div.efe', { style: 'border-left-color:' + x.cor + ';margin-top:8px' }, h('div', null, h('b', { textContent: x.nome + ' • ' + x.falta }), h('div', { textContent: x.texto })))), bt('Mudar o alvo no Combate', () => ir('Combate'), { style: 'width:100%;margin-top:10px' }), dica('Uma pessoa só deve usar Passar o turno: ele conta para a mesa toda.')]);
  const rol = parte(() => V.nuvem.sala + (Online.rolagens[0] ? Online.rolagens[0].k : 0) + '/' + Online.rolagens.length, () => Online.rolagens.length ? Online.rolagens.map(r => h('div.reg', null, h('b', { textContent: new Date(r.quando).toTimeString().slice(0, 5) + '  ' + (r.titulo.startsWith(r.nome) ? '' : r.nome + ': ') + r.titulo }), h('div', { textContent: r.det }))) : dica('As rolagens de todos aparecem aqui.'));
  const fora = c => { vivo(() => c.hidden = !!V.nuvem.sala); return c; };
  const so = c => { vivo(() => c.hidden = !V.nuvem.sala); return c; };

  const nuv = parte(() => V.nuvem.codigo, () => {
    if (!V.nuvem.codigo) { const e = codigo('Código das fichas', 'ABCDE-FGHJK-MNPQR-STUVW'), entrar = bt('Usar este código', () => trava(entrar, async () => { terminar(); const x = await chamar('nuvemEntrar', { codigo: e.value }); await api('estado'); Nuvem.quando = Date.now(); perguntar(['Pronto. Suas fichas estão iguais às da nuvem.', ...x.avisos].join('\n\n'), ['Fechar']); })), criar = bt('Guardar minhas fichas na nuvem', () => trava(criar, async () => { terminar(); const x = await chamar('nuvemCriar', {}); await api('estado'); Nuvem.quando = Date.now(); if (x.avisos.length) perguntar(x.avisos.join('\n\n'), ['Fechar']); }), { style: 'width:100%' });
      return [h('div', { textContent: 'Todas as suas fichas, com as imagens, ficam guardadas no servidor e aparecem iguais no PC e no celular.' }), h('div', { style: 'height:10px' }), criar, h('div.rot', { textContent: 'Já guardou em outro aparelho?', style: 'margin-top:12px' }), h('div.fila', { style: 'margin-top:4px' }, e, entrar), dica('As fichas que já estão aqui também vão para a nuvem desse código.')]; }
    const cod = comTraco(V.nuvem.codigo, 5), c = bt('Copiar código', () => copiar(cod, c)), ver = bt('Mostrar código', () => { const m = tx.dataset.v !== '1'; tx.dataset.v = m ? '1' : ''; tx.textContent = m ? cod : '•••••-•••••-•••••-•••••'; ver.textContent = m ? 'Esconder código' : 'Mostrar código'; }), tx = h('div.forte.cod', { textContent: '•••••-•••••-•••••-•••••' }), est = h('div.forte');
    vivo(() => escreve(est, Nuvem.estado || (Nuvem.quando ? 'Tudo guardado às ' + new Date(Nuvem.quando).toTimeString().slice(0, 5) : 'Ligado')));
    return [est, tx, h('div.fila', { style: 'margin:8px 0' }, ver, c, bt('Sincronizar agora', () => Nuvem.sincronizar(true))), h('div.nota', { textContent: 'Guarde este código em lugar seguro. Quem tem ele abre, muda e apaga as suas fichas, e quem perde ele não consegue recuperar.' }), h('div.fila', { style: 'margin-top:10px' }, bt('Desligar neste aparelho', async () => { if (await perguntar('Desligar a nuvem neste aparelho?\nAs fichas continuam aqui e na nuvem. Copie o código antes, se for usar de novo.', ['Desligar', 'Cancelar']) === 0) agir('nuvemSair'); }), bt('Apagar tudo da nuvem', async () => { if (await perguntar('Apagar todas as fichas da nuvem?\nAs deste aparelho continuam aqui, mas o código para de funcionar em todos. Não dá para desfazer.', ['Apagar da nuvem', 'Cancelar']) === 0) try { await chamar('nuvemApagarTudo', {}); await api('estado'); } catch (e) { falhou(e); } }))];
  });
  ligar(() => { for (const f of todos) f(); }); Online.quadros = [() => { for (const f of todos) f(); }];
  return h('div.cols.niv.mesaon', null, h('div', null, cartao('Mesa', mesa), so(cartao('Jogadores', quem)), so(cartao('Alvo da mesa', alvo))), h('div', null, so(cartao('Rolagens da mesa', rol)), fora(cartao('Fichas na nuvem', nuv))));
}

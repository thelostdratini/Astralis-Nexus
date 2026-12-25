// Mesa online (ao vivo, direto com o servidor) e fichas na nuvem. O que muda na ficha é decidido no núcleo.
'use strict';
const Online = { estado: 'fora', ws: null, n: 0, jogadores: [], rolagens: [], novo: true, tentativa: 0, eu: '', codigo: '', alvo: null, avisa: () => { } };
const comTraco = (c, n) => (c || '').replace(new RegExp(`(.{${n}})(?=.)`, 'g'), '$1-');
{
  let relogio = 0, vivo = 0, puxando = false, jogadorAntes = '', ultimaVida = 0;
  const desenha = () => { for (const f of Online.quadros || []) f(); };
  const manda = o => { if (Online.ws && Online.ws.readyState === 1) { Online.ws.send(JSON.stringify(o)); return true; } return false; };
  const mudar = muda => { if (muda && manda({ t: 'alvo', n: Online.n + 1, muda })) Online.n++; };
  const parar = () => { clearTimeout(relogio); clearInterval(vivo); const w = Online.ws; Online.ws = null; if (w) { w.onclose = w.onmessage = w.onerror = null; try { w.close(); } catch { } } };

  // entra na mesa e volta sozinho se a internet cair
  Online.entrar = async codigo => {
    parar(); const x = await api('mesaLigar', { codigo }); if (x.codigo !== Online.codigo) { Online.jogadores = []; Online.rolagens = []; Online.novo = true; } Online.codigo = x.codigo; Online.eu = x.id; Online.estado = 'ligando'; desenha(); let abriu = false;
    return new Promise(ok => {
      const w = Online.ws = new WebSocket(x.endereco, ['astralis', x.codigo]);
      w.onopen = () => { abriu = true; Online.n = 0; jogadorAntes = JSON.stringify(x.jogador); w.send(JSON.stringify({ t: 'entrar', id: x.id, jogador: x.jogador, alvo: x.alvo })); clearInterval(vivo); ultimaVida = Date.now(); vivo = setInterval(() => { if (Date.now() - ultimaVida > 70000) w.close(); else if (w.readyState === 1) w.send('oi'); }, 25000); };
      w.onmessage = e => { ultimaVida = Date.now(); if (e.data === 'oi') return; const m = JSON.parse(e.data);
        if (m.t === 'tudo') { Online.estado = 'dentro'; Online.tentativa = 0; Online.jogadores = m.jogadores; Online.rolagens = m.rolagens; Online.alvo = m.alvo; aplicar(); ok(true); }
        else if (m.t === 'jogadores') Online.jogadores = m.jogadores; else if (m.t === 'rolagem') { Online.rolagens.unshift(m.rolagem); Online.rolagens.length = Math.min(60, Online.rolagens.length); }
        else if (m.t === 'alvo' && m.ack >= Online.n) { Online.alvo = m.alvo; aplicar(); } desenha(); };
      w.onclose = e => { clearInterval(vivo); if (Online.ws !== w) return; Online.ws = null; if (e.code === 4001) { Online.estado = 'outro'; desenha(); ok(false); return; }
        Online.estado = 'caiu'; if (!abriu) ok(false); desenha(); relogio = setTimeout(() => { if (V.nuvem.sala) Online.entrar(V.nuvem.sala).catch(() => { }); }, Math.min(30000, 1500 * 2 ** Online.tentativa++)); };
    });
  };
  Online.sair = async () => { manda({ t: 'sair' }); parar(); Online.estado = 'fora'; Online.codigo = ''; Online.jogadores = []; Online.rolagens = []; Online.alvo = null; Online.tentativa = 0; await agir('mesaSair'); desenha(); };
  // o alvo da mesa entra na ficha; no meio de uma rolagem, espera os dados pararem
  let aplicando = false; async function aplicar() {
    if (aplicando || concluir || !Online.alvo) return; aplicando = true; const alvo = Online.alvo; Online.alvo = null;
    try { const o = await api('mesaReceber', { alvo }, false); if (o && o.v) { if (concluir) Online.depois = true; else receber(o.v); } else if (o && o.muda) mudar(o.muda); } catch (e) { console.error(e); } finally { aplicando = false; if (Online.alvo) aplicar(); }
  }
  // chamado depois de cada mudança na ficha
  Online.puxar = async () => {
    if (Online.estado !== 'dentro' || puxando || concluir) return; puxando = true;
    try { await fila; if (concluir || Online.estado !== 'dentro') return; const x = await api('mesaPuxar'); if (!x) return; mudar(x.muda); const j = JSON.stringify(x.jogador); if (j !== jogadorAntes && manda({ t: 'jogador', jogador: x.jogador })) jogadorAntes = j; for (const r of x.rolagens) manda({ t: 'rolagem', ...r }); if (Online.alvo) aplicar(); } catch (e) { console.error(e); } finally { puxando = false; }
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
Online.desenha = () => { for (const f of Online.quadros || []) f(); };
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

  const mesa = parte(() => V.nuvem.sala, () => {
    if (!V.nuvem.sala) { const e = codigo('Código da mesa', 'ABCD-EFGH'), entrar = bt('Entrar na mesa', () => trava(entrar, async () => { if (!await Online.entrar(e.value)) { await Online.sair(); throw 'Não encontrei essa mesa. Confira o código e a internet.'; } await api('estado'); })), criar = bt('Criar mesa', () => trava(criar, async () => { const x = await chamar('mesaCriar', {}); await Online.entrar(x.codigo); await api('estado'); }), { style: 'width:100%' });
      e.addEventListener('keydown', k => { if (k.key === 'Enter') entrar.click(); }); return [h('div', { textContent: 'Jogue com os outros ao vivo: todos veem as rolagens, a Vida e a Energia de cada um, e o alvo é o mesmo para todos.' }), h('div', { style: 'height:10px' }), criar, dica('Quem cria manda o código para os outros. O seu alvo de agora vira o alvo da mesa.'), h('div.rot', { textContent: 'Já tem um código?', style: 'margin-top:12px' }), h('div.fila', { style: 'margin-top:4px' }, e, entrar), dica('Ao entrar, o alvo da mesa substitui o alvo da sua ficha.')]; }
    const cod = comTraco(V.nuvem.sala, 4), c = bt('Copiar código', () => copiar(cod, c)), est = h('div.forte'); vivo(() => escreve(est, { dentro: 'Você está na mesa', ligando: 'Entrando...', caiu: 'Sem ligação. Tentando de novo...', outro: 'A mesa foi aberta em outra janela com esta ficha.', fora: '' }[Online.estado]));
    return [est, h('div.grande.cod', { textContent: cod, nome: 'Código da mesa' }), h('div.fila', { style: 'margin:6px 0' }, c, bt('Sair da mesa', () => Online.sair())), dica('Só entra quem tem o código. A mesa some depois de 30 dias sem ninguém entrar.')];
  });
  const quem = parte(() => JSON.stringify([V.nuvem.sala, Online.jogadores]), () => Online.jogadores.length ? Online.jogadores.map(j => h('div.jog' + (j.on ? '' : '.fora'), { nome: 'Jogador ' + j.nome }, h('img', { src: 'visao_' + (['Anemo', 'Cryo', 'Dendro', 'Electro', 'Geo', 'Hydro', 'Pyro', 'Quantum'].includes(j.elemento) ? j.elemento : 'Imaginario') + '.png', alt: '' }), h('div', null, h('b', { textContent: j.nome + (j.id === Online.eu ? ' (você)' : '') + (j.on ? '' : ' • fora') }), h('div.dica', { textContent: j.linha, style: 'margin:0 0 4px' }), [['verde', 'Vida', j.vida], ['ouro', 'Energia', j.energia], ...(j.memo ? [['verde', j.memo.nome, j.memo.vida]] : [])].map(([cor, n, [a, b]]) => h('div.barra', null, h('i.' + cor, { style: `transform:translateX(${Math.max(0, Math.min(100, 100 * a / Math.max(1, b))) - 100}%)` }), h('b', { textContent: n + '  ' + a + ' / ' + b })))))) : dica('Quem entrar na mesa aparece aqui.'));
  const alvo = parte(() => JSON.stringify([V.nuvem.sala, V.campos.alvoVida, V.campos.alvoVidaMax, V.campos.alvoDefesa, V.escolhas.alvoElemento, V.combate.efeitos, V.combate.defesa]), () => [h('div.forte', { textContent: 'Vida: ' + V.campos.alvoVida + (V.campos.alvoVidaMax !== '0' ? ' / ' + V.campos.alvoVidaMax : '') + '   •   Defesa: ' + V.campos.alvoDefesa + '   •   Elemento: ' + V.escolhas.alvoElemento }), V.combate.defesa ? dica(V.combate.defesa) : null, ...V.combate.efeitos.map(x => h('div.efe', { style: 'border-left-color:' + x.cor + ';margin-top:8px' }, h('div', null, h('b', { textContent: x.nome + ' • ' + x.falta }), h('div', { textContent: x.texto })))), bt('Mudar o alvo no Combate', () => ir('Combate'), { style: 'width:100%;margin-top:10px' }), dica('Uma pessoa só deve usar Passar o turno: ele conta para a mesa toda.')]);
  const rol = parte(() => V.nuvem.sala + (Online.rolagens[0] ? Online.rolagens[0].k : 0) + '/' + Online.rolagens.length, () => Online.rolagens.length ? Online.rolagens.map(r => h('div.reg', null, h('b', { textContent: new Date(r.quando).toTimeString().slice(0, 5) + '  ' + (r.titulo.startsWith(r.nome) ? '' : r.nome + ': ') + r.titulo }), h('div', { textContent: r.det }))) : dica('As rolagens de todos aparecem aqui.'));
  const so = c => { vivo(() => c.hidden = !V.nuvem.sala); return c; };

  const nuv = parte(() => V.nuvem.codigo, () => {
    if (!V.nuvem.codigo) { const e = codigo('Código das fichas', 'ABCDE-FGHJK-MNPQR-STUVW'), entrar = bt('Usar este código', () => trava(entrar, async () => { terminar(); const x = await chamar('nuvemEntrar', { codigo: e.value }); await api('estado'); Nuvem.quando = Date.now(); perguntar(['Pronto. Suas fichas estão iguais às da nuvem.', ...x.avisos].join('\n\n'), ['Fechar']); })), criar = bt('Guardar minhas fichas na nuvem', () => trava(criar, async () => { terminar(); const x = await chamar('nuvemCriar', {}); await api('estado'); Nuvem.quando = Date.now(); if (x.avisos.length) perguntar(x.avisos.join('\n\n'), ['Fechar']); }), { style: 'width:100%' });
      return [h('div', { textContent: 'Todas as suas fichas, com as imagens, ficam guardadas no servidor e aparecem iguais no PC e no celular.' }), h('div', { style: 'height:10px' }), criar, h('div.rot', { textContent: 'Já guardou em outro aparelho?', style: 'margin-top:12px' }), h('div.fila', { style: 'margin-top:4px' }, e, entrar), dica('As fichas que já estão aqui também vão para a nuvem desse código.')]; }
    const cod = comTraco(V.nuvem.codigo, 5), c = bt('Copiar código', () => copiar(cod, c)), ver = bt('Mostrar código', () => { const m = tx.dataset.v !== '1'; tx.dataset.v = m ? '1' : ''; tx.textContent = m ? cod : '•••••-•••••-•••••-•••••'; ver.textContent = m ? 'Esconder código' : 'Mostrar código'; }), tx = h('div.forte.cod', { textContent: '•••••-•••••-•••••-•••••' }), est = h('div.forte');
    vivo(() => escreve(est, Nuvem.estado || (Nuvem.quando ? 'Tudo guardado às ' + new Date(Nuvem.quando).toTimeString().slice(0, 5) : 'Ligado')));
    return [est, tx, h('div.fila', { style: 'margin:8px 0' }, ver, c, bt('Sincronizar agora', () => Nuvem.sincronizar(true))), h('div.nota', { textContent: 'Guarde este código em lugar seguro. Quem tem ele abre, muda e apaga as suas fichas, e quem perde ele não consegue recuperar.' }), h('div.fila', { style: 'margin-top:10px' }, bt('Desligar neste aparelho', async () => { if (await perguntar('Desligar a nuvem neste aparelho?\nAs fichas continuam aqui e na nuvem. Copie o código antes, se for usar de novo.', ['Desligar', 'Cancelar']) === 0) agir('nuvemSair'); }), bt('Apagar tudo da nuvem', async () => { if (await perguntar('Apagar todas as fichas da nuvem?\nAs deste aparelho continuam aqui, mas o código para de funcionar em todos. Não dá para desfazer.', ['Apagar da nuvem', 'Cancelar']) === 0) try { await chamar('nuvemApagarTudo', {}); await api('estado'); } catch (e) { falhou(e); } }))];
  });
  ligar(() => { for (const f of todos) f(); }); Online.quadros = [() => { for (const f of todos) f(); }];
  return h('div.cols.niv.mesaon', null, h('div', null, cartao('Mesa', mesa), so(cartao('Jogadores', quem)), so(cartao('Alvo da mesa', alvo))), h('div', null, so(cartao('Rolagens da mesa', rol)), cartao('Fichas na nuvem', nuv)));
}

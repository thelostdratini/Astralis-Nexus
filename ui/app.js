// Telas do Astralis Nexus. As regras e as contas ficam no núcleo em Rust; aqui só se mostra e se pergunta.
'use strict';
const DO_PERSONAGEM = ['Ficha', 'Personagem', 'Set', 'Inventário'];
const ABAS = ['Ficha', 'Personagem', 'Combate', 'Habilidades', 'Habilidades personalizadas', 'Memosprite', 'Set', 'Inventário', 'Nível e XP', 'Regras', 'Informações adicionais', 'Mesa online'];
const CENA = { Ficha: 'mondstadt', Personagem: 'sumeru', Combate: 'inazuma', Habilidades: 'liyue', 'Habilidades personalizadas': 'liyue', Memosprite: 'sumeru', Set: 'inazuma', Inventário: 'mondstadt', 'Nível e XP': 'liyue', Regras: 'mondstadt', 'Informações adicionais': 'sumeru', 'Mesa online': 'inazuma' };
let V = null, pagina = 'Ficha', ligados = [], fixos = [], concluir = null, naMesa = [];
const $ = id => document.getElementById(id), escreve = (e, t) => { t = String(t); if (e.textContent !== t) e.textContent = t; };

// ---- conversa com o núcleo: um pedido por vez, na ordem
const nativo = window.__TAURI__ && window.__TAURI__.core;
async function chamar(nome, args) {
  if (nativo) return nativo.invoke('api', { nome, args });
  const r = await fetch('/api/' + nome, { method: 'POST', body: JSON.stringify(args) }); const o = await r.json(); if (!r.ok) throw o; return o;
}
let fila = Promise.resolve();
function api(nome, args = {}, receberJa = true) {
  const d = new Date(), hora = String(d.getHours()).padStart(2, '0') + ':' + String(d.getMinutes()).padStart(2, '0');
  const r = fila.then(() => chamar(nome, { hora, ...args })); fila = r.catch(() => { });
  return r.then(o => { if (o && o.v && receberJa) receber(o.v); return o && o.v ? (receberJa ? o.x : o) : o; });
}
const agir = (nome, args) => api(nome, args).catch(e => perguntar(String(e), ['Fechar']));
function receber(v) {
  const antes = V; V = v; const refaz = !antes || antes.id !== v.id || chave(antes) !== chave(v) || pagina === 'Memosprite' && !v.memo.tem;
  if (v.erroSalvar && (!antes || antes.erroSalvar !== v.erroSalvar)) perguntar(v.erroSalvar, ['Fechar']);
  if (refaz) { if (antes && antes.id !== v.id) { resultado = mesaAtaque = null; adiantar(); } montar(); } else for (const f of [...fixos, ...ligados]) f(); Online.faixa(); depoisDeReceber();
}
// o que muda o desenho da página, e não só os números dela
const chave = v => pagina === 'Nível e XP' ? String(v.nivel.linhas.length) : pagina === 'Habilidades' ? JSON.stringify(v.habilidades.map(x => [x.i, x.nome, x.tipo, x.custo])) : pagina === 'Habilidades personalizadas' ? v.personalizadas.join() : pagina === 'Inventário' ? v.itens.join() : '';

// ---- montar elementos
function h(tag, p, ...filhos) {
  const [t, ...cs] = tag.split('.'), e = document.createElement(t || 'div'); if (cs.length) e.className = cs.join(' ');
  for (const k in p || {}) { const v = p[k]; if (v == null) continue; if (k.startsWith('on')) e.addEventListener(k.slice(2), v); else if (k === 'nome') e.setAttribute('aria-label', v); else if (k in e && k !== 'list') e[k] = v; else e.setAttribute(k, v); }
  e.append(...filhos.flat().filter(f => f != null)); return e;
}
function ligar(f) { ligados.push(f); f(); return f; }
const texto = (tag, f, p) => { const e = h(tag, p); ligar(() => escreve(e, f())); return e; };
const bt = (t, f, p) => h('button', { type: 'button', textContent: t, onclick: f, ...p }), dica = t => h('div.dica', { textContent: t });
const cartao = (t, ...c) => h('section.cartao', null, h('h2', { textContent: t }), h('div', null, ...c));
// quadro que minimiza e expande pelo título; o aparelho lembra como ficou
function dobravel(t, ...c) {
  const q = cartao('', ...c), chave = 'fechado.' + t, b = h('button.dobra', { type: 'button', onclick: () => { muda(!q.classList.contains('fechado')); try { localStorage.setItem(chave, q.classList.contains('fechado') ? '1' : ''); } catch { } } }, h('span', { textContent: t }), h('i', { 'aria-hidden': 'true' }));
  const muda = f => { q.classList.toggle('fechado', f); b.setAttribute('aria-expanded', String(!f)); b.title = f ? 'Expandir' : 'Minimizar'; }; q.firstChild.append(b); let f = false; try { f = localStorage.getItem(chave) === '1'; } catch { } muda(f); return q;
}
const campo = (t, c) => h('div.campo', null, h('span', { textContent: t }), c), espaco = (t, ...c) => h('div.espaco', null, h('span', { textContent: t }), ...c);

// número, texto ou dado: vale enquanto digita; ao sair, volta ao último valor aceito
function entrada(c, nome, p = {}) {
  const numero = c in V.dicas, e = h(p.area ? 'textarea' : numero ? 'input.n' : 'input', { nome, title: V.dicas[c] || p.dica || '', value: V.campos[c], autocomplete: 'off', spellcheck: false, ...(p.area ? {} : { type: 'text' }) });
  if (numero && !c.startsWith('bonus')) e.inputMode = 'decimal'; if (p.lig) e.id = p.lig; let vez = 0, mexeu = false;
  const manda = async fim => { if (fim) mexeu = false; const eu = ++vez, x = await api('escrever', { campo: c, texto: e.value, fim }).catch(er => { perguntar(String(er), ['Fechar']); return null; }); if (eu !== vez || !x) return; e.classList.toggle('ruim', !x.ok && !fim); if (fim) e.value = V.campos[c]; };
  e.addEventListener('input', () => { mexeu = true; manda(false); }); e.addEventListener('blur', () => { if (mexeu && c in V.campos && e.value !== V.campos[c] || e.classList.contains('ruim')) manda(true); });
  if (!p.area) e.addEventListener('keydown', async k => { if (k.key === 'Enter') { await manda(true); if (V.celular) e.blur(); else e.select(); } }); if (numero) e.addEventListener('focus', () => e.select());
  ligar(() => { if ((document.activeElement !== e || !mexeu) && e.value !== V.campos[c]) { e.value = V.campos[c]; e.classList.remove('ruim'); } }); return e;
}
function lista(op, le, muda, nome, p = {}) {
  const e = h('select', { nome, title: p.dica || '', onchange: () => muda(e.value) }, op.map(o => { const [v, t] = Array.isArray(o) ? o : [o, o]; return h('option', { value: v, textContent: t, ...(p.cor ? { style: `color:${p.cor[v]};font-weight:700` } : {}) }); }));
  ligar(() => { if (e.value !== String(le())) e.value = le(); }); return e;
}
const escolha = (c, nome, p) => lista(V.opcoes[c], () => V.escolhas[c], v => agir('escolher', { campo: c, valor: v }), nome, p);
// um pedaço da página que só é refeito quando a chave dele muda; no resto do tempo, só os números dele são atualizados
function parte(chaveDe, faz, depois) {
  let no, k, meus = []; ligar(() => {
    const nova = chaveDe(); if (nova === k) { for (const f of meus) f(); return; } k = nova;
    const fora = ligados; ligados = []; let e; try { e = faz(); meus = ligados; } finally { ligados = fora; }
    if (no) { const a = no.contains(document.activeElement) && document.activeElement.getAttribute('aria-label'); no.replaceWith(e); if (a) focar(e, a); } no = e; if (depois) depois();
  }); return no;
}
const focar = (onde, nome) => { const e = [...onde.querySelectorAll('[aria-label]')].find(x => x.getAttribute('aria-label') === nome); if (e) e.focus({ preventScroll: true }); };
function marca(t, le, muda, cls) { const e = h('input', { type: 'checkbox', onchange: () => muda(e.checked) }); ligar(() => e.checked = le()); return h('label.' + (cls || 'lig'), null, e, t); }

// ---- imagens
const imagens = new Map();
function figura(nome) { if (!imagens.has(nome)) { if (imagens.size > 24 + V.itens.length) { const k = imagens.keys().next().value; imagens.get(k).then(u => u && URL.revokeObjectURL(u)); imagens.delete(k); } imagens.set(nome, chamar('imagem', { nome }).then(b => b || Online.imagem(nome)).then(b => b ? URL.createObjectURL(new Blob([Dados.bytes(b)])) : null).catch(() => null)); } return imagens.get(nome); }
// deixa as imagens da ficha prontas antes de alguém abrir a aba delas
const folga = f => (window.requestIdleCallback || (g => setTimeout(g, 200)))(f, { timeout: 2000 });
function adiantar() { const id = V.id, l = [V.imagens.retrato, V.imagens.arma, V.imagens.memo, ...V.set.pecas.map(p => p.imagem)].filter(n => n && !imagens.has(n)), vai = () => { if (V.id !== id || !l.length) return; figura(l.shift()).then(() => folga(vai)); }; folga(vai); }
function escolherArquivo(tipo) { return new Promise(ok => { const e = h('input', { type: 'file', accept: tipo, hidden: true, onchange: () => { ok(e.files[0]); e.remove(); }, oncancel: () => e.remove() }); document.body.append(e); e.click(); }); }
const base64 = b => new Promise((ok, ruim) => { const l = new FileReader(); l.onload = () => ok(l.result.split(',')[1] || ''); l.onerror = ruim; l.readAsDataURL(b); });
async function prepararImagem(arq, lado = 1600) {
  const u = URL.createObjectURL(arq), im = new Image(); try { im.src = u; await im.decode(); } catch (e) { throw 'Não consegui abrir essa imagem.'; } finally { setTimeout(() => URL.revokeObjectURL(u), 1000); }
  const k = Math.min(1, lado / Math.max(im.naturalWidth, im.naturalHeight)); if (k === 1 && /^image\/(png|jpeg|gif|bmp)$/.test(arq.type)) return base64(arq);
  const c = h('canvas', { width: Math.round(im.naturalWidth * k), height: Math.round(im.naturalHeight * k) }); c.getContext('2d').drawImage(im, 0, 0, c.width, c.height); const foto = arq.type === 'image/jpeg' || /hei[cf]/.test(arq.type); return c.toDataURL(foto ? 'image/jpeg' : 'image/png', .92).split(',')[1];
}
function quadro(c, le, legenda, p = {}) {
  const im = h('img', { alt: '' }), tx = h('span', { textContent: legenda }), x = h('span.tira', { textContent: '×', title: 'Tirar a imagem', role: 'button', nome: 'Tirar a imagem', onclick: e => { e.stopPropagation(); agir('tirarImagem', { campo: c }); } });
  const b = h('button.quadro' + (p.cls ? '.' + p.cls : ''), { type: 'button', nome: p.nome || legenda, title: p.padrao ? 'Clique para trocar o desenho por uma imagem sua.' : 'Clique para escolher uma imagem.', onclick: async () => { const a = await escolherArquivo('image/*'); if (!a) return; try { await api('guardarImagem', { campo: c, dados: await prepararImagem(a, p.lado) }); } catch (e) { perguntar(String(e), ['Fechar']); } }, oncontextmenu: e => { e.preventDefault(); if (le() && !V.celular) agir('tirarImagem', { campo: c }); } }, tx, im, x);
  let antes; ligar(() => { const n = le(); if (n === antes) return; antes = n; const poe = (u, des) => { im.hidden = !u; tx.hidden = !!u; if (u && im.getAttribute('src') !== u) im.src = u; im.className = des ? 'des' + (p.apagado ? ' apagado' : '') : ''; }; x.hidden = !n; if (!n) poe(p.padrao, true); else figura(n).then(u => { if (antes === n) poe(u || p.padrao, !u); }); }); return b;
}

// ---- barra viva (o que se move é a posição, não a largura, para a placa de vídeo cuidar sozinha): na perda, um rastro vermelho escorre atrás; no ganho, um brilho mostra até onde vai encher
function barra(cor, le, nome, alta, onde) {
  const r = h('i'), c = h('i.' + cor), t = h('b'), d = h('b.dif'), g = h('div.barra' + (alta ? '.alta' : ''), null, r, c, t, d), onde0 = 'translateX(-100%)'; let antes = null, de_quem, vivas = []; r.style.transform = onde0;
  const f = () => { if (de_quem !== V.id) { de_quem = V.id; antes = null; } const [v, m] = le(), pc = 100 * Math.max(0, v) / Math.max(1, m); escreve(t, nome + '  ' + v + ' / ' + m); if (antes && antes[0] === v && antes[1] === m) return; const de = c.style.transform || onde0, vai = `translateX(${Math.min(100, pc) - 100}%)`, dif = antes ? v - antes[0] : 0; antes = [v, m]; c.style.transform = vai; if (!dif || !c.animate) return;
    const e = 'cubic-bezier(.22,.8,.36,1)'; for (const x of vivas) x.cancel(); vivas = [];
    if (dif < 0) { r.style.background = '#E2543F'; vivas.push(c.animate([{ transform: de }, { transform: vai }], { duration: 550, easing: e }), r.animate([{ transform: de }, { transform: de, offset: .385, easing: e }, { transform: vai }], { duration: 1300 })); }
    else { r.style.background = '#FFF6C8CC'; vivas.push(r.animate([{ transform: vai }, { transform: vai }], { duration: 800 }), c.animate([{ transform: de }, { transform: vai }], { duration: 800, easing: e })); }
    d.textContent = dif > 0 ? '+' + dif : '−' + -dif; d.style.color = dif < 0 ? '#fff' : '#F4FFE0'; vivas.push(d.animate([{ opacity: 1 }, { opacity: 1, offset: .44 }, { opacity: 0 }], { duration: 1600 })); };
  (onde || ligados).push(f); f(); return g;
}

// ---- perguntas e avisos
function perguntar(t, bs) { return new Promise(ok => { const fim = i => { j.remove(); document.removeEventListener('keydown', tecla); ok(i); }, tecla = e => { if (e.key === 'Escape') fim(bs.length - 1); }; const j = h('div.janelinha', { role: 'alertdialog', nome: t }, h('div', null, t, h('div.fila', null, bs.map((b, i) => bt(b, () => fim(i)))))); document.body.append(j); document.addEventListener('keydown', tecla); j.querySelector('.fila').lastChild.focus(); }); }
function avisar(t, sub, ...bs) { const a = $('aviso'); a.replaceChildren(h('div', null, h('b', { textContent: t }), sub ? h('div', { textContent: sub }) : null), h('div.fila', null, bs)); a.hidden = false; }
const fechar = t => bt(t, () => $('aviso').hidden = true); let procurando = false;
async function procurarAtualizacao(pedido) {
  if (procurando) return; procurando = true; if (pedido) { gaveta(false); avisar('Procurando atualização...', ''); }
  try { const a = await chamar('procurar', {}); if (a.nova) avisar('Versão nova disponível: ' + a.nova, a.novidades, bt('Atualizar', () => (V.celular ? atualizarCelular : atualizar)(a.nova)), fechar('Depois')); else if (pedido) avisar('Você já tem a versão mais nova (' + a.atual + ').', '', fechar('Fechar')); }
  catch (e) { if (pedido) avisar('Não deu para procurar a atualização.', String(e), fechar('Fechar')); } finally { procurando = false; }
}
// no celular: baixa mostrando quanto falta, e o Android troca o app; as fichas ficam onde estão
let atualizando = false, instalacao = 0;
async function atualizarCelular(n) {
  if (atualizando) return; terminar(); await api('salvar'); if (V.erroSalvar) return; atualizando = true; const espera = t => new Promise(f => setTimeout(f, t)); let baixando = true; const site = () => bt('Baixar pelo site', () => chamar('baixar', {}).catch(e => perguntar(String(e), ['Fechar'])));
  const falhou = e => avisar('Não deu para atualizar. Você continua na versão atual.', String(e), bt('Tentar de novo', () => atualizarCelular(n)), site(), fechar('Fechar'));
  // a permissão vem antes: se ela for dada no meio da instalação, o Android cancela a instalação
  if (window.Aparelho && !window.Aparelho.podeInstalar()) {
    const pediu = ++instalacao; atualizando = false;
    avisar('Só na primeira vez: permita a atualização', 'Toque em Permitir, ligue a chave do Astralis Nexus e volte para cá. O resto é automático.', bt('Permitir', () => { const e = window.Aparelho.pedirPermissao(); if (e) falhou(e); }), site(), bt('Depois', () => { instalacao++; $('aviso').hidden = true; }));
    while (pediu === instalacao && !window.Aparelho.podeInstalar()) await espera(400); if (pediu !== instalacao || atualizando) return; atualizando = true;
  }
  avisar('Baixando a versão ' + n + '... 0%', 'Deixe o Astralis aberto. No fim ele fecha para atualizar: é só abrir de novo. Suas fichas continuam salvas.'); const titulo = $('aviso').querySelector('b');
  (async () => { while (baixando) { await espera(300); const k = await chamar('chegou', {}).catch(() => 0); if (baixando) escreve(titulo, 'Baixando a versão ' + n + '... ' + k + '%'); } })();
  try { await chamar('baixarApp', {}); baixando = false; if (!window.Aparelho) throw 'O instalador do Android não respondeu.'; const e = window.Aparelho.instalar(); if (e) throw e;
    avisar('Instalando a versão ' + n + '...', 'O app vai fechar: é só abrir de novo. Se o Android perguntar, toque em Instalar ou em Atualizar.', site(), fechar('Fechar')); atualizando = false; const vez = ++instalacao; // daqui dá para tentar de novo se o Android não responder
    for (let i = 0; i < 1200 && vez === instalacao; i++) { await espera(500); const s = window.Aparelho.situacao(); if (s) throw s; } }
  catch (e) { falhou(e); } finally { baixando = false; atualizando = false; }
}
async function atualizar(n) { terminar(); await api('salvar'); if (V.erroSalvar) return; avisar('Baixando a versão ' + n + '...', 'O programa vai fechar e abrir de novo sozinho.'); try { await chamar('instalar', {}); } catch (e) { avisar('Não deu para atualizar. Você continua na versão atual.', String(e), bt('Tentar de novo', () => procurarAtualizacao(true)), fechar('Fechar')); } }


// ---- passar a ficha para outro aparelho
async function enviarFicha() {
  terminar(); gaveta(false); try {
    if (V.celular) { const f = await api("exportar"); const e = window.Aparelho ? window.Aparelho.compartilhar(f.nome, f.dados) : "O compartilhamento do Android não respondeu."; if (e) throw e; return; }
    const n = await chamar("enviarArquivo", {}); avisar("Ficha guardada em Downloads", n + "\nMande esse arquivo para o outro aparelho, pelo Drive ou WhatsApp, por exemplo. Lá, abra o menu e use Receber ficha.", fechar("Fechar"));
  } catch (e) { perguntar("Não consegui enviar a ficha.\n" + e, ["Fechar"]); }
}
async function receberFicha() { const a = await escolherArquivo("*/*"); if (a) receberArquivo(a); }
async function receberArquivo(a) {
  terminar(); gaveta(false); if (a.size > 125829120) { perguntar("Este arquivo é grande demais para ser uma ficha.", ["Fechar"]); return; }
  try {
    const dados = await base64(a); let x = await api("receber", { dados });
    if (x.existe) { const r = await perguntar("A ficha " + x.nova + " já existe aqui" + (x.existe !== x.nova ? ", com o nome " + x.existe : "") + ".\n\nTrocar coloca a que chegou no lugar desta." + (V.celular ? "" : " A daqui vai para a pasta Excluidos.") + "", ["Trocar", "Guardar as duas", "Cancelar"]); if (r === 2) return; x = await api("receber", { dados, modo: r === 0 ? "trocar" : "outra" }); }
    pagina = "Ficha"; montar(); avisar("Ficha recebida: " + V.cab.nome, x.avisos.join("\n"), fechar("Fechar"));
  } catch (e) { perguntar(String(e), ["Fechar"]); }
}

// ---- moldura
const gaveta = v => { $("tudo").classList.toggle("aberto", v); if (v) $("lateral").scrollTop = 0; };
function ir(p, voltar) { terminar(); if (p === pagina) return; pagina = p; if (V.celular && !voltar) history.pushState({ p }, ''); montar(); $('corpo').scrollTop = 0; }
function moldura() {
  const quem = h('select', { nome: 'Personagem', onchange: async () => { terminar(); const i = quem.selectedIndex; await agir('trocar', { i }); gaveta(false); } });
  fixos.push(() => { const a = JSON.stringify(V.nomes); if (quem.dataset.n !== a) { quem.dataset.n = a; quem.replaceChildren(...V.nomes.map((n, i) => h('option', { value: i, textContent: n }))); } quem.selectedIndex = V.atual; quem.disabled = !!V.visita; });
  const salvar = bt('Salvar ficha', async () => { const x = await agir('salvar'); salvar.textContent = x && x.ok ? 'Ficha salva ✓' : 'Não salvou'; clearTimeout(salvar.t); salvar.t = setTimeout(() => salvar.textContent = 'Salvar ficha', 2000); }, { className: 'salvar', title: 'A ficha também é salva sozinha a cada mudança' });
  const aba = q => { const b = bt(q, () => { gaveta(false); ir(q); }, { className: "aba" }); fixos.push(() => { b.classList.toggle('on', q === pagina); if (q === 'Memosprite') b.hidden = !V.memo.tem; }); return b; };
  // o botão Personagem abre um quadro 2x2 com as abas do personagem
  const quatro = h('div.quatro', { hidden: true }, ...DO_PERSONAGEM.map(aba)), grupo = bt('Personagem', () => { quatro.hidden = !quatro.hidden; grupo.setAttribute('aria-expanded', !quatro.hidden); if (!quatro.hidden) quatro.scrollIntoView({ block: 'nearest' }); }, { className: 'aba grupo', title: 'Ficha, Personagem, Set e Inventário' });
  grupo.setAttribute('aria-expanded', false); fixos.push(() => grupo.classList.toggle('dentro', DO_PERSONAGEM.includes(pagina)));
  const borda = (t, m, d, c) => { const e = h('input', { type: 'checkbox', onchange: async () => { await agir('bordas', { v: e.checked ? m : '' }); janela('bordas'); } }); fixos.push(() => e.checked = V.cfg.bordas === m); return h('label.op' + c, { title: d }, e, t); };
  $('lateral').append(h('img.logo', { src: 'icone.png', alt: '' }), h('h1', { textContent: 'Astralis Nexus' }), quem, h('div.dois', null, bt('Novo', async () => { terminar(); pagina = 'Personagem'; await agir('novo'); gaveta(false); }), bt('Excluir', async () => { terminar(); if (await perguntar('Excluir ' + V.cab.nome + '?\nA ficha vai para a pasta Excluidos, dentro da pasta dos dados.', ['Excluir', 'Cancelar']) === 0) { await agir('excluir'); gaveta(false); } })), salvar, h("div.dois.passar", null, bt("Enviar ficha", enviarFicha, { title: "Cria um arquivo com esta ficha e as imagens dela, para abrir em outro computador ou celular" }), bt("Receber ficha", receberFicha, { title: "Abre uma ficha enviada de outro computador ou celular" })),
    ...(V.celular ? [] : [borda('Remover bordas', 'sem', 'Tira a barra do topo da janela e a de rolagem. A página continua rolando pela rodinha do mouse, e os botões de minimizar e fechar passam para dentro do programa.', ''), borda('Deixar bordas pretas', 'pretas', 'Deixa pretas a barra do topo da janela e a de rolagem', '.op2')]),
    grupo, quatro, ...ABAS.filter(q => !DO_PERSONAGEM.includes(q)).map(aba), h('div.versao', { textContent: 'Versão ' + V.versao }), bt('Procurar atualização', () => procurarAtualizacao(true), { className: 'atualiza' }));
  $('sombra').onclick = () => gaveta(false); { const t = h("b"), b = h("button", { type: "button", title: "Abrir o menu", onclick: () => gaveta(true) }, h("span", { textContent: "☰" }), t); fixos.push(() => { if (t.textContent === pagina) return; t.textContent = pagina; b.setAttribute("aria-label", "Aba " + pagina + ". Abrir o menu"); }); $("abas").append(b); }
  const visao = h('img.visao', { alt: '' }), nome = h('div.nome'), tit = h('div.tit'), lin = h('div.lin'); fixos.push(() => { const c = V.cab; const u = 'visao_' + c.elemento.replace('á', 'a') + '.png'; if (visao.getAttribute('src') !== u) visao.src = u; escreve(nome, c.nome); escreve(tit, c.titulo); tit.hidden = !c.titulo; escreve(lin, c.linha); });
  const maxi = bt('\uE922', () => janela('maximizar'), { title: 'Maximizar', nome: 'Maximizar' }), bj = h('div.janela', null, bt('\uE921', () => janela('minimizar'), { title: 'Minimizar', nome: 'Minimizar' }), maxi, bt('\uE8BB', () => janela('fechar'), { title: 'Fechar o programa', nome: 'Fechar o programa' })); fixos.push(() => { const sem = V.cfg.bordas === 'sem' && !V.celular; bj.hidden = !sem; document.body.classList.toggle('sem', sem); document.body.classList.toggle('pretas', V.cfg.bordas === 'pretas'); $('topo').toggleAttribute('data-tauri-drag-region', sem); });
  // as barras vivem na moldura: trocar de aba não repete a animação
  const sair = bt('Sair da sala', () => { sair.disabled = true; Online.perguntarSair().finally(() => sair.disabled = false); }, { className: 'sairsala', title: 'Sair da Mesa online' }); fixos.push(() => sair.hidden = !V.nuvem.sala);
  $('topo').append(bt('☰', () => gaveta(true), { className: 'hamb', nome: 'Menu' }), h('div.barras', null, barra('verde', () => V.vida, 'Vida', false, fixos), barra('ouro', () => V.energia, 'Energia', false, fixos)), sair, h('div.quem', null, nome, tit, lin), visao, bj);
}
function fecharSemSalvar() { perguntar("Não consegui salvar. Fechar mesmo assim?", ["Fechar mesmo assim", "Voltar"]).then(i => { if (i === 0) janela("fecharJa"); }); }
const janela = acao => chamar('janela', { acao }).catch(() => { });
// as páginas já montadas ficam guardadas: voltar a uma aba só atualiza os números dela
let guardadas = new Map(), dono = '';
function montar() {
  terminar(); if (pagina === 'Memosprite' && !V.memo.tem) pagina = 'Ficha'; const c = $('corpo'), y = c.scrollTop, foco = document.activeElement && c.contains(document.activeElement) ? document.activeElement.getAttribute('aria-label') : null;
  for (const f of fixos) f(); cenario(CENA[pagina]); altura();
  const d = V.id + JSON.stringify(V.opcoes); if (d !== dono) { guardadas.clear(); dono = d; } const k = chave(V); let g = guardadas.get(pagina);
  if (g && g.k === k) { ligados = g.ligados; for (const f of ligados) f(); } else { ligados = []; g = { k, no: PAGINAS[pagina]() }; g.ligados = ligados; guardadas.set(pagina, g); }
  c.className = 'pg' + ABAS.indexOf(pagina); if (c.firstChild !== g.no || c.childNodes.length !== 1) c.replaceChildren(g.no); if (y) c.scrollTop = y; if (foco && !c.contains(document.activeElement)) focar(c, foco);
  if (pagina === 'Set') caberSet(); if (pagina === 'Combate') tamanhoDados();
}
// o cenário só troca depois de pronto, para não piscar
const cenas = {}, cena = n => cenas[n] || (cenas[n] = Object.assign(new Image(), { src: n + '.jpg' })); let cenaAtual = '';
function cenario(n) { if (n === cenaAtual) return; cenaAtual = n; const poe = () => { if (cenaAtual === n) $('fundo').style.backgroundImage = `linear-gradient(#1C233859,#1C233859),url(${n}.jpg)`; }; cena(n).decode().then(poe, poe); }
// alturas que dependem do tamanho da janela
let altAtual = 0; function altura() { const c = $('corpo'), a = Math.max(290, Math.min(1000, c.clientHeight - 440)); if (a !== altAtual) { altAtual = a; c.style.setProperty('--alt', a + 'px'); } }
function medir() { altura(); if (pagina === 'Set') caberSet(); tamanhoDados(); }
let medindo = 0; const medirLogo = () => { if (!medindo) medindo = requestAnimationFrame(() => { medindo = 0; medir(); }); };

// ---- páginas
const PAGINAS = {
  Ficha: pgFicha, Personagem: pgPersonagem, Combate: pgCombate, Habilidades: pgHabilidades, 'Habilidades personalizadas': pgPersonalizadas, Inventário: pgInventario, Memosprite: pgMemo, Set: pgSet, 'Nível e XP': pgNivel, Regras: pgRegras, 'Informações adicionais': pgInfo, 'Mesa online': pgMesa
};
function pgPersonagem() { return cartao('Personagem', h('div.grade2', null, campo('Título:', entrada('titulo', 'Título')), campo('Nome:', entrada('nome', 'Nome')), campo('Arma:', escolha('arma', 'Arma')), campo('Idade:', entrada('idade', 'Idade')), campo('Classes:', escolha('classe', 'Classes')), campo('Sexo:', escolha('sexo', 'Sexo')), campo('Visão:', escolha('visao', 'Visão')), campo('Altura:', entrada('altura', 'Altura')))); }

const TOM_RANK = { E: ['#4A4E5C', '#747988', '#B9BDC8'], D: ['#2F5A3A', '#4F8F5A', '#8FCB82'], C: ['#1F545C', '#33898F', '#6CC9C6'], B: ['#2B4780', '#4A78C2', '#7FB2F2'], A: ['#4A3578', '#7F57B8', '#BC9CE6'], S: ['#6B4A1C', '#B27F28', '#F2C44E'], SS: ['#7A3712', '#C4602A', '#F5954F'], SSS: ['#6E1626', '#B83246', '#F27380'] };
const LETRA_RANK = { E: '#5A5F6E', D: '#2F7A3B', C: '#14747C', B: '#2560B8', A: '#6F42B5', S: '#946200', SS: '#B8500F', SSS: '#C2203A' };
function pgFicha() {
  const arma = quadro('arma', () => V.imagens.arma, 'Imagem da arma', { cls: 'alt' }), rank = escolha('rank', 'Rank', { cor: LETRA_RANK }); rank.style.fontWeight = 700;
  ligar(() => { arma.style.background = `linear-gradient(${(TOM_RANK[V.escolhas.rank] || TOM_RANK.E).join()})`; rank.style.color = LETRA_RANK[V.escolhas.rank] || LETRA_RANK.E; });
  const usa = h('div.espaco.usa', null, h('span', { textContent: 'Atributos:' }), escolha('tipoDano', 'Atributos', { dica: 'Muda sozinho quando você troca de arma. Você também pode escolher à mão.' }), texto('div.rola', () => V.rolagem), texto('div.dica', () => V.conta));
  const qArma = cartao('Arma', h('div.arma', null, arma, h('div.tres.alt', null, espaco('Rank:', rank), espaco('Dados:', entrada('dados', 'Dados', { dica: 'Exemplos: 2d6 ou 1d8 + 3' })), espaco('Atri:', entrada('atri', 'Atri'))), h('div.desc.alt', null, h('span.rot', { textContent: 'Descrição da arma:' }), entrada('armaDescricao', 'Descrição da arma', { area: true }), usa)));
  const n = h('b'), t = h('div.rot'), d = h('div.dica'), pts = h('div.pts', null, n, h('div', null, t, d)); ligar(() => { const p = V.pontos, c = p.n < 0 ? '#B03024' : p.n > 0 ? '#3E7A3A' : '#6A6055'; escreve(n, Math.abs(p.n)); n.style.color = c; pts.style.borderColor = p.n === 0 ? '#C9A050' : c; escreve(t, p.titulo); escreve(d, p.detalhe); });
  const cor = ['#F07B4B', '#55BFEF', '#F0B53A', '#B99AE0', '#74C2A8', '#A5C83B'], atr = V.atributos.map((a, k) => h('div.atr', null, h('span', { textContent: a.nome, style: 'background:' + cor[k] }), bt('−', () => agir('passo', { k, d: -1 }), { nome: 'Diminuir ' + a.nome }), entrada('atributo.' + k, a.nome), bt('+', () => agir('passo', { k, d: 1 }), { nome: 'Aumentar ' + a.nome }), texto('b', () => V.atributos[k].mod)));
  const st = h('div.lst', null, V.status.map((s, i) => { const v = h('b'), l = h('div.st', null, h('span', { textContent: s.nome }), v); ligar(() => { const x = V.status[i], cl = 'st' + (x.bonus > 0 ? ' mais' : x.bonus < 0 ? ' menos' : ''); escreve(v, x.valor); if (l.className !== cl) l.className = cl; v.title = x.bonus ? 'Inclui bônus temporário' : ''; }); return l; }));
  const notas = entrada('anotacoes', 'Anotações', { area: true }); notas.className = 'notas';
  return h('div', null, h('div.cols.fic1', null, cartao('Retrato', quadro('retrato', () => V.imagens.retrato, 'Imagem do personagem', { cls: 'pe.retr' })), qArma), h('div.cols.fic2', null, cartao('Atributos', pts, atr, dica('O último número é o modificador.')), cartao('Status', st), cartao('Anotações', notas)));
}
function ajuste(nome, alvo, menos, mais) {
  const e = h('input.n', { type: 'text', inputMode: 'numeric', nome: nome + ': quantidade', title: 'Digite a quantidade', autocomplete: 'off' }), f = s => { const n = /^\s*\d{1,6}\s*$/.test(e.value) ? +e.value : 0; e.classList.toggle('ruim', !n); if (!n) { e.focus(); return; } e.value = ''; agir('ajuste', { alvo, n: s * n }); };
  return h('div.cq', null, h('div.rot', { textContent: nome }), h('div.ajuste', null, e, bt(menos, () => f(-1)), bt(mais, () => f(1)), bt('Encher', () => agir('encher', { alvo }))));
}
function registro() { const s = h('div'); let topo = -1; ligar(() => { const l = V.log; if (!l.length) { if (topo !== 0) { s.replaceChildren(dica('As rolagens aparecem aqui.')); topo = 0; } return; } if (l[0][0] === topo) return; if (topo <= 0) s.replaceChildren(); const novas = l.filter(x => x[0] > topo); s.prepend(...novas.map(x => h('div.reg', null, h('b', { textContent: x[1] + '  ' + x[2] }), h('div', { textContent: x[3] })))); while (s.children.length > 25) s.lastChild.remove(); topo = l[0][0]; }); return s; }

/** a tag de um elemento: [nome, cor] */
function etiqueta([nome, cor], tipo = 'span', p = null) { const e = h(tipo + '.elm', p, h('img', { src: 'visao_' + nome.replace('á', 'a') + '.png', alt: '' }), h('span', { textContent: nome })); e.style.setProperty('--c', cor); e.style.setProperty('--f', cor + '2E'); return e; }
/** reações separadas por elemento, com as tags para escolher um ou dois. O que não tem tag fica como está */
function porElemento(itens, cartoes) {
  if (!itens.some(x => x.tags)) return cartoes;
  const grupos = new Map, els = new Map; itens.forEach((x, i) => { const t = x.tags[0]; if (!grupos.has(t[0])) grupos.set(t[0], [t, []]); grupos.get(t[0])[1].push(cartoes[i]); for (const y of x.tags) els.set(y[0], y); });
  let sel = []; const conta = h('div.dica', { 'aria-live': 'polite' }), titulos = [...grupos.values()].map(([t]) => h('div.titelm', null, etiqueta(t)));
  const todas = h('button.elm', { type: 'button', textContent: 'Todas', onclick: () => { sel = []; mostra(); } }), bs = [...els.values()].map(t => [t[0], etiqueta(t, 'button', { type: 'button', onclick: () => { sel = sel.includes(t[0]) ? sel.filter(s => s !== t[0]) : [...sel.slice(0, 1), t[0]]; mostra(); } })]);
  const mostra = () => {
    let n = 0; itens.forEach((x, i) => { const v = sel.every(s => x.tags.some(t => t[0] === s)); cartoes[i].hidden = !v; n += v; }); titulos.forEach(t => t.hidden = sel.length > 0);
    todas.setAttribute('aria-pressed', String(!sel.length)); for (const [e, b] of bs) b.setAttribute('aria-pressed', String(sel.includes(e)));
    conta.textContent = sel.length ? `${n} ${n === 1 ? 'reação' : 'reações'} ${sel.length === 2 ? 'entre ' + sel.join(' e ') : 'com ' + sel[0]}` : 'Escolha um elemento para ver todas as reações dele, ou dois para ver a reação entre eles.';
  }; mostra();
  return [h('div.filtro', null, h('div.elms', null, todas, bs.map(b => b[1])), conta), ...[...grupos.values()].flatMap(([, c], i) => [titulos[i], ...c])];
}

// pastas que abrem e fecham; dentro delas, cada item também. O aparelho lembra as pastas abertas
function pgInfo() {
  const sobre = { 'Visões': 'O elemento do personagem: o efeito de cada um e as reações com os outros.', 'Caminhos': 'O caminho do personagem: os bônus e as habilidades de cada um.', 'Armas': 'O tipo de arma: as passivas, o ataque especial e o atributo do dano.', 'Reações': 'O encontro de dois elementos: o dano e o que cada reação faz.' }, ordem = Object.keys(sobre);
  // a primeira fileira são os títulos; a segunda é o que estiver aberto (um por vez)
  const q = h('div.pastas'), aberta = v => { try { if (v === undefined) { const x = localStorage.getItem('pasta'); return x === null ? ordem[0] : x; } localStorage.setItem('pasta', v); } catch { } return ordem[0]; };
  const abriu = (p, a) => { if (a) for (const x of q.children) if (x.dataset.p !== p && !x.classList.contains('fechado')) x.firstChild.click(); aberta(a ? p : ''); };
  const dobra = (cls, topo, dentro, aberto, muda = () => { }) => { const e = h('section.' + cls), b = h('button.dobra', { type: 'button', onclick: () => { poe(e.classList.contains('fechado')); muda(!e.classList.contains('fechado')); } }, topo, h('i', { 'aria-hidden': 'true' })), poe = a => { e.classList.toggle('fechado', !a); b.setAttribute('aria-expanded', String(a)); b.title = a ? 'Reduzir' : 'Expandir'; }; e.append(b, dentro); poe(aberto); return e; };
  agir('informacoes').then(l => { if (!l) return; l.sort((a, b) => ordem.indexOf(a.nome) - ordem.indexOf(b.nome)); const inicio = aberta(); q.append(...l.map(p => { const e = dobra('pasta', h('span', null, h('b', { textContent: p.nome }), h('small', { textContent: sobre[p.nome] })), h('div.miolo', null, porElemento(p.itens, p.itens.map(x => dobra('ficha', h('span', null, x.visao ? h('img', { src: 'visao_' + x.visao.replace('á', 'a') + '.png', alt: '' }) : null, h('span', null, h('b', { textContent: x.nome }), x.tags ? h('span.elms', null, x.tags.map(t => etiqueta(t))) : h('small', { textContent: x.sub }))), h('div.miolo', null, x.linhas.map(([a, b]) => h('p', null, h('b', { textContent: a }), h('span', { textContent: b })))), false)))), p.nome === inicio, a => abriu(p.nome, a)); e.dataset.p = p.nome; return e; })); });
  return q;
}
let resultado = null, mesaAtaque = null, mesaLivre = null;
// as habilidades da classe e as personalizadas, para usar sem sair do Combate. Só refaz as linhas quando a lista muda, para não apagar os dados que estão rolando
function habilidadesCombate() {
  const q = h('div.usaveis'); let antes, linhas = [];
  const linha = (nome, sub, texto, bot, clique) => { const n = h('b'), s = h('small'), abre = () => { t.classList.toggle('toda'); t.setAttribute('aria-expanded', t.classList.contains('toda')); }, t = h('div.desc', { tabIndex: 0, role: 'button', title: 'Ver o texto todo ou reduzir', onclick: abre, onkeydown: e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); abre(); } } }), rolou = h('div.rolou'), b = bt('', () => clique(rolou)); linhas.push(() => { escreve(n, nome()); escreve(s, sub()); s.hidden = !s.textContent; escreve(t, texto()); t.hidden = !t.textContent; const [r, pode] = bot(); escreve(b, r); b.disabled = !pode; b.setAttribute('aria-label', r + ' ' + nome()); }); return h('div.ativada', null, h('div.fila', null, h('span', null, n, s), b), t, rolou); };
  ligar(() => {
    const k = JSON.stringify([V.habilidades.map(x => x.i), V.personalizadas]);
    if (k !== antes) { antes = k; linhas = [];
      const minhas = V.personalizadas.map((num, i) => { const eu = () => V.personalizadasEfeito[i] || {}, c = x => (V.campos[x + '.' + num] || '').trim();
        return linha(() => c('habNome') || 'Habilidade sem nome', () => eu().rola ? 'Dado: ' + eu().rola : '', () => [c('habDescricao'), eu().texto, (eu().aplica || []).length ? 'No alvo: ' + eu().aplica.map(x => x.nome + ' (' + x.turnos + ' ' + x.unidade + ')').join(', ') : ''].filter(Boolean).join('\n'), () => eu().ativo && !eu().rola && !eu().aplica.length ? ['Ativada', false] : ['Usar', !!eu().tem],
          rolou => usarHabilidade(0, rolou, 'habUsar', { num })); });
      const daClasse = V.habilidades.map((x, i) => { const y = () => V.habilidades[i] || x; return linha(() => y().nome, () => y().tipo + ' • Energia: ' + y().custo, () => y().efeito, () => [y().pode ? 'Usar' : 'Sem energia', y().pode], rolou => usarHabilidade(x.i, rolou)); });
      q.replaceChildren(...(minhas.length + daClasse.length ? [...minhas, ...daClasse] : [dica('Nenhuma habilidade ainda. Crie as suas na aba Habilidades personalizadas.')])); }
    for (const f of linhas) f();
  });
  return dobravel('Usar habilidades', q);
}
function pgCombate() {
  const alvo = cartao('Alvo', campo('Desvio (%):', entrada('alvoDesvio', 'Desvio (%)')), campo('Vida:', entrada('alvoVida', 'Vida')), campo('Vida máxima:', entrada('alvoVidaMax', 'Vida máxima do alvo')), campo('Defesa:', entrada('alvoDefesa', 'Defesa do alvo')), texto('div.dica', () => V.combate.defesa), campo('Elemento:', escolha('alvoElemento', 'Elemento')), dica('O alvo rola o Desvio antes do seu acerto. O Desvio base é 5%. Elemento é o que já está no alvo. A sua Visão reage com ele. A Defesa é subtraída do dano de cada ataque. Deixe a Vida e a Defesa em 0 se não quiser acompanhar.'));
  const bon = dobravel('Bônus temporários', h('div.grade', null, [['Ataque', 'bonusAtaque'], ['Precisão', 'bonusPrecisao', 1], ['Crítico', 'bonusCritico', 1], ['Maestria Elemental', 'bonusMaestria'], ['Defesa', 'bonusDefesa'], ['Desvio', 'bonusDesvio', 1], ['Dano Crítico', 'bonusDanoCritico', 1], ['Dano final', 'bonusDano', 1]].map(([n, c, p]) => campo(n + (p ? ' (%):' : ':'), entrada(c, 'Bônus de ' + n)))), bt('Zerar bônus', () => agir('zerarBonus'), { style: 'width:100%' }), dica('Somam no Status da Ficha, que fica verde. Use números negativos para penalidades. Não passam para o Memosprite.')); bon.classList.add('bon');
  const pr = h('div'); let ant7; ligar(() => { const l = V.efeitosProprios, k = JSON.stringify(l); if (k === ant7) return; ant7 = k; pr.replaceChildren(...(l.length ? [cartao('Habilidades ativadas', l.map(x => { const rolou = h('div.rolou'); return h('div.ativada', null, h('div.fila', null, h('b', { textContent: x.nome }), bt('Encerrar', () => agir('habAtivar', { num: x.num, liga: false }), { nome: 'Encerrar ' + x.nome })), x.descricao ? h('div.desc', { textContent: x.descricao }) : null, x.texto ? h('div.forte', { textContent: x.texto }) : null, x.dado ? bt('Rolar ' + x.dado, () => usarHabilidade(0, rolou, 'habRolar', { num: x.num }), { nome: 'Rolar ' + x.nome, style: 'width:100%;margin-top:8px' }) : null, rolou); }))] : [])); });
  const re = h('div'); let antes; ligar(() => { const x = V.combate.reacao, k = JSON.stringify(x); if (k === antes) return; antes = k; re.replaceChildren(x ? caixaReacao(x) : dica('Sem reação: o alvo está sem elemento.')); });
  const mk = h('div'); let ant6; ligar(() => { const x = V.combate.marcasAlvo, k = JSON.stringify(x); if (k === ant6) return; ant6 = k; mk.replaceChildren(...(x ? [h('div.nota', { style: 'margin:10px 0' }, h('div.fila', null, h('span', { textContent: 'Marcas no alvo: ' + x.n }), bt('−', () => agir('marcasAlvo', { d: -1 }), { nome: 'Tirar marca do alvo', disabled: x.n < 1 }), bt('+', () => agir('marcasAlvo', { d: 1 }), { nome: 'Pôr marca no alvo', disabled: x.n >= x.max })), h('div.dica', { textContent: x.n ? 'O próximo acerto gasta as marcas e causa +' + x.dados + '.' : 'Cada marca causa +1d6 de dano. Ponha aqui as que o alvo já tiver.' }))] : [])); });
  const ef = h('div'); let ant2; ligar(() => { const l = V.combate.efeitos, k = JSON.stringify(l); if (k === ant2) return; ant2 = k; ef.replaceChildren(...(l.length ? [h('div.efeitos', { nome: 'Efeitos no alvo' }, h('div.rot', { textContent: 'Efeitos no alvo' }), l.map(x => h('div.efe', { style: 'border-left-color:' + x.cor }, h('div', null, h('b', { textContent: x.nome + ' • ' + x.falta }), h('div', { textContent: x.texto })), bt('Tirar', () => agir('tirarEfeito', { nome: x.nome }), { nome: 'Tirar ' + x.nome }), x.marcas ? h('div.marcas', null, bt('Gastar marca: +2% de Acerto', () => agir('marca', { d: 1 }), { disabled: !x.marcas[0] }), x.marcas[1] ? bt('Devolver', () => agir('marca', { d: -1 }), { nome: 'Devolver marca' }) : null) : null)), l.some(x => x.terreno) ? bt('Rolar acerto do inimigo', () => atacar('acertoInimigo'), { style: 'width:100%;margin-bottom:8px' }) : null, bt('Passar o turno', () => atacar('passarTurno'), { style: 'width:100%' }))] : [])); });
  if (!mesaAtaque) { resultado = h('div', { 'aria-live': 'polite' }); mesaAtaque = h('div.mesa', null, dica('Os dados do ataque rolam aqui.')); } mesaLivre = h('div.mesa');
  const e = h('input', { type: 'text', value: '1d20', nome: 'Dados avulsos', title: 'Exemplos: 1d20 ou 2d6 + 3', autocomplete: 'off', style: 'width:130px', onkeydown: k => { if (k.key === 'Enter') rolar(); } }), rolar = async () => { if (concluir) { terminar(); return; } const o = await api('rolar', { expr: e.value }, false).catch(() => null); const x = o && (o.x || o); e.classList.toggle('ruim', !x || !x.ok); if (!x || !x.ok) return; rolarDados(mesaLivre, x.linhas, () => { mesaLivre.append(h('div.total', { textContent: x.total })); receber(o.v); }); };
  const esp = h('div'); let ant5; ligar(() => { const x = V.efeitoArma, k = JSON.stringify(x && [x.especial, x.reage]); if (k === ant5) return; ant5 = k; esp.replaceChildren(...(x && x.especial ? [bt(x.especial[0], () => atacar('atacar', { modo: 'especial' }), { style: 'width:100%' }), dica(x.especial[1])] : []), ...(x && x.reage ? [bt('Usar reação: acertar com metade do dano', () => atacar('atacar', { modo: 'reacao' }), { style: 'width:100%;margin-bottom:8px' })] : [])); });
  const atk = cartao('Ataque', texto('div.forte', () => V.combate.arma), texto('div.chance', () => V.combate.chance), re, mk, bt('Atacar', () => atacar('atacar'), { className: 'atacar' }), esp, ef, resultado);
  const vis = h('div'); let ant3; ligar(() => { const x = V.efeitoVisao, k = JSON.stringify([x, V.elementoProprio]); if (k === ant3) return; ant3 = k; vis.replaceChildren(...(x ? [cartao('Visão ' + x.elemento + ': ' + x.nome, h('div.ef', { textContent: x.texto }), x.estado ? h('div.forte', { textContent: x.estado, style: 'margin-top:8px' }) : null, V.elementoProprio ? h('div.fila', { style: 'margin-top:8px' }, h('span', { textContent: V.elementoProprio + ' aplicado em você' }), bt('Tirar', () => agir('tirarElemento'), { nome: 'Tirar elemento de você' })) : null, x.ativa ? h('div.fila', { style: 'margin-top:8px' }, bt((x.ligada ? 'Rolar de novo ' : 'Ativar ') + x.nome, () => atacar('ativarVisao')), x.ligada ? bt('Tirar', () => agir('tirarVisao'), { nome: 'Tirar ' + x.nome }) : null) : null, bt('Fim do combate', () => agir('fimCombate'), { style: 'width:100%;margin-top:8px', title: 'Tira os efeitos do alvo, as marcas, os acúmulos e o que a sua Visão ativou' }))] : [])); });
  const arm = h('div'); let ant4; ligar(() => { const x = V.efeitoArma, k = JSON.stringify(x); if (k === ant4) return; ant4 = k; arm.replaceChildren(...(x ? [cartao('Arma: ' + x.arma, x.passivas.map(([n, t]) => h('div.pas', null, h('b', { textContent: n + ': ' }), t)), x.condicao ? h('label.lig', null, h('input', { type: 'checkbox', checked: x.ligada, onchange: e => agir('armaCondicao', { v: e.target.checked }) }), x.condicao) : null, x.sequencia ? h('div.fila', { style: 'margin-top:8px' }, h('b', { textContent: x.sequencia }), bt('Trocar de alvo', () => agir('trocarAlvo'))) : null, x.agilidade ? h('div.agil', null, h('div.forte', { textContent: 'Ataques por turno: ' + x.agilidade.ataques }), h('div.barra', { style: 'margin:4px 0 6px' }, h('i.ceu', { style: 'width:' + 100 * x.agilidade.parte[0] / x.agilidade.parte[1] + '%' }), h('b', { textContent: 'Agilidade: ' + x.agilidade.texto })), h('div.dica', { textContent: 'Cada rank custa 100 do EXP de habilidades, 5 ranks sobem 1 nível, e cada nível dá 1 ataque extra, até 3. ' + x.agilidade.exp }), h('div.fila', null, bt('Subir rank: 100 de EXP', () => agir('agilidade', { d: 1 }), { disabled: !x.agilidade.pode }), x.agilidade.tem ? bt('Devolver', () => agir('agilidade', { d: -1 }), { nome: 'Devolver rank de Agilidade' }) : null)) : null)] : [])); });
  const livre = dobravel('Dados avulsos', h('div.fila', null, e, bt('Rolar', rolar)), mesaLivre, marca('Som dos dados', () => V.cfg.som, v => { if (!v) Dados.calar(); agir('som', { v }); }));
  return h('div.cols.comb', null, h('div.c1', null, alvo, livre, bon, cartao('Registro', registro())), h('div.c2', null, atk, habilidadesCombate()), h('div.c3', null, pr, cartao('Vida e energia', ajuste('Vida', 'vida', 'Sofrer dano', 'Curar'), ajuste('Energia', 'energia', 'Gastar', 'Recuperar')), arm, vis, cartao('Dados do ataque', mesaAtaque)));
}
function caixaReacao(x) { const el = n => h('img', { src: 'visao_' + n.replace('á', 'a') + '.png', alt: n }), c = h('div.reacao', { nome: 'Reação ' + x.nome }, h('div.tp', null, el(x.e1), el(x.e2), h('span', { textContent: x.nome })), h('div.cx', null, x.dano ? h('div.rot', { textContent: 'Dano: ' + x.dano }) : null, h('div.dica', { textContent: 'O que faz:' }), h('div.ef', { textContent: x.efeito }))); c.style.setProperty('--c1', x.c1); c.style.setProperty('--c2', x.c2); return c; }
function placa(p) { return h('div.placa', { style: 'background:' + p.cor }, h('div.t', { textContent: p.titulo }), p.dano ? h('div.d', { textContent: p.dano }) : null, p.texto, p.margem ? h('div.m' + (p.acertou ? '.ok' : ''), { textContent: p.margem }) : null); }
async function atacar(o_que = 'atacar', args = {}, mesa = mesaAtaque, res = resultado, antes = () => { }) {
  if (concluir) { terminar(); return; } // clicar durante a rolagem só pula a animação
  concluir = () => { }; let o; try { o = await api(o_que, args, false); } catch (e) { concluir = null; perguntar(String(e), ['Fechar']); return; } concluir = null; antes(); if (mesaLivre) mesaLivre.replaceChildren(); res.replaceChildren(dica('Rolando os dados...'));
  rolarDados(mesa, o.x.linhas, () => { res.replaceChildren(...o.x.placas.map(placa), ...(o.x.alvo ? [h('div.forte', { textContent: o.x.alvo })] : []), ...(o.x.notas || []).map(t => h('div.nota', { textContent: t }))); receber(o.v); if (innerWidth <= 760 && res.isConnected) res.scrollIntoView({ block: 'nearest', behavior: 'smooth' }); }); if (mesa.isConnected) mesa.scrollIntoView({ block: 'nearest', behavior: innerWidth <= 760 ? 'smooth' : 'auto' });
}
// os dados rolam de 2 em 2, sem misturar categorias; quanto mais rodadas, mais rápida cada uma
const terminar = () => { const c = concluir; concluir = null; if (c) c(); };
function tamanhoDados() { for (const m of document.querySelectorAll('.mesa')) if (m.clientWidth && m.dataset.n) { m.style.setProperty('--t', Math.max(.5, Math.min(1.55, (m.clientWidth - 14) / (74 * m.dataset.n)))); } for (const d of naMesa) d.lado = 0; for (const d of naMesa) if (d.pronto) { d.medir(); d.desenhar(d.pose); }; }
function rolarDados(mesa, linhas, fim) {
  terminar(); mesa.replaceChildren(); const pecas = [], grupos = [], levas = []; let cheia = 1;
  for (const l of linhas) { if (l.nome) mesa.append(h('div.rot', { textContent: l.nome })); const w = h('div.linha'); let fase = 2; const conta = {};
    for (const g of l.grupos) { const ds = g.pecas.map(p => new Dados.Dado(p)), e = h('div.grupo.escondido', null, h('span', { textContent: g.nome }), h('div', null, ds.map(d => { d.el.classList.add('escondido'); return d.el; }), g.total > ds.length ? 'e mais ' + (g.total - ds.length) : null)); if (g.fase === 2 && fase < 2) w.append(h('div.quebra')); fase = g.fase; w.append(e); pecas.push(...ds); grupos.push(e); conta[g.fase === 2 ? 2 : 1] = (conta[g.fase === 2 ? 2 : 1] || 0) + ds.length; for (let i = 0; i < ds.length; i += 2) levas.push([e, ds.slice(i, i + 2)]); }
    cheia = Math.max(cheia, ...Object.values(conta)); mesa.append(w); }
  naMesa = pecas; mesa.dataset.n = Math.max(3, Math.min(5, cheia)); tamanhoDados(); const tempo = Math.max(350, Math.min(900, 4500 / Math.max(1, levas.length))); let vez = -1, pulou = true, relogio; mesa.classList.add('rolando'); mesa.title = 'Clique para pular a animação';
  concluir = () => { clearTimeout(relogio); if (pulou) Dados.calar(); mesa.classList.remove('rolando'); mesa.title = ''; mesa.onclick = null; for (const e of grupos) e.classList.remove('escondido'); for (const d of pecas) { d.el.classList.remove('escondido'); if (!d.pronto) d.parar(); } fim(); };
  if (!levas.length || !mesa.isConnected) { terminar(); return; } mesa.onclick = terminar;
  const passo = () => { if (vez >= 0) levas[vez][1].forEach(d => d.parar()); if (++vez >= levas.length) { pulou = false; terminar(); return; } const [e, ds] = levas[vez], bat = []; e.classList.remove('escondido'); ds.forEach((d, i) => { d.el.classList.remove('escondido'); bat.push(...d.lancar(tempo - 30, i ? tempo / 12 : 0)); }); if (V.cfg.som) Dados.tocar(bat); relogio = setTimeout(passo, tempo); }; passo();
}
// os dados e a conta aparecem dentro do quadro da própria habilidade
function usarHabilidade(i, onde, pedido = 'habilidade', dados = { i }) {
  if (concluir) { terminar(); return; } const mesa = h('div.mesa'), res = h('div', { 'aria-live': 'polite' });
  return atacar(pedido, dados, mesa, res, () => { for (const e of document.querySelectorAll('.rolou')) e.replaceChildren(); onde.replaceChildren(mesa, res); });
}
// EXP de habilidades: um só para gastar, e uma barra em cada habilidade
function valorExp(nome, valor) { const e = h('input.n', { type: 'text', inputMode: 'numeric', nome, value: valor || '', autocomplete: 'off', style: 'width:84px' }); return [e, max => { const n = /^\s*\d{1,8}\s*$/.test(e.value) ? +e.value : 0, ok = n > 0 && n <= max; e.classList.toggle('ruim', !ok); return ok ? n : 0; }]; }
function quadroExp() {
  const [e, le] = valorExp('EXP de habilidades: quantidade'), soma = s => { const n = le(10000000); if (n) { e.value = ''; agir('expHab', { n: s * n }); } };
  return cartao('EXP de habilidades', texto('div.grande', () => V.expHab.toLocaleString('pt-BR')), h('div.fila', { style: 'margin:6px 0 8px' }, e, bt('Ganhar EXP', () => soma(1)), bt('Remover EXP', () => soma(-1))), dica('É separado do XP do personagem. Gaste nas habilidades e na Agilidade. Cada 500 de EXP sobe 1 nível da habilidade.'));
}
function barraExp(le, lista, k, qual) {
  const g = h('i.ceu'), t = h('b'), [e, val] = valorExp('EXP para ' + qual, '100'), mais = bt('Gastar EXP', () => { const n = val(V.expHab); if (n) agir('investir', { lista, k, n }); }, { nome: 'Gastar EXP em ' + qual }), menos = bt('Devolver', () => { const n = val(le().total); if (n) agir('investir', { lista, k, n: -n }); }, { nome: 'Devolver EXP de ' + qual });
  ligar(() => { const x = le(); if (!x) return; g.style.width = 100 * x.tem / x.de + '%'; escreve(t, 'Nível ' + x.nivel + '  •  ' + x.tem + ' / ' + x.de + ' EXP'); mais.disabled = V.expHab < 1; menos.disabled = x.total < 1; });
  return h('div.exph', null, h('div.barra', null, g, t), h('div.fila', null, e, mais, menos));
}
function pgHabilidades() {
  const l = V.habilidades.map((x, i) => { const rolou = h('div.rolou'), b = bt('Usar', () => usarHabilidade(x.i, rolou)); ligar(() => { const y = V.habilidades[i]; b.disabled = !y.pode; escreve(b, y.pode ? 'Usar' : 'Sem energia'); }); return cartao(x.nome, h('div.habl', null, h('div', null, h('div.tp', { textContent: 'Tipo: ' + x.tipo + '   •   Custo de Energia: ' + x.custo }), texto('div.ef', () => V.habilidades[i].efeito)), b), barraExp(() => V.habilidades[i].exp, 'classe', x.i, x.nome), rolou); });
  return h('div.cols.hab', null, h('div', null, V.celular ? quadroExp() : null, l), h('div', null, V.celular ? null : quadroExp(), cartao('Registro', dica('Usar gasta a energia, rola os dados do texto e mostra a soma. Cura, escudo e efeitos no alvo você aplica na aba Combate.'), registro())));
}
// o que o próprio jogador escreve: cada habilidade ou item tem um número fixo, então apagar um não mexe nos outros
async function anotarNovo(lista, campo) { const x = await agir('anotarNovo', { lista }); if (!x || !x.num) return; const e = $(campo + x.num); if (e) { e.focus({ preventScroll: true }); e.closest('.cartao,.slot').scrollIntoView({ block: 'nearest', behavior: 'smooth' }); } }
async function anotarApagar(lista, num, nome, outro) { const n = V.campos[nome].trim(); if ((n || V.campos[outro].trim()) && await perguntar('Apagar ' + (n || (lista === 'hab' ? 'esta habilidade' : 'este item')) + '?\nNão dá para desfazer.', ['Apagar', 'Cancelar']) !== 0) return; agir('anotarApagar', { lista, num }); }
// o que a habilidade causa: um dado para rolar e um efeito que liga e desliga, com bônus no Status se a pessoa quiser
function causa(k, i) {
  const qual = ' da habilidade ' + (i + 1), eu = () => V.personalizadasEfeito[i] || {}, rolou = h('div.rolou'), dado = entrada('habDado.' + k, 'Dado' + qual, { dica: 'Exemplos: 1d20 ou 2d6 + 3. Vazio, rola os dados escritos na descrição e no efeito' }), ef = entrada('habEfeito.' + k, 'Efeito temporário' + qual, { area: true }); dado.placeholder = 'Ex.: 2d6 + 3'; ef.placeholder = 'Ex.: o alvo fica lento por 2 turnos'; ef.rows = 1;
  const rola = bt('Rolar', () => usarHabilidade(0, rolou, 'habRolar', { num: k }), { nome: 'Rolar o dado' + qual }), st = h('select', { nome: 'Bônus' + qual, onchange: () => agir('habStatus', { num: k, valor: st.value }) }, [['', 'Nenhum'], ...V.opcoes.habStatus.map(s => [s, s])].map(([v, t]) => h('option', { value: v, textContent: t }))), val = entrada('habValor.' + k, 'Valor do bônus' + qual), pc = h('span'), liga = bt('', () => agir('habAtivar', { num: k, liga: !eu().ativo }), { nome: 'Efeito' + qual });
  const lista = h('div'), novo = h('select', { nome: 'Adicionar efeito no alvo' + qual, onchange: () => { const x = V.opcoes.habAplica.find(y => y[0] === novo.value); novo.value = ''; if (x) agir('habAplica', { num: k, nome: x[0], turnos: x[1] }); } }, h('option', { value: '', textContent: 'Adicionar efeito...' }), V.opcoes.habAplica.map(([n]) => h('option', { value: n, textContent: n }))); let antes;
  ligar(() => { const l = eu().aplica || [], c = JSON.stringify(l); if (c === antes) return; antes = c; for (const o of novo.options) o.disabled = l.some(x => x.nome === o.value);
    lista.replaceChildren(...l.map(x => { const muda = n => agir('habAplica', { num: k, nome: x.nome, turnos: n }), q = h('input.n', { type: 'text', inputMode: 'numeric', autocomplete: 'off', value: x.turnos, nome: x.nome + ': ' + x.unidade + qual, onchange: () => { const n = /^\s*\d{1,3}\s*$/.test(q.value) ? +q.value : 0; if (n > 0) muda(n); else q.value = x.turnos; } }); return h('div.aplica', null, h('b', { textContent: x.nome }), q, h('span', { textContent: x.unidade }), bt('✕', () => muda(0), { nome: 'Tirar ' + x.nome + qual, title: 'Tirar' }), h('small', { textContent: x.texto })); })); });
  const q = h('div.causa', null, h('b.tcausa', { textContent: 'Pode causar os seguintes efeitos' }), h('div.campo', null, h('span', { textContent: 'Dado:' }), h('div.emlinha', null, dado, rola)), rolou, h('div.campo', null, h('span', { textContent: 'No alvo:' }), novo), lista, h('div.rot', { textContent: 'Efeito temporário:' }), ef, h('div.campo', null, h('span', { textContent: 'Bônus:' }), h('div.emlinha', null, st, val, pc, liga)));
  ligar(() => { const x = eu(); if (document.activeElement !== st) st.value = x.status || ''; val.hidden = pc.hidden = !x.status; escreve(pc, x.pc ? '%' : ''); rola.disabled = !x.rola; liga.disabled = !x.ativo && !x.tem; escreve(liga, x.ativo ? 'Encerrar' : 'Ativar'); liga.setAttribute('aria-pressed', !!x.ativo); q.classList.toggle('ativa', !!x.ativo); }); return q;
}
// o aparelho lembra quais habilidades estão compactas, pelo nome, em cada ficha. Uma sem nome só fica compacta até fechar o programa
const compactas = new Map;
function compacta(k, nome, v) {
  const chave = 'compactas.' + V.id; let l = []; try { l = JSON.parse(localStorage.getItem(chave)) || []; } catch { }
  if (v === undefined) return compactas.has(V.id + k) ? compactas.get(V.id + k) : !!nome && l.includes(nome);
  compactas.set(V.id + k, v); if (nome) try { localStorage.setItem(chave, JSON.stringify([...l.filter(x => x !== nome), ...(v ? [nome] : [])])); } catch { }
}
/** a habilidade com uma seta ao lado do nome: aberta para mudar tudo, ou compacta, só com o nome, o efeito resumido e os dados */
function cartaoHabilidade(k, i, ...dentro) {
  const c = cartao('', ...dentro), eu = () => V.personalizadasEfeito[i] || {}, cam = n => (V.campos[n + '.' + k] || '').trim(), nome = h('span'), resumo = h('div.ef'), rolou = h('div.rolou');
  const poe = v => { c.classList.toggle('compacta', v); seta.setAttribute('aria-expanded', String(!v)); seta.title = v ? 'Abrir a habilidade' : 'Deixar compacta'; };
  const seta = h('button.dobra', { type: 'button', onclick: () => { const v = !c.classList.contains('compacta'); compacta(k, cam('habNome'), v); poe(v); } }, nome, h('i', { 'aria-hidden': 'true' }));
  const rola = bt('', () => usarHabilidade(0, rolou, 'habRolar', { num: k }), { className: 'rola' }); c.firstChild.append(seta); c.append(h('div.resumo', null, resumo, rola, rolou));
  ligar(() => { const x = eu(), alvo = (x.aplica || []).map(y => y.nome + ' (' + y.turnos + ' ' + y.unidade + ')').join(', '); escreve(nome, cam('habNome') || 'Habilidade sem nome');
    escreve(resumo, [x.texto, alvo && 'No alvo: ' + alvo].filter(Boolean).join('   •   ') || cam('habDescricao') || 'Sem efeito escrito.'); resumo.title = resumo.textContent; rola.hidden = !x.rola; escreve(rola, 'Rolar ' + x.rola); rola.setAttribute('aria-label', 'Rolar ' + (cam('habNome') || 'habilidade ' + (i + 1))); });
  poe(compacta(k, cam('habNome'))); return c;
}
/** na Mesa online, só o mestre apaga habilidades */
const apagaHabilidade = () => !V.nuvem.sala || !!V.nuvem.mestre;
function pgPersonalizadas() {
  const l = V.personalizadas.map((k, i) => { const n = 'habNome.' + k, d = 'habDescricao.' + k, desc = entrada(d, 'Descrição da habilidade ' + (i + 1), { area: true }); desc.placeholder = 'Descrição: o que ela faz, custo, alcance...'; desc.rows = 2; const nome = entrada(n, 'Nome da habilidade ' + (i + 1), { lig: 'habNome.' + k }); nome.placeholder = 'Nome da habilidade';
    const apaga = bt('Apagar', () => anotarApagar('hab', k, n, d), { nome: 'Apagar habilidade ' + (i + 1) }); ligar(() => apaga.hidden = !apagaHabilidade());
    return cartaoHabilidade(k, i, h('div.campo', null, h('span', { textContent: 'Nome:' }), h('div.emlinha', null, nome, apaga)), desc, causa(k, i), barraExp(() => V.personalizadasExp[i], 'hab', k, 'habilidade ' + (i + 1))); });
  return h('div.proprias', null, quadroExp(), cartao('Habilidades personalizadas', dica(l.length ? 'Escreva o nome, a descrição e o que ela causa. Tudo é salvo sozinho. Use as habilidades na aba Combate. A ativada continua valendo até você encerrar ou usar Fim do combate. A seta ao lado do nome deixa a habilidade compacta.' + (apagaHabilidade() ? '' : ' Na mesa online, só o mestre apaga habilidades.') : 'Nenhuma habilidade ainda. Crie as habilidades únicas do seu personagem, com nome e descrição.'), h('div.fila', { style: 'margin-top:10px' }, bt('Adicionar habilidade', () => anotarNovo('hab', 'habNome.')))), h('div.lista', null, l));
}
const MOCHILA = `<svg viewBox="0 0 96 96" aria-hidden="true"><defs><linearGradient id="mA" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#9A6A3F"/><stop offset=".55" stop-color="#74492A"/><stop offset="1" stop-color="#4C2D1A"/></linearGradient><linearGradient id="mB" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#B27F4E"/><stop offset="1" stop-color="#7C4F2D"/></linearGradient><linearGradient id="mO" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#F6E3AE"/><stop offset="1" stop-color="#B88D45"/></linearGradient></defs>
<path d="M35 20c0-15 26-15 26 0" fill="none" stroke="#5B3820" stroke-width="5" stroke-linecap="round"/><path d="M20 44c-10 3-11 27-3 34M76 44c10 3 11 27 3 34" fill="none" stroke="#5B3820" stroke-width="6" stroke-linecap="round"/>
<rect x="20" y="9" width="56" height="15" rx="7.5" fill="#3E5C7E" stroke="#22344C" stroke-width="1.5"/><path d="M27 13h42" stroke="#7F9FC0" stroke-width="1.5" stroke-linecap="round" opacity=".7"/><path d="M33 9v15M63 9v15" stroke="url(#mO)" stroke-width="4"/>
<path d="M19 40c0-13 9-19 29-19s29 6 29 19v38c0 7-4 10-11 10H30c-7 0-11-3-11-10z" fill="url(#mA)" stroke="#38210F" stroke-width="1.8"/>
<path d="M27 62h42v17c0 4-2 6-6 6H33c-4 0-6-2-6-6z" fill="#64401F" stroke="#38210F" stroke-width="1.5"/><path d="M30 66h36" stroke="#C99A63" stroke-width="1.2" stroke-dasharray="3 2.5"/>
<path d="M19 40c0-13 9-19 29-19s29 6 29 19v9c0 5-13 9-29 9s-29-4-29-9z" fill="url(#mB)" stroke="#38210F" stroke-width="1.8"/><path d="M23 48c5 4 15 6 25 6s20-2 25-6" fill="none" stroke="#E0B67E" stroke-width="1.2" stroke-dasharray="3 2.5"/>
<path d="M34 40v30M62 40v30" stroke="#4A2C17" stroke-width="5"/><rect x="29.5" y="60" width="9" height="8" rx="1.5" fill="none" stroke="url(#mO)" stroke-width="2.2"/><rect x="57.5" y="60" width="9" height="8" rx="1.5" fill="none" stroke="url(#mO)" stroke-width="2.2"/>
<path d="M48 27l3 8.5 8.5 3-8.5 3-3 8.500-3-8.500-8.500-3 8.500-3z" fill="url(#mO)" stroke="#6B4A20" stroke-width=".8"/></svg>`;
const MOEDA = '<svg viewBox="0 0 32 32" aria-hidden="true"><defs><linearGradient id="mM" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#FBE9B4"/><stop offset="1" stop-color="#B98A3C"/></linearGradient></defs><circle cx="16" cy="16" r="14" fill="url(#mM)" stroke="#7A5622" stroke-width="1.5"/><circle cx="16" cy="16" r="10.5" fill="none" stroke="#8E6728" stroke-width="1"/><path d="M16 8l2.2 5.800L24 16l-5.8 2.200L16 24l-2.200-5.800L8 16l5.800-2.200z" fill="#8E6728"/></svg>';
const desenho = (cls, svg) => { const e = h(cls); e.innerHTML = svg; return e; };
// − e +: um clique muda 1; segurar continua mudando
function passo(t, nome, f) {
  let espera, segurou = false; const para = () => { clearTimeout(espera); espera = 0; }, segue = async () => { segurou = true; await f(); if (espera) espera = setTimeout(segue, 60); };
  return bt(t, () => { if (segurou) segurou = false; else f(); }, { nome, className: 'passo', onpointerdown: e => { segurou = false; para(); if (!e.button) espera = setTimeout(segue, 450); }, onpointerup: para, onpointerleave: para, onpointercancel: para, oncontextmenu: e => e.preventDefault() });
}
// itens que já vêm no programa: a mochila recebe uma cópia, e o estoque nunca muda. Os de tag Mestre só chegam aqui para quem pode ver
async function abrirEstoque() {
  let todos = await agir('estoque'); if (!todos) return; const simples = t => t.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase(), REM = 'Removidos', fotos = new Map(); let filtro = 'Todos', cartas = [];
  const fim = () => { j.remove(); document.removeEventListener('keydown', tecla); removeEventListener('popstate', fim); for (const f of fotos.values()) f.then(u => u && URL.revokeObjectURL(u)); }, tecla = e => { if (e.key === 'Escape' && document.body.lastElementChild === j) { if (caixa.firstChild === lista) fim(); else voltar(); } };
  // a foto de um item criado fica neste aparelho, mesmo com a ficha de um jogador aberta
  const foto = n => { if (!fotos.has(n)) fotos.set(n, chamar('estoqueImagem', { nome: n }).then(b => b ? URL.createObjectURL(new Blob([Dados.bytes(b)])) : null).catch(() => null)); return fotos.get(n); };
  const desenhoDe = x => { const e = h('div.figura', null, x.meu && !x.imagem ? h('span', { textContent: 'Sem foto' }) : null); if (x.desenho) e.append(h('img', { src: x.desenho, alt: '' })); else if (x.imagem) foto(x.imagem).then(u => { if (u) e.append(h('img', { src: u, alt: '' })); }); return e; };
  const muda = async (nome, a) => { const l = await agir(nome, a); if (l) { todos = l; monta(); } return l; };
  const busca = h('input', { type: 'text', nome: 'Buscar no estoque', placeholder: 'Buscar item', autocomplete: 'off', spellcheck: false, oninput: () => filtra() }), chips = h('div.fila'), prateleira = h('div.prateleira'), nada = dica('Nenhum item encontrado.');
  const carta = x => {
    const outro = (t, f, dicaDe) => bt(t, f, { className: 'tirar', nome: t + ' ' + x.nome, title: dicaDe || '' }), q = h('input.n', { type: 'text', inputMode: 'numeric', value: '1', nome: 'Quantidade de ' + x.nome }), b = bt('Adicionar', async () => {
      const n = /^\d{1,6}$/.test(q.value.trim()) ? +q.value : 0; q.classList.toggle('ruim', !n); if (!n) return; b.disabled = true; const r = await agir('estoqueItem', { i: x.i, n }); b.disabled = false; if (!r) return; q.value = '1'; b.textContent = 'Adicionado ✓'; clearTimeout(b.t); b.t = setTimeout(() => b.textContent = 'Adicionar', 1200); }, { nome: 'Adicionar ' + x.nome });
    const apagar = async () => { if (await perguntar('Apagar ' + x.nome + ' do estoque?\nNão dá para desfazer. Quem já tem o item na mochila continua com ele.', ['Apagar', 'Cancelar']) === 0) muda('estoqueApagar', { i: x.i }); };
    const botoes = x.removido ? [outro('Restaurar', () => muda('estoqueTirar', { i: x.i, tira: false }), 'Volta para o estoque'), x.meu ? outro('Apagar', apagar) : null] : [q, b, x.meu ? outro('Editar', () => formulario(x)) : null, outro('Remover', () => muda('estoqueTirar', { i: x.i, tira: true }), 'Sai do estoque deste aparelho. As mochilas continuam iguais.')];
    return h('div.padrao', null, desenhoDe(x), h('div', null, h('div.tit', null, h('b', { textContent: x.nome }), h('i.tag' + (x.tag === 'Mestre' ? '.mestre' : ''), { textContent: x.tag })), h('span', { textContent: x.descricao }), h('div.por', null, botoes)));
  };
  // cada filtro sabe o próprio teste, para uma categoria chamada "Player" não se confundir com a tag
  const monta = () => {
    const vivos = todos.filter(x => !x.removido), nr = todos.length - vivos.length, l = [['Todos', 'Todos', x => !x.removido], ...[...new Set(vivos.map(x => x.tag))].map(t => ['tag/' + t, t, x => !x.removido && x.tag === t]), ...[...new Set(vivos.map(x => x.categoria))].map(c => ['cat/' + c, c, x => !x.removido && x.categoria === c])]; if (nr) l.push([REM, REM + ' (' + nr + ')', x => x.removido]);
    if (!l.some(f => f[0] === filtro)) filtro = 'Todos'; chips.replaceChildren(...l.map(([k, t, f]) => { const b = bt(t, () => { filtro = k; filtra(); }); b.k = k; b.f = f; return b; })); cartas = todos.map(carta); const y = prateleira.scrollTop; prateleira.replaceChildren(...cartas, nada); filtra(); prateleira.scrollTop = y;
  };
  const filtra = () => { const t = simples(busca.value.trim()), f = [...chips.children].find(b => b.k === filtro).f; let n = 0; todos.forEach((x, i) => { const v = f(x) && simples(x.nome + ' ' + x.descricao + ' ' + x.categoria).includes(t); cartas[i].hidden = !v; n += v; }); nada.hidden = n > 0; for (const b of chips.children) b.setAttribute('aria-pressed', b.k === filtro); };
  function formulario(x) {
    let dados = null, sem = false; const mestre = !!V.nuvem.mestre, texto = (nome, v, max, p) => h('input', { type: 'text', nome, value: v, maxLength: max, autocomplete: 'off', ...p }), nome = texto('Nome do novo item', x ? x.nome : '', 80), cat = texto('Categoria', x ? x.categoria : '', 40, { list: 'categorias', placeholder: 'Ex.: Poções' }), desc = h('textarea', { nome: 'Descrição do novo item', value: x ? x.descricao : '', maxLength: 500, rows: 3 });
    const tag = h('select', { nome: 'Tag' }, (mestre ? ['Player', 'Mestre'] : ['Player']).map(t => h('option', { value: t, textContent: t }))); tag.value = x ? x.tag : 'Player';
    const im = h('img', { alt: '', hidden: true }), tx = h('span', { textContent: 'Foto' }), mostra = u => { im.hidden = !u; tx.hidden = !!u; if (u) im.src = u; tira.hidden = !u; }, tira = bt('Tirar a foto', () => { dados = null; sem = true; mostra(null); });
    const escolhe = bt('', async () => { const a = await escolherArquivo('image/*'); if (!a) return; try { dados = await prepararImagem(a, 512); sem = false; mostra('data:image/' + (dados.startsWith('/9j') ? 'jpeg' : 'png') + ';base64,' + dados); } catch (e) { perguntar(String(e), ['Fechar']); } }, { className: 'quadro', nome: 'Foto do novo item', title: 'Clique para escolher uma imagem.' }); escolhe.append(tx, im); mostra(null); if (x && x.imagem) foto(x.imagem).then(u => { if (!dados && !sem) mostra(u); });
    const salvar = bt('Salvar no estoque', async () => { nome.classList.toggle('ruim', !nome.value.trim()); if (!nome.value.trim()) { nome.focus(); return; } salvar.disabled = true; const l = await agir('estoqueSalvar', { ...(x ? { i: x.i } : {}), nome: nome.value, categoria: cat.value, descricao: desc.value, tag: tag.value, ...(dados ? { dados } : {}), semFoto: sem }); salvar.disabled = false; if (!l) return; todos = l; filtro = 'Todos'; busca.value = ''; voltar(); if (!x) prateleira.scrollTop = prateleira.scrollHeight; });
    caixa.replaceChildren(h('div.formitem', null, h('div.fotoitem', null, escolhe, tira), h('div', null, h('h3', { textContent: x ? 'Editar item' : 'Novo item' }), campo('Nome:', nome), campo('Categoria:', cat), campo('Tag:', tag), mestre ? null : dica('Para criar itens de Mestre, entre numa mesa online como mestre.'), h('div.rot', { textContent: 'Descrição:' }), desc, dica('O item fica no estoque deste aparelho.'), h('div.fila.fim', null, bt('Cancelar', () => voltar()), salvar)), h('datalist', { id: 'categorias' }, [...new Set(todos.map(y => y.categoria))].map(c => h('option', { value: c }))))); if (!V.celular) nome.focus();
  }
  const lista = h('div.vista', null, h('div.filtros', null, busca, bt('Novo item', () => formulario(), { className: 'novoitem' }), chips), prateleira), caixa = h('div.vista', null, lista), voltar = () => { caixa.replaceChildren(lista); monta(); };
  const j = h('div.janelinha', { role: 'dialog', nome: 'Estoque de itens', onclick: e => { if (e.target === j && caixa.firstChild === lista) fim(); } }, h('div.estoque', null, h('div.cabeca', null, h('h2', { textContent: 'Estoque de itens' }), bt('Fechar', fim)), caixa));
  monta(); document.body.append(j); document.addEventListener('keydown', tecla); addEventListener('popstate', fim); if (!V.celular) busca.focus();
}
function slotVazio() {
  return h('div.slot.vazio', null, h('b', { textContent: '+', 'aria-hidden': 'true' }), h('span', { textContent: 'Adicionar item' }), h('div.fila', null, bt('Em branco', () => anotarNovo('item', 'itemNome.')), bt('Do estoque', abrirEstoque)));
}
function pgInventario() {
  const l = V.itens.map((k, i) => { const n = 'itemNome.' + k, d = 'itemDescricao.' + k, x = ' ' + (i + 1), nome = entrada(n, 'Nome do item' + x, { lig: 'itemNome.' + k }), desc = entrada(d, 'Descrição do item' + x, { area: true }), muda = v => () => agir('itemPasso', { num: k, d: v }); nome.placeholder = 'Nome do item'; desc.placeholder = 'Descrição'; desc.rows = 1;
    return h('div.slot', null, quadro('item.' + k, () => V.itensFoto[i] || '', 'Foto', { nome: 'Foto do item' + x, lado: 512 }), h('div.info', null, h('div.nomeitem', null, nome, bt(V.celular ? 'Apagar' : '×', () => anotarApagar('item', k, n, d), { nome: 'Apagar item' + x, title: 'Apagar este item', className: 'apaga' })), desc, h('div.qtd', null, h('span', { textContent: 'Quantidade:' }), passo('−', 'Diminuir item' + x, muda(-1)), entrada('itemQtd.' + k, 'Quantidade do item' + x), passo('+', 'Aumentar item' + x, muda(1))))); });
  const grana = v => () => agir('dinheiroPasso', { d: v });
  return h('div.inv', null, h('section.bolsa', null, desenho('div.mochila', MOCHILA), h('div.nomeinv', null, h('h2', { textContent: 'Inventário' }), h('span', { textContent: l.length === 1 ? '1 slot em uso' : l.length + ' slots em uso' })), h('div.grana', null, h('span', null, desenho('i.moeda', MOEDA), 'Nexis'), h('div', null, passo('−', 'Diminuir Nexis', grana(-1)), entrada('dinheiro', 'Nexis'), passo('+', 'Aumentar Nexis', grana(1))))),
    h('div.slots', null, l, slotVazio()), h('div.totinv', null, 'Itens na mochila: ', texto('b', () => V.itensTotal)));
}
function pgMemo() {
  const im = cartao('Memosprite', quadro('memo', () => V.imagens.memo, 'Imagem do Memosprite', { cls: 'pe' }), campo('Nome:', entrada('memoNome', 'Nome')), campo('Dados:', entrada('memoDados', 'Dados', { dica: 'Exemplos: 2d6 ou 1d8 + 3' })), texto('div.forte', () => V.memo.rolagem), marca('Ataca junto comigo', () => V.memo.ataca, v => agir('memoAtaca', { v })), dica('Se você acertar, ele acerta sem rolar. Se você errar, ele rola a própria Precisão. Nas reações dele vale a sua Maestria Elemental, e o efeito no alvo entra só uma vez por rodada.')); im.classList.add('img', 'cresce');
  const st = cartao('Status', h('div.blocos', null, V.memo.status.map((s, i) => h('div.bloco', null, h('span', { textContent: s.nome }), texto('b', () => V.memo.status[i].valor))))); st.classList.add('cresce');
  return h('div.cols.memo', null, h('div', null, im), h('div', null, cartao('Vida', barra('verde', () => V.memo.vida, 'HP', true), h('div', { style: 'height:12px' }), ajuste('HP', 'memo', 'Sofrer dano', 'Curar')), st));
}
const FUNDO_SET = { 5: '#6E4F35,#B5812F,#EBC25E', 4: '#3F3563,#6E4FA3,#A97FD6' }, ESTRELAS = [[0, 'Sem artefato'], [3, '★★★'], [4, '★★★★'], [5, '★★★★★']];
function pgSet() {
  const op = () => [...(V.set.todos ? [] : [[0, 'Mudar todos']]), ...[3, 4, 5].map(n => [n, 'Todos os artefatos ' + n + ' estrelas']), ...(V.set.desfazer ? [['d', 'Desfazer']] : [])];
  const todos = () => lista(op(), () => V.set.todos, v => v === 'd' ? agir('desfazerTodos') : +v ? agir('todos', { v: +v }) : null, 'Todos os artefatos', { dica: 'Muda as estrelas das cinco peças de uma vez. Principal, secundários e pontos que ainda cabem são mantidos.' });
  const tot = cartao('Total do Set', h('div.totset', null, texto('div.forte', () => V.set.total || 'Nenhum bônus ainda. Escolha as estrelas de cada peça abaixo.'), parte(() => V.set.todos + '|' + V.set.desfazer, todos)), h('div.dica.some', { textContent: 'Cada peça tem os próprios Pontos de Aprimoramento. Use as setas ▲ ▼ para distribuir. Valor final = base + (base × pontos).' })); tot.classList.add('tot'); tot.firstChild.classList.add('some');
  const chaveDe = p => JSON.stringify([p.estrelas, p.principal, p.antigos, p.secundarios.map(s => [s.nome, s.opcoes])]);
  return h('div', { id: 'set' }, tot, h('div.pecas', null, V.set.pecas.map((_, k) => parte(() => chaveDe(V.set.pecas[k]), () => peca(V.set.pecas[k], k), caberLogo))));
}
function peca(p, k) {
  const muda = (que, x) => agir('artefato', { k, que, ...x }), q = quadro('set.' + k, () => V.set.pecas[k].imagem, 'Imagem', { padrao: 'artefato_' + p.nome.replace('ó', 'o') + (p.estrelas ? '_' + p.estrelas : '') + '.png', apagado: !p.estrelas }); q.style.background = `linear-gradient(${FUNDO_SET[p.estrelas] || '#50546F,#4C7D97,#55A9B8'})`;
  const c = [q, h('div.est', null, h('span.rot', { textContent: 'Estrelas:' }), lista(ESTRELAS, () => V.set.pecas[k].estrelas, v => muda('estrelas', { v: +v }), p.nome + ': Estrelas'))];
  if (!p.estrelas) c.push(...(p.antigos ? [h('div.rot', { textContent: 'Valores antigos: ' + p.antigos }), dica('Continuam somando até você escolher as estrelas.'), bt('Apagar valores antigos', () => muda('apagar'), { style: 'margin-top:8px' })] : [dica('Escolha as estrelas para montar esta peça.')]));
  else {
    c.push(h('div.princ', null, h('div.c', null, 'Principal', h('b', { textContent: p.valor })), p.principais.length === 1 ? h('div.fixo', { textContent: p.principal }) : lista(p.principais, () => V.set.pecas[k].principal, v => muda('principal', { v }), p.nome + ': Principal')));
    const r = h('span'); ligar(() => { const x = V.set.pecas[k]; escreve(r, x.livresTexto); r.style.color = x.livres < 0 ? '#B03A2E' : x.livres > 0 ? '#3E7A3A' : '#6A6055'; }); c.push(h('div.lp', null, 'Pontos:', entrada('artTotal.' + k, p.nome + ': Pontos'), r), h('div.dica.rot.some', { textContent: 'Secundários', style: 'margin:0' }));
    p.secundarios.forEach((s, i) => { const n = p.nome + ': Secundário ' + (i + 1), le = () => V.set.pecas[k].secundarios[i], seta = (t, d, a) => bt(t, () => muda('ponto', { i, d }), { nome: a + ' ' + n }), sobe = seta('▲', 1, 'Subir'), desce = seta('▼', -1, 'Descer'), v = h('span'), cada = h('small'); ligar(() => { const x = le(); sobe.disabled = !x.sobe; desce.disabled = !x.desce; escreve(v, x.valor); escreve(cada, x.cada); });
      c.push(h('div.sec', null, lista([['', 'Escolher'], ...s.opcoes], () => le().nome, x => muda('secundario', { i, v: x }), n), h('div.b', null, sobe, desce, texto('b', () => le().pontos, { title: 'Pontos colocados' }), h('span.v', null, cada, v)))); });
  }
  const e = cartao(p.nome, ...c); e.classList.add('peca'); return e;
}
// faz a aba Set caber sem rolagem: se a imagem ficaria pequena, junta o Total numa linha e, se ainda faltar, diminui tudo um pouco
let cabendo = false; const caberLogo = () => { if (cabendo) return; cabendo = true; queueMicrotask(() => { cabendo = false; if (pagina === 'Set') caberSet(); }); };
function caberSet() {
  const s = $('set'); if (!s) return; const larga = innerWidth > 1020, k = larga ? [innerWidth, $('corpo').clientWidth, $('corpo').clientHeight, V.set.total.length >> 5, ...V.set.pecas.map(p => p.estrelas + p.antigos)].join('|') : ''; if (s.dataset.k === k) return; s.dataset.k = k;
  s.style.zoom = 1; s.classList.remove('junto'); s.style.removeProperty('--img'); if (!larga) return; const cabe = $('corpo').clientHeight - 20;
  const mede = (e, junto) => { s.classList.toggle('junto', junto); s.style.zoom = e; s.style.setProperty('--img', '56px'); return 56 + (cabe - s.getBoundingClientRect().height) / e; }; let alt = mede(1, false); if (alt < 185) for (let e = 1; ; e -= .04) { alt = mede(e, true); if (alt >= (e > .9 ? 185 : 150) || e <= .72) break; } s.style.setProperty('--img', Math.floor(Math.max(56, Math.min(220, alt))) + 'px');
}
function pgNivel() {
  const g = h('i.ceu'), gt = h('b'); ligar(() => { g.style.width = 100 * V.nivel.barra + '%'; escreve(gt, V.nivel.barraTexto); }); const e = h('input.n', { type: 'text', inputMode: 'numeric', nome: 'XP ganho', autocomplete: 'off', style: 'width:100px' }), add = s => { const n = /^\s*\d{1,8}\s*$/.test(e.value) ? +e.value : 0, ok = n > 0 && n <= 10000000; e.classList.toggle('ruim', !ok); if (ok) { e.value = ''; agir('xp', { n: s * n }); } };
  const tab = h('div.tab', null, h('div.cab', null, ['Nível', 'XP total', 'Para subir', 'Pontos'].map(t => h('span', { textContent: t }))), V.nivel.linhas.map((x, i) => { const sobe = h('span.sobe'), l = h('div', null, h('span.selo', { textContent: x.nivel }), x.primeiro ? h('span', { textContent: '0' }) : entrada('nivelXp.' + x.i, 'XP do nível ' + x.nivel), sobe, entrada('nivelPontos.' + x.i, 'Pontos do nível ' + x.nivel)); ligar(() => { const y = V.nivel.linhas[i]; l.className = (y.atual ? 'atual ' : '') + (y.passou ? 'passou' : ''); l.title = y.atual ? 'Nível atual de ' + V.cab.nome : ''; escreve(sobe, y.sobe); sobe.classList.toggle('ruim', y.ruim); }); return l; })), ini = entrada('pontosIniciais', 'Pontos iniciais'); ini.style.width = '90px';
  return h('div.cols.niv', null, cartao('Progresso', texto('div.grande', () => V.nivel.titulo), texto('div', () => V.nivel.pontos), h('div.barra.alta', { style: 'margin:10px 0 12px' }, g, gt), h('div.fila', null, e, bt('Ganhar XP', () => add(1)), bt('Remover XP', () => add(-1))), dica('Remover XP volta no máximo 1 nível por vez e para no começo do nível anterior. Nunca fica abaixo de 0.')),
    V.visita ? null : cartao('Tabela de níveis', dica('Valores provisórios. Troque pelos do seu sistema. A tabela vale para todos os personagens.'), h('div', { style: 'height:8px' }), campo('Pontos iniciais:', ini), dica('Somam aos 5 com que cada atributo começa.'), texto('div.rot', () => V.nivel.erro, { style: 'color:#B03024;margin:8px 0 4px' }), tab, h('div.fila', { style: 'margin-top:10px' }, bt('Adicionar nível', () => agir('nivelMais')), bt('Remover último', () => agir('nivelMenos')))));
}
function pgRegras() {
  const imp = async () => { const a = await escolherArquivo('.xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'); if (a) agir('importar', { dados: await base64(a) }); }, p = t => h('div', { textContent: t });
  return h('div.cols.niv', null, h('div', null, cartao('Acerto', p('1.  O alvo rola o Desvio num d100. Se tirar o Desvio dele ou menos, ele desvia.'), p('2.  Você rola o acerto. A chance é 5% (base) + sua Precisão. Exemplo: 5% + 32% = 37%. Se o alvo desviou, tira o Desvio dele inteiro.'), dica('O Desvio base é 5%. A ficha rola de 0,1 a 100,0 para contar frações como 7,5%.')),
    V.celular ? cartao('Seus arquivos', p('As fichas são salvas sozinhas dentro do aplicativo, neste celular. Se você desinstalar o Astralis, elas são apagadas.'), dica('Para levar uma ficha para outro aparelho, use Enviar ficha no menu ou Fichas na nuvem, na aba Mesa online.')) : cartao('Seus arquivos', p('As fichas são salvas sozinhas nesta pasta:'), h('div.rot', { textContent: V.cfg.pasta, style: 'font-size:13px;overflow-wrap:anywhere;margin-bottom:10px' }), bt('Abrir pasta', () => chamar('abrirPasta', {}).catch(() => { })), dica('Para levar uma ficha para outro aparelho, use Enviar ficha no menu ou Fichas na nuvem, na aba Mesa online.'))),
    h('div', null, cartao('Regras da planilha', texto('div', () => V.regras), dica('Mudou uma arma, reação ou habilidade na aba Atributo da planilha? Salve a planilha e importe aqui. A planilha não é alterada.'), V.visita ? null : h('div.fila', { style: 'margin-top:10px' }, bt('Importar da planilha', imp), bt('Voltar às regras originais', () => agir('originais')))), cartao('Como o dano é calculado', p('1.  Dados da arma + (Ataque, Maestria ou os dois) × Rank.'), p('2.  Se acertou, rola de novo. Tirou até a taxa de Crítico, multiplica o dano por 1 + Dano Crítico (50% = × 1,5).'), p('3.  Soma o dano da reação, que não aumenta com o crítico.'), p('4.  Subtrai a Defesa do alvo. Se a Divergência deixar a Defesa negativa, o que passar de 0 soma no dano.'), dica('Divergência: tira 25 × o seu nível da Defesa do alvo. Dano que ignora Resistências e Dano de Ruptura não podem ser reduzidos por nada.'))));
}

// ---- abrir
(async () => {
  try { const [corpos, o] = await Promise.all([chamar('corpos', {}), chamar('estado', {})]); Dados.corpos(corpos); V = o.v; moldura(); montar(); janela('pronta'); adiantar(); folga(() => Object.values(CENA).forEach(cena)); if (o.x.avisos.length) perguntar(o.x.avisos.join('\n'), ['Fechar']); if (nativo) procurarAtualizacao(false); ligarOnline(); }
  catch (e) { document.body.replaceChildren(h('div.janelinha', null, h('div', { textContent: 'Não consegui abrir o programa.\n' + e }))); throw e; }
  addEventListener('resize', medirLogo); addEventListener('pointerdown', () => Dados.preparar(() => chamar('sons', {})), true);
  addEventListener("popstate", e => { if ($("tudo").classList.contains("aberto") && pagina !== (e.state && e.state.p || "Ficha")) { gaveta(false); history.pushState({ p: pagina }, ""); return; } gaveta(false); ir(e.state && e.state.p || 'Ficha', true); }); document.addEventListener('visibilitychange', () => { if (document.hidden) { if (document.activeElement) document.activeElement.blur(); terminar(); api('pausa'); } });
})();

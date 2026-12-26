// node testes/servidor.mjs http://127.0.0.1:8787  (o servidor precisa estar rodando)
const U = process.argv[2]; let ruins = 0, n = 0; const ok = (c, t) => { n++; if (!c) { ruins++; console.log('FALHOU', t); } };
const LENTO = /127\.0\.0\.1|localhost/.test(U) ? 1 : 8, espera = ms => new Promise(r => setTimeout(r, ms * LENTO)), ped = async (c, o = {}) => { const r = await fetch(U + c, o); return { s: r.status, j: await r.clone().json().catch(() => null), r }; };
const jog = nome => ({ nome, linha: 'Nível 1', elemento: 'Pyro', vida: [10, 20], energia: [1, 2] });
function entrar(cod, id, j, alvo, mestre) { return new Promise((bom, ruim) => { const w = new WebSocket(U.replace('http', 'ws') + '/sala', ['astralis', cod]), p = { w, l: [], manda: o => w.send(JSON.stringify(o)), ult: t => p.l.filter(x => x.t === t).at(-1) }; w.onopen = () => { p.manda({ t: 'entrar', id, jogador: j, alvo, mestre, abre: true }); bom(p); }; w.onmessage = e => p.l.push(e.data === 'oi' ? { t: 'oi' } : JSON.parse(e.data)); w.onclose = e => p.fechou = e.code; w.onerror = () => ruim(new Error('recusou')); }); }
const alvo = (v = 100) => ({ elemento: 'Cryo', vida: v, vidaMax: 100, defesa: 5, desvio: .05, efeitos: [] }), A = 'a'.repeat(32), B = 'b'.repeat(32);

async function mesa() {
  const { j: { codigo } } = await ped('/sala', { method: 'POST' }); ok(/^[2-9A-HJKMNP-Z]{8}$/.test(codigo), 'código da mesa');
  ok(await entrar('ZZZZZZZZ', A, jog('x')).then(() => 0, () => 1), 'mesa que não existe é recusada'); ok(await entrar('ab', A, jog('x')).then(() => 0, () => 1), 'código torto é recusado');
  const a = await entrar(codigo, A, jog('Ana'), alvo()); await espera(150); const b = await entrar(codigo.toLowerCase(), B, jog('Bia'), alvo(7)); await espera(200);
  ok(b.ult('tudo').alvo.vida === 100, 'quem chega recebe o alvo da mesa'); ok(a.ult('jogadores').jogadores.length === 2, 'os dois se veem');
  a.manda({ t: 'alvo', n: 1, muda: { vida: -10, por: [{ nome: 'Carregado', tipo: 'marcas', elemento: 'Electro', guardado: 1, soma: 1 }] } }); b.manda({ t: 'alvo', n: 1, muda: { vida: -25, por: [{ nome: 'Carregado', tipo: 'marcas', elemento: 'Electro', guardado: 1, soma: 1 }] } }); await espera(200);
  const x = a.ult('alvo'), y = b.ult('alvo'); ok(x.alvo.vida === 65 && y.alvo.vida === 65, 'dois golpes juntos contam os dois'); ok(x.alvo.efeitos[0].guardado === 2, 'as marcas somam'); ok(x.ack === 1 && y.ack === 1, 'cada um sabe que chegou');
  a.manda({ t: 'alvo', n: 2, muda: { vida: -999, tirar: ['Carregado'], defesa: 9 } }); a.manda({ t: 'rolagem', titulo: 'Ana acertou', det: '<b>oi</b>' }); await espera(200);
  ok(b.ult('alvo').alvo.vida === 0 && !b.ult('alvo').alvo.efeitos.length && b.ult('alvo').alvo.defesa === 9, 'vida não passa de 0 e efeito sai'); ok(b.ult('rolagem').rolagem.nome === 'Ana' && b.ult('rolagem').rolagem.det === '<b>oi</b>', 'rolagem chega com o nome');
  a.w.send('lixo'); a.manda({ t: 'alvo', muda: { por: [{ nome: 5 }, null].filter(Boolean), vida: 'x' } }); a.w.send('oi'); await espera(150); ok(a.ult('oi'), 'mensagem ruim não derruba');
  b.w.close(); await espera(200); ok(a.ult('jogadores').jogadores.find(j => j.id === B).on === false && b.fechou, 'quem caiu aparece fora, e a ligação fecha dos dois lados');
  const b2 = await entrar(codigo, B, jog('Bia')); await espera(200); ok(b2.ult('tudo').rolagens.length === 1 && a.ult('jogadores').jogadores.length === 2, 'voltar não duplica e traz as rolagens');
  b2.manda({ t: 'sair' }); await espera(200); ok(a.ult('jogadores').jogadores.length === 1, 'sair tira da lista');
  const a2 = await entrar(codigo, A, jog('Ana')); await espera(200); ok(a.fechou && a2.ult('jogadores').jogadores[0].on, 'o mesmo aparelho entra uma vez só');
  a2.w.send(JSON.stringify({ t: 'rolagem', titulo: 'x', det: 'y'.repeat(50000) })); await espera(200); ok(a2.fechou === 1008, 'mensagem gigante é recusada');
  const c = await entrar(codigo, A, jog('Ana')); for (let i = 0; i < 150; i++) if (c.w.readyState === 1) c.manda({ t: 'rolagem', titulo: 'x' + i }); await espera(500); ok(c.fechou === 1008, 'enxurrada é cortada');
}
async function cargos() {
  const { j: { codigo, mestre } } = await ped('/sala', { method: 'POST' }); ok(/^[2-9A-HJKMNP-Z]{12}$/.test(mestre), 'a mesa nasce com a chave do mestre'); const M = 'c'.repeat(32), F = 'd'.repeat(32);
  const m = await entrar(codigo, M, jog('Meu'), alvo(), mestre), a = await entrar(codigo, A, jog('Ana')), b = await entrar(codigo, B, jog('Bia')), f = await entrar(codigo, F, jog('Falso'), undefined, 'ZZZZZZZZZZZZ'); await espera(300);
  ok(f.fechou === 4003, 'chave errada não entra'); const l = a.ult('jogadores').jogadores; ok(l.length === 3 && l.filter(j => j.mestre).map(j => j.id).join() === M && !JSON.stringify(a.l).includes(mestre), 'só um mestre, e a chave não vaza');
  m.manda({ t: 'abrir', para: A }); await espera(200); ok(a.ult('abrir').de === M && !b.ult('abrir'), 'o pedido chega só em quem foi pedido');
  a.manda({ t: 'ficha', para: M, corpo: { x: 'é'.repeat(200000) } }); await espera(400); ok(m.ult('ficha').de === A && m.ult('ficha').corpo.x.length === 200000 && !b.ult('ficha'), 'a ficha chega só no mestre');
  m.manda({ t: 'mudar', para: A, corpo: { n: 1 } }); await espera(200); ok(a.ult('mudar').corpo.n === 1, 'o mestre muda a ficha');
  for (const t of ['abrir', 'mudar', 'fechar', 'querImagem', 'imagem', 'ficha']) { b.manda({ t, para: A, corpo: {} }); b.manda({ t, para: M, corpo: {} }); } await espera(300);
  ok(a.l.filter(x => x.de === B).length === 0, 'jogador não alcança a ficha de outro jogador'); ok(m.l.filter(x => x.de === B).every(x => x.t === 'ficha' || x.t === 'imagem'), 'jogador não manda no mestre');
  m.manda({ t: 'jogador', jogador: jog('Outro') }); b.manda({ t: 'jogador', jogador: { ...jog('Bia'), mestre: true } }); m.manda({ t: 'rolagem', titulo: 'x' }); await espera(200); ok(a.ult('jogadores').jogadores.filter(j => j.mestre).length === 1, 'o cargo não se ganha mudando a ficha'); ok(a.ult('rolagem').rolagem.nome === 'Mestre', 'rolagem do mestre');
  // alguém entra com o número do mestre, mas sem a chave: não vira mestre
  const g = await entrar(codigo, M, jog('Golpe')); await espera(200); g.manda({ t: 'abrir', para: A }); a.manda({ t: 'ficha', para: M, corpo: {} }); await espera(200); ok(a.l.filter(x => x.t === 'abrir').length === 1 && !g.ult('ficha'), 'sem a chave não é mestre');
}
async function cofre() {
  const { j: { codigo } } = await ped('/cofre', { method: 'POST' }), h = { Authorization: 'Bearer ' + codigo }, P = (c, m, b) => ped(c, { method: m, headers: h, body: b === undefined ? undefined : b instanceof Uint8Array ? b : JSON.stringify(b) }); ok(codigo.length === 20, 'código das fichas');
  ok((await ped('/cofre', { headers: { Authorization: 'Bearer ' + 'Z'.repeat(20) } })).s === 404 && (await ped('/cofre')).s === 404, 'sem código não entra');
  const f = (base, dados, imagens = []) => ({ base, dados, sha: '0'.repeat(64), app: 20800, imagens }), c = '/cofre/ficha/' + A; ok((await P(c, 'PUT', f(0, 'um'))).j.versao === 1, 'guarda'); ok((await P(c, 'PUT', f(0, 'dois'))).s === 409, 'versão velha não apaga a nova');
  const r = await Promise.all([P(c, 'PUT', f(1, 'x')), P(c, 'PUT', f(1, 'y'))]); ok(r.map(x => x.s).sort().join() === '200,409', 'ao mesmo tempo, só um troca'); ok((await P(c, 'GET')).j.versao === 2, 'lê a última');
  ok((await P(c, 'PUT', f(2, 'z'.repeat(1600000)))).s === 413, 'ficha enorme é recusada'); ok((await P(c, 'PUT', { base: 2 })).s === 400 && (await P('/cofre/ficha/../x', 'GET')).s === 404, 'pedido torto é recusado');
  const im = crypto.getRandomValues(new Uint8Array(65536)), g = new Uint8Array(3 << 20); for (let i = 0; i < g.length; i += 65536) g.set(im, i); g[g.length - 1] = 77; ok((await P('/cofre/faltam', 'POST', ['a.png'])).j.faltam.length === 1, 'imagem falta'); ok((await P('/cofre/imagem/a.png', 'PUT', g)).s === 200, 'imagem grande sobe');
  const v = new Uint8Array(await (await P('/cofre/imagem/a.png', 'GET')).r.arrayBuffer()); ok(v.length === g.length && v.every((x, i) => x === g[i]), 'imagem volta igual'); ok((await P('/cofre/faltam', 'POST', ['a.png'])).j.faltam.length === 0, 'imagem não falta mais'); ok((await P('/cofre/imagem/a.exe', 'PUT', im)).s === 404, 'só imagem'); ok((await P('/cofre/faltam', 'POST', Array.from({ length: 308 }, (_, i) => 'i' + i + '.png'))).j.faltam.length === 308, 'cabe a foto de cada item');
  ok((await P(c, 'DELETE', { base: 1 })).s === 409 && (await P(c, 'DELETE', { base: 2 })).j.versao === 3, 'apagar também confere a versão'); ok((await P('/cofre', 'GET')).j.fichas[0].apagada === 1 && (await P(c, 'GET')).s === 404, 'apagada avisa os outros'); ok((await P(c, 'PUT', f(3, 'volta'))).j.versao === 4, 'dá para trazer de volta');
  ok((await P('/cofre', 'DELETE')).s === 200 && (await P('/cofre', 'GET')).s === 404, 'apagar tudo da nuvem');
}
await Promise.all([mesa(), cofre(), cargos()]);
if (process.argv[3] === 'limite') { const l = []; for (let i = 0; i < 15; i++) l.push((await ped('/sala', { method: 'POST' })).s); ok(l.includes(429), 'criar demais é barrado'); }
console.log(`${n - ruins}/${n} certos`); process.exit(ruins ? 1 : 0);

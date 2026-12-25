// Uma mesa online. Guarda o alvo, quem está jogando e as últimas rolagens; some sozinha depois de 30 dias parada.
// Cargos: é mestre quem entra com a chave criada junto com a mesa. Só o mestre pede e muda fichas; elas passam por aqui e não ficam guardadas.
import { DurableObject } from 'cloudflare:workers';
const DIA = 86400000, SUMIR = 30 * DIA, FORA = DIA / 2, ROLAGENS = 60, JOGADORES = 20, EFEITOS = 30, CURTA = 40000, LONGA = 950000;
const DO_MESTRE = ['abrir', 'fechar', 'mudar', 'imagem', 'querImagem'], DO_JOGADOR = ['ficha', 'imagem'];
const inteiro = (v, a, b, p = 0) => Number.isFinite(v) ? Math.max(a, Math.min(b, Math.trunc(v))) : p, texto = (v, n) => typeof v === 'string' ? v.slice(0, n) : '', par = v => Array.isArray(v) ? [inteiro(v[0], -1e9, 1e9), inteiro(v[1], 0, 1e9)] : [0, 0];
const jogador = j => ({ nome: texto(j.nome, 60) || 'Sem nome', linha: texto(j.linha, 120), elemento: texto(j.elemento, 20), vida: par(j.vida), energia: par(j.energia), memo: j.memo && typeof j.memo === 'object' ? { nome: texto(j.memo.nome, 60), vida: par(j.memo.vida) } : null });
const efeito = e => ({ nome: texto(e.nome, 60), dados: texto(e.dados, 40), elemento: texto(e.elemento, 20), fixo: inteiro(e.fixo, -1e9, 1e9), vida: inteiro(e.vida, 0, 1000), turnos: inteiro(e.turnos, 0, 9999), quebra: texto(e.quebra, 40), terreno: !!e.terreno, tipo: texto(e.tipo, 20), guardado: inteiro(e.guardado, 0, 1e9), novo: !!e.novo });
const alvoDe = a => ({ elemento: texto(a.elemento, 20), vida: inteiro(a.vida, 0, 9999999), vidaMax: inteiro(a.vidaMax, 0, 9999999), defesa: inteiro(a.defesa, 0, 9999999), desvio: Number.isFinite(a.desvio) ? Math.max(0, Math.min(1, a.desvio)) : .05, efeitos: (Array.isArray(a.efeitos) ? a.efeitos : []).slice(0, EFEITOS).map(efeito).filter(e => e.nome) });

/// junta a mudança de uma pessoa ao que a mesa já tem: a Vida e o que se acumula somam a diferença, para dois golpes ao mesmo tempo contarem os dois
export function juntar(a, m) {
  const n = { ...a, efeitos: a.efeitos.map(e => ({ ...e })) };
  if (Number.isFinite(m.vida)) n.vida = inteiro(n.vida + m.vida, 0, 9999999);
  for (const k of ['elemento', 'vidaMax', 'defesa', 'desvio']) if (m[k] !== undefined) n[k] = m[k];
  for (const x of Array.isArray(m.tirar) ? m.tirar : []) n.efeitos = n.efeitos.filter(e => e.nome !== x);
  for (const x of (Array.isArray(m.por) ? m.por : []).slice(0, EFEITOS)) {
    const novo = efeito(x), i = n.efeitos.findIndex(e => e.nome === novo.nome);
    if (i < 0) { n.efeitos.push(novo); continue; }
    if (Number.isFinite(x.soma)) novo.guardado = Math.max(0, n.efeitos[i].guardado + Math.trunc(x.soma)); if (novo.tipo === 'marcas' || novo.tipo === 'queimado') novo.guardado = Math.min(6, novo.guardado); n.efeitos[i] = novo;
  }
  return alvoDe(n);
}

export class Sala extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env); this.ritmo = new WeakMap(); this.ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair('oi', 'oi'));
    ctx.blockConcurrencyWhile(async () => { const g = await ctx.storage.get(['criada', 'alvo', 'jogadores', 'rolagens', 'conta', 'alarme', 'chave']); this.chave = g.get('chave') || ''; this.criada = g.get('criada'); this.alvo = g.get('alvo') || null; this.jogadores = g.get('jogadores') || {}; this.rolagens = g.get('rolagens') || []; this.conta = g.get('conta') || 0; this.alarme = g.get('alarme') || 0; });
  }
  async criar(chave) { if (this.criada) return false; this.criada = Date.now(); this.chave = chave; await this.ctx.storage.put({ criada: this.criada, chave }); await this.adiar(); return true; }
  // o prazo só é regravado uma vez por dia
  async adiar() { const agora = Date.now(); if (this.alarme - agora > SUMIR - DIA) return; this.alarme = agora + SUMIR; await this.ctx.storage.put('alarme', this.alarme); await this.ctx.storage.setAlarm(this.alarme); }
  async alarm() { if (this.ctx.getWebSockets().length) { this.alarme = 0; await this.adiar(); return; } await this.ctx.storage.deleteAll(); this.criada = 0; this.chave = ''; this.alvo = null; this.jogadores = {}; this.rolagens = []; this.alarme = 0; }

  async fetch() {
    if (!this.criada) return new Response('Mesa não encontrada.', { status: 404 });
    if (this.ctx.getWebSockets().length >= JOGADORES * 2) return new Response('A mesa está cheia.', { status: 403 });
    const [la, ca] = Object.values(new WebSocketPair()); this.ctx.acceptWebSocket(ca); await this.adiar();
    return new Response(null, { status: 101, webSocket: la, headers: { 'Sec-WebSocket-Protocol': 'astralis' } });
  }
  mandar(ws, o) { try { ws.send(JSON.stringify(o)); } catch { /* já saiu */ } }
  todos(faz) { for (const w of this.ctx.getWebSockets()) { const d = w.deserializeAttachment(); if (d && w.readyState === 1) this.mandar(w, faz(d)); } }
  de(id) { return this.ctx.getWebSockets().find(w => w.readyState === 1 && (w.deserializeAttachment() || {}).id === id); }
  lista(menos) {
    const on = new Set(this.ctx.getWebSockets().filter(w => w !== menos && w.readyState === 1).map(w => (w.deserializeAttachment() || {}).id)), agora = Date.now();
    for (const [k, j] of Object.entries(this.jogadores)) if (!on.has(k) && agora - j.visto > FORA) delete this.jogadores[k];
    return Object.entries(this.jogadores).map(([id, { visto, ...j }]) => ({ id, on: on.has(id), ...j }));
  }
  async webSocketMessage(ws, bruto) {
    // no máximo 20 mensagens por segundo de cada pessoa, com folga de 60
    const r = this.ritmo.get(ws) || { n: 60, t: Date.now() }, agora = Date.now(); r.n = Math.min(60, r.n + (agora - r.t) / 50) - 1; r.t = agora; this.ritmo.set(ws, r);
    if (r.n < 0 || typeof bruto !== 'string' || bruto.length > LONGA) { ws.close(1008, 'Mensagens demais.'); return; }
    let m; try { m = JSON.parse(bruto); } catch { return; } if (!m || typeof m !== 'object') return; const passa = DO_MESTRE.includes(m.t) || DO_JOGADOR.includes(m.t); if (bruto.length > CURTA && !passa) { ws.close(1008, 'Mensagem grande demais.'); return; } let d = ws.deserializeAttachment();
    if (m.t === 'entrar') {
      const id = texto(m.id, 40); if (!/^[0-9a-f]{16,40}$/.test(id) || !m.jogador) { ws.close(1008, 'Entrada inválida.'); return; }
      if (!this.jogadores[id] && this.lista().length >= JOGADORES) { ws.close(1013, 'A mesa está cheia.'); return; }
      if (m.mestre && (!this.chave || m.mestre !== this.chave)) { ws.close(4003, 'Código do mestre errado.'); return; } const mestre = !!m.mestre, abre = !!m.abre;
      // o mesmo aparelho entrando de novo derruba a ligação antiga
      for (const w of this.ctx.getWebSockets()) if (w !== ws && (w.deserializeAttachment() || {}).id === id) { w.serializeAttachment(null); w.close(4001, 'Entrou de novo.'); }
      ws.serializeAttachment({ id, ack: 0, mestre, abre }); this.jogadores[id] = { ...jogador(m.jogador), mestre, abre, visto: agora };
      if (!this.alvo && m.alvo) { this.alvo = alvoDe(m.alvo); await this.ctx.storage.put('alvo', this.alvo); }
      await this.ctx.storage.put('jogadores', this.jogadores); const lista = this.lista();
      this.mandar(ws, { t: 'tudo', alvo: this.alvo, jogadores: lista, rolagens: this.rolagens }); this.todos(() => ({ t: "jogadores", jogadores: lista })); return;
    }
    if (!d) return;
    if (m.t === 'jogador' && m.jogador) { this.jogadores[d.id] = { ...jogador(m.jogador), mestre: !!d.mestre, abre: !!d.abre, visto: agora }; await this.ctx.storage.put('jogadores', this.jogadores); const lista = this.lista(); this.todos(() => ({ t: 'jogadores', jogadores: lista })); }
    else if (m.t === 'alvo' && m.muda && typeof m.muda === 'object') {
      this.alvo = juntar(this.alvo || alvoDe({}), m.muda); d.ack = inteiro(m.n, 0, 1e9); ws.serializeAttachment(d); await this.ctx.storage.put('alvo', this.alvo);
      this.todos(x => ({ t: 'alvo', alvo: this.alvo, ack: x.id === d.id ? d.ack : x.ack }));
    }
    else if (m.t === 'rolagem') {
      const x = { k: ++this.conta, de: d.id, nome: d.mestre ? 'Mestre' : (this.jogadores[d.id] || {}).nome || 'Sem nome', titulo: texto(m.titulo, 200), det: texto(m.det, 3000), quando: agora }; if (!x.titulo) return;
      this.rolagens.unshift(x); this.rolagens.length = Math.min(this.rolagens.length, ROLAGENS); await this.ctx.storage.put({ rolagens: this.rolagens.slice(0, ROLAGENS), conta: this.conta }); this.todos(() => ({ t: 'rolagem', rolagem: x }));
    }
    // o mestre fala com um jogador, e o jogador só responde a um mestre: ninguém mais recebe ficha
    else if (passa) {
      const w = this.de(texto(m.para, 40)), x = w && w.deserializeAttachment(); if (!x || !!x.mestre === !!d.mestre || !(d.mestre ? DO_MESTRE : DO_JOGADOR).includes(m.t)) return;
      this.mandar(w, { t: m.t, de: d.id, corpo: m.corpo });
    }
    else if (m.t === 'sair') { delete this.jogadores[d.id]; ws.serializeAttachment(null); await this.ctx.storage.put('jogadores', this.jogadores); const lista = this.lista(ws); this.todos(() => ({ t: 'jogadores', jogadores: lista })); ws.close(1000, 'Saiu.'); }
  }
  async webSocketClose(ws) { try { ws.close(1000); } catch { /* já fechou */ } const d = ws.deserializeAttachment(); if (d && this.jogadores[d.id]) { this.jogadores[d.id].visto = Date.now(); await this.ctx.storage.put('jogadores', this.jogadores); } const lista = this.lista(ws); for (const w of this.ctx.getWebSockets()) if (w !== ws && w.readyState === 1 && w.deserializeAttachment()) this.mandar(w, { t: 'jogadores', jogadores: lista }); }
  async webSocketError(ws) { await this.webSocketClose(ws); }
}

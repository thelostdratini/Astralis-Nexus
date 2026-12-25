// Servidor do Astralis Nexus: mesa online (Sala) e fichas na nuvem (Cofre).
// Não há contas: quem tem o código entra. O código nunca vai no endereço, só no cabeçalho do pedido.
import { Sala } from './sala.js';
import { Cofre } from './cofre.js';
export { Sala, Cofre };

const LETRAS = '23456789ABCDEFGHJKMNPQRSTUVWXYZ'; // sem 0, O, 1, I e L, que se confundem
const TAMANHO = { sala: 8, cofre: 20 }, CHAVE = 12; // a chave do mestre; código da mesa + chave = código do mestre
function novoCodigo(n) {
  let c = ''; while (c.length < n) for (const b of crypto.getRandomValues(new Uint8Array(32))) if (b < 248 && c.length < n) c += LETRAS[b % 31];
  return c;
}
const limpo = (t, n) => { const c = String(t || '').toUpperCase().replace(/[\s-]/g, ''); return c.length === n && [...c].every(l => LETRAS.includes(l)) ? c : null; };
export const erro = (cod, texto) => Response.json({ erro: texto }, { status: cod });

export default {
  async fetch(req, env) {
    const cam = new URL(req.url).pathname, ip = req.headers.get('CF-Connecting-IP') || 'local';
    const pode = async (qual, chave = ip) => !env[qual] || (await env[qual].limit({ key: chave })).success, calma = () => erro(429, 'Muitos pedidos seguidos. Espere um minuto e tente de novo.');
    try {
      if (cam === '/' && req.method === 'GET') return new Response('Servidor do Astralis Nexus no ar.', { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
      if ((cam === '/sala' || cam === '/cofre') && req.method === 'POST') {
        if (!await pode('CRIAR')) return calma(); const tipo = cam.slice(1), dono = tipo === 'sala' ? env.SALAS : env.COFRES;
        for (let i = 0; i < 5; i++) { const codigo = novoCodigo(TAMANHO[tipo]), mestre = tipo === 'sala' ? novoCodigo(CHAVE) : undefined; if (await dono.get(dono.idFromName(codigo)).criar(mestre)) return Response.json({ codigo, mestre }); }
        return erro(500, 'Não consegui criar o código. Tente de novo.');
      }
      if (cam === '/sala' && req.headers.get('Upgrade') === 'websocket') {
        if (!await pode('ENTRAR')) return calma(); const [nome, cod] = (req.headers.get('Sec-WebSocket-Protocol') || '').split(',').map(x => x.trim()), c = nome === 'astralis' && limpo(cod, TAMANHO.sala);
        return c ? env.SALAS.get(env.SALAS.idFromName(c)).fetch(req) : erro(404, 'Mesa não encontrada.');
      }
      if (cam === '/cofre' || cam.startsWith('/cofre/')) {
        if (!await pode('USAR')) return calma(); const c = limpo((req.headers.get('Authorization') || '').replace(/^Bearer /, ''), TAMANHO.cofre);
        const r = c ? await env.COFRES.get(env.COFRES.idFromName(c)).fetch(req) : erro(404, 'Código das fichas não encontrado.');
        if (r.status === 404 && r.headers.get('X-Sem-Cofre') !== null || !c) { if (!await pode('ENTRAR', 'errou ' + ip)) return calma(); }
        return r;
      }
      return erro(404, 'Endereço desconhecido.');
    } catch (e) { console.error(e && e.message); return erro(500, 'O servidor falhou. Tente de novo.'); }
  }
};

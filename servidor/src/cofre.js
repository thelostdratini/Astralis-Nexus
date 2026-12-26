// As fichas de uma pessoa, guardadas por código. Cada ficha tem uma versão: só troca quem conhece a última, então um aparelho nunca apaga o que o outro fez.
import { DurableObject } from 'cloudflare:workers';
const DIA = 86400000, FICHAS = 200, FICHA = 1500000, IMAGEM = 12 << 20, PEDACO = 1 << 20, IMAGENS = 400 /* por ficha: as 8 dela e uma por item */, TOTAL = 150 << 20;
const erro = (cod, texto, mais) => Response.json({ erro: texto, ...mais }, { status: cod });

export class Cofre extends DurableObject {
  constructor(ctx, env) { super(ctx, env); this.sql = ctx.storage.sql; this.existe = this.sql.exec("SELECT count(*) AS n FROM sqlite_master WHERE name = 'fichas'").one().n > 0; }
  criar() {
    if (this.existe) return false;
    this.sql.exec('CREATE TABLE fichas (id TEXT PRIMARY KEY, versao INTEGER NOT NULL, dados TEXT NOT NULL, sha TEXT NOT NULL, app INTEGER NOT NULL, imagens TEXT NOT NULL, apagada INTEGER NOT NULL DEFAULT 0, quando INTEGER NOT NULL)');
    this.sql.exec('CREATE TABLE pedacos (nome TEXT, n INTEGER, dados BLOB NOT NULL, quando INTEGER NOT NULL, PRIMARY KEY (nome, n))'); return this.existe = true;
  }
  linha(id) { return this.sql.exec('SELECT * FROM fichas WHERE id = ?', id).toArray()[0]; }
  // imagens que nenhuma ficha usa há mais de um dia e fichas apagadas há mais de 30 dias vão embora
  faxina() {
    const agora = Date.now(); this.sql.exec("UPDATE fichas SET dados = '', imagens = '[]' WHERE apagada = 1 AND quando < ?", agora - 30 * DIA); const usadas = new Set(this.sql.exec('SELECT imagens FROM fichas').toArray().flatMap(f => JSON.parse(f.imagens)));
    for (const { nome } of this.sql.exec('SELECT DISTINCT nome FROM pedacos WHERE quando < ?', agora - DIA).toArray()) if (!usadas.has(nome)) this.sql.exec('DELETE FROM pedacos WHERE nome = ?', nome);
  }
  async fetch(req) {
    if (!this.existe) return Response.json({ erro: 'Código das fichas não encontrado.' }, { status: 404, headers: { 'X-Sem-Cofre': '1' } });
    const [, , que, qual] = new URL(req.url).pathname.split('/'), m = req.method;
    if (!que) {
      if (m === 'GET') { this.faxina(); return Response.json({ fichas: this.sql.exec('SELECT id, versao, sha, app, apagada FROM fichas').toArray() }); }
      if (m === 'DELETE') { await this.ctx.storage.deleteAll(); this.existe = false; return Response.json({ ok: true }); }
    }
    if (que === 'ficha' && /^[0-9a-f]{32}$/.test(qual || '')) {
      const f = this.linha(qual);
      if (m === 'GET') return f && !f.apagada ? Response.json({ versao: f.versao, dados: f.dados, sha: f.sha, app: f.app }) : erro(404, 'Ficha não encontrada.');
      if (m === 'PUT' || m === 'DELETE') {
        let b; try { b = await req.json(); } catch { return erro(400, 'Pedido inválido.'); } const atual = this.linha(qual), versao = atual ? atual.versao : 0;
        if (b.base !== versao) return erro(409, 'Outro aparelho mudou esta ficha.', { versao });
        if (m === 'DELETE') { if (atual) this.sql.exec('UPDATE fichas SET apagada = 1, versao = ?, quando = ? WHERE id = ?', versao + 1, Date.now(), qual); return Response.json({ versao: versao + 1 }); }
        const imagens = Array.isArray(b.imagens) ? b.imagens.filter(x => typeof x === 'string').slice(0, IMAGENS) : [];
        if (typeof b.dados !== 'string' || !b.dados || !/^[0-9a-f]{64}$/.test(b.sha) || !Number.isInteger(b.app)) return erro(400, 'Ficha inválida.'); if (new TextEncoder().encode(b.dados).length > FICHA) return erro(413, 'Esta ficha é grande demais para a nuvem.');
        if (!atual && this.sql.exec('SELECT count(*) AS n FROM fichas WHERE apagada = 0').one().n >= FICHAS) return erro(413, 'A nuvem já tem fichas demais neste código.');
        this.sql.exec('INSERT OR REPLACE INTO fichas (id, versao, dados, sha, app, imagens, apagada, quando) VALUES (?, ?, ?, ?, ?, ?, 0, ?)', qual, versao + 1, b.dados, b.sha, b.app, JSON.stringify(imagens), Date.now()); return Response.json({ versao: versao + 1 });
      }
    }
    if (que === 'faltam' && m === 'POST') { let l; try { l = await req.json(); } catch { l = null; } if (!Array.isArray(l)) return erro(400, 'Pedido inválido.'); return Response.json({ faltam: l.slice(0, IMAGENS).filter(n => !this.sql.exec('SELECT 1 FROM pedacos WHERE nome = ? LIMIT 1', String(n)).toArray().length) }); }
    if (que === 'imagem' && /^[0-9a-zA-Z_-]{1,64}\.(png|jpg|gif|bmp)$/.test(qual || '')) {
      if (m === 'GET') { const l = this.sql.exec('SELECT dados FROM pedacos WHERE nome = ? ORDER BY n', qual).toArray(); return l.length ? new Response(new Blob(l.map(x => x.dados)), { headers: { 'Content-Type': 'application/octet-stream' } }) : erro(404, 'Imagem não encontrada.'); }
      if (m === 'PUT') {
        if (+req.headers.get('Content-Length') > IMAGEM) return erro(413, 'Imagem grande demais para a nuvem.'); const b = await req.arrayBuffer(); if (!b.byteLength || b.byteLength > IMAGEM) return erro(413, 'Imagem grande demais para a nuvem.');
        if (this.sql.databaseSize + b.byteLength > TOTAL) return erro(413, 'A nuvem encheu. Apague fichas ou imagens que não usa mais.');
        this.ctx.storage.transactionSync(() => { this.sql.exec('DELETE FROM pedacos WHERE nome = ?', qual); for (let i = 0; i * PEDACO < b.byteLength; i++) this.sql.exec('INSERT INTO pedacos VALUES (?, ?, ?, ?)', qual, i, b.slice(i * PEDACO, (i + 1) * PEDACO), Date.now()); }); return Response.json({ ok: true });
      }
    }
    return erro(404, 'Endereço desconhecido.');
  }
}

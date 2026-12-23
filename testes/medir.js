// mede a fluidez das telas: cada cena devolve os quadros por segundo e o pior quadro
const doisQuadros = () => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(r))));
const dorme = ms => new Promise(r => setTimeout(r, ms));
async function filmar(faz) {
  const q = []; let vai = true, a = performance.now(); const f = t => { const n = performance.now(); q.push(n - a); a = n; if (vai) requestAnimationFrame(f); }; requestAnimationFrame(f);
  await faz(); vai = false; await doisQuadros(); q.shift(); q.sort((x, y) => x - y); const s = q.reduce((x, y) => x + y, 0); return { fps: Math.round(1000 * q.length / s), p95: Math.round(q[Math.floor(q.length * .95)]), pior: Math.round(q[q.length - 1]), perdidos: q.filter(x => x > 34).length };
}
async function abas() { const r = {}; for (const p of ['Ficha', 'Personagem', 'Combate', 'Habilidades', 'Memosprite', 'Set', 'Nível e XP', 'Regras', 'Ficha', 'Set', 'Combate']) { const t = performance.now(); ir(p); const s = performance.now() - t; await doisQuadros(); r[p] = Math.round(s) + '/' + Math.round(performance.now() - t); await dorme(150); } return r; }
const CENAS = {
  async preparar() {
    if (V.escolhas.classe !== 'Recordação') await api('escolher', { campo: 'classe', valor: 'Recordação' });
    if (!V.imagens.retrato || !V.imagens.memo || V.campos.titulo !== 'medida') {
      const c = document.createElement('canvas'); c.width = 1600; c.height = 1200; const g = c.getContext('2d'); for (let i = 0; i < 9000; i++) { g.fillStyle = `hsl(${i * 7 % 360} 60% ${30 + i % 40}%)`; g.beginPath(); g.arc(i * 379 % 1600, i * 787 % 1200, 6 + i % 40, 0, 7); g.fill(); }
      const d = c.toDataURL('image/jpeg', .92).split(',')[1]; for (const campo of ['retrato', 'arma', 'memo']) await api('guardarImagem', { campo, dados: d });
      await api('escrever', { campo: 'titulo', texto: 'medida', fim: true }); }
    await api('escrever', { campo: 'bonusPrecisao', texto: '95', fim: true }); await api('escolher', { campo: 'alvoElemento', valor: V.opcoes.alvoElemento.find(x => x !== 'Nenhum' && x !== V.cab.elemento) }); await api('todos', { v: 5 }); await dorme(900); return JSON.stringify(V).length + ' letras por resposta';
  },
  abas, abasDeNovo: abas,
  async ataque() { ir('Combate'); await dorme(300); return filmar(async () => { atacar(); await dorme(200); while (concluir) await dorme(30); await dorme(300); }); },
  async vida() { ir('Ficha'); await dorme(300); return filmar(async () => { for (const n of [-60, 40, -50, 60]) { api('ajuste', { alvo: 'vida', n }); await dorme(700); } }); },
  async digitar() { ir('Ficha'); await dorme(300); const e = document.querySelector('[aria-label="Força"]'), r = []; e.focus(); for (const v of ['1', '12', '1', '15', '2', '20']) { const t = performance.now(); e.value = v; e.dispatchEvent(new Event('input')); await fila; await doisQuadros(); r.push(Math.round(performance.now() - t)); await dorme(60); } e.blur(); await fila; return r.join(); },
  async digitarSet() { ir('Set'); await dorme(300); const r = []; for (let i = 0; i < 6; i++) { const t = performance.now(); await agir('artefato', { k: i % 5, que: 'principal', v: V.set.pecas[i % 5].principais[i % V.set.pecas[i % 5].principais.length] }); await agir('artefato', { k: i % 5, que: 'secundario', i: 0, v: V.set.pecas[i % 5].secundarios[0].opcoes[i] }); await doisQuadros(); r.push(Math.round(performance.now() - t)); await dorme(60); } return r.join(); },
  async menu() { return filmar(async () => { for (let i = 0; i < 4; i++) { gaveta(i % 2 === 0); await dorme(350); } }); },
  async rolar() { ir('Ficha'); await dorme(300); const c = $('corpo'); return filmar(async () => { for (let i = 0; i < 90; i++) { c.scrollTop = (c.scrollHeight - c.clientHeight) * (1 - Math.cos(i / 90 * 6.28)) / 2; await new Promise(requestAnimationFrame); } }); },
  async janela() { ir('Set'); await dorme(300); return filmar(async () => { for (let i = 0; i < 40; i++) { document.body.style.width = innerWidth - i + 'px'; dispatchEvent(new Event('resize')); await dorme(16); } document.body.style.width = ''; dispatchEvent(new Event('resize')); }); },
};

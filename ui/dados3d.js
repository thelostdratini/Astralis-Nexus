// Dados 3D desenhados numa tela comum: o corpo vem pronto do núcleo em Rust, aqui ele só gira, voa e quica.
'use strict';
const Dados = (() => {
  let corpos = null; const tipo = n => n <= 4 ? 4 : n <= 6 ? 6 : n <= 8 ? 8 : n <= 10 ? 10 : n <= 12 ? 12 : n <= 20 ? 20 : 10;
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], luz = (() => { const l = [-.45, .8, 1], t = Math.hypot(...l); return l.map(x => x / t); })();
  const rgb = h => [1, 3, 5].map(i => parseInt(h.substr(i, 2), 16)), clarear = (c, k) => c.map(x => x + (255 - x) * k);
  const css = (c, l) => 'rgb(' + c.map((x, i) => Math.min(255, Math.round(x * l[i]))).join() + ')';
  function giro(eixo, graus) { const t = Math.hypot(...eixo), [x, y, z] = eixo.map(v => v / t), a = graus * Math.PI / 180, c = Math.cos(a), s = Math.sin(a), k = 1 - c; return [[c + x * x * k, x * y * k - z * s, x * z * k + y * s], [y * x * k + z * s, c + y * y * k, y * z * k - x * s], [z * x * k - y * s, z * y * k + x * s, c + z * z * k]]; }
  const vezes = (m, v) => [dot(m[0], v), dot(m[1], v), dot(m[2], v)], junta = (a, b) => a.map(l => [0, 1, 2].map(j => l[0] * b[0][j] + l[1] * b[1][j] + l[2] * b[2][j]));
  // quadros: [instante, valor, jeito]; 1 = desacelera, 2 = acelera
  function valor(q, t) { for (let i = 1; i < q.length; i++) if (t <= q[i][0]) { let k = (t - q[i - 1][0]) / (q[i][0] - q[i - 1][0]); if (q[i][2] === 1) k = 1 - (1 - k) * (1 - k); else if (q[i][2] === 2) k *= k; return q[i - 1][1] + (q[i][1] - q[i - 1][1]) * k; } return q[q.length - 1][1]; }

  // o maior tamanho em que o número cabe na face; medido uma vez só para cada número
  const medidos = new Map(); function tamanho(g, txt, dentro) { const k = txt + '|' + dentro; let t = medidos.get(k); if (!t) { t = dentro * 50; g.font = '700 ' + t + 'px "Segoe UI",Roboto,sans-serif'; const w = g.measureText(txt).width, max = dentro * 70; if (w > max) t *= max / w; medidos.set(k, t); } return t; }

  class Dado {
    constructor(p) {
      Object.assign(this, p); this.cs = p.base.split('|').map(rgb); this.fs = corpos[tipo(p.faces)]; this.f = p.faces > 20 ? 0 : (p.valor - 1) % this.fs.length; this.aceso = false;
      this.el = document.createElement('div'); this.el.className = 'dado'; this.el.setAttribute('role', 'img'); this.el.setAttribute('aria-label', 'd' + p.faces + ': ' + p.final); this.som = document.createElement('u'); this.cv = document.createElement('canvas'); this.el.append(this.som, this.cv);
      const r = this.fs[this.f], muitas = this.fs.length >= 10; this.pose = junta(giro([0, 1, 0], muitas ? -8 : -17), junta(giro([1, 0, 0], muitas ? 10 : 20), [r.u, r.cima, r.n]));
      if (this.cs.length > 1) { const c = this.cam = this.fs.map(() => -1), q = [this.f]; c[this.f] = 0; while (q.length) { const i = q.shift(); for (const j of this.fs[i].viz) if (c[j] < 0) { c[j] = c[i] + 1; q.push(j); } } }
    }
    rotulo(i) { return i === this.f ? this.final : this.faces > 20 ? String(i * 10).padStart(2, '0') : String(i % this.faces + 1); }
    // ler o tamanho obriga a tela a se recalcular, então só é lido ao aparecer e quando a janela muda
    medir() { return this.lado = Math.max(1, this.cv.clientWidth || 100); }
    desenhar(m) {
      const lado = this.lado || this.medir(), px = Math.round(lado * Math.min(2, Math.max(1, window.devicePixelRatio || 1))); if (this.cv.width !== px || this.cv.height !== px) this.cv.width = this.cv.height = px; // a tela nasce com 300 x 150: olhar só a largura cortava o dado de 300
      const g = this.g || (this.g = this.cv.getContext('2d')), e = px / 100 * 163.5; g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, px, px); g.lineJoin = 'round'; g.textAlign = 'center'; g.textBaseline = 'middle';
      const P = v => { const k = e / (4.4 - v[2]); return [px / 2 + v[0] * k, px / 2 - v[1] * k]; };
      this.fs.forEach((f, i) => {
        const n = vezes(m, f.n), c = vezes(m, f.c); if (n[0] * -c[0] + n[1] * -c[1] + n[2] * (4.4 - c[2]) <= 0) return;
        const eh = this.aceso && i === this.f, branco = !eh || this.elementar; let cor = this.cs[this.cam ? this.cam[i] % this.cs.length : 0]; if (eh) cor = this.elementar ? clarear(cor, .1) : [243, 210, 122];
        const d = Math.max(0, dot(n, luz)), l = [.49 + .69 * d, .49 + .67 * d, .53 + .61 * d], u = vezes(m, f.u), cm = vezes(m, f.cima), em = (a, b) => P(c.map((x, k) => x + u[k] * a + cm[k] * b)), pc = P(c);
        const alto = em(0, f.raio), baixo = em(0, -f.raio), gr = g.createLinearGradient(alto[0], alto[1], baixo[0], baixo[1]); gr.addColorStop(0, css(clarear(cor, .28), l)); gr.addColorStop(1, css(cor, l));
        g.beginPath(); f.v.forEach((v, k) => { const q = P(vezes(m, v)); k ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1]); }); g.closePath(); g.fillStyle = gr; g.fill(); g.strokeStyle = eh && this.elementar ? css([255, 255, 255], l) : css([236, 214, 160], l); g.lineWidth = (eh && this.elementar ? .1 : .062) * f.raio * e / 4; g.stroke();
        // o número deita junto com a face
        const t = 1 / 40, px1 = em(t, 0), py1 = em(0, -t), txt = this.rotulo(i), tam = tamanho(g, txt, f.dentro); g.setTransform(px1[0] - pc[0], px1[1] - pc[1], py1[0] - pc[0], py1[1] - pc[1], pc[0], pc[1]); g.font = '700 ' + tam + 'px "Segoe UI",Roboto,sans-serif';
        g.fillStyle = branco ? css([255, 255, 255], l) : 'rgb(45,38,60)'; g.fillText(txt, 0, tam * .04); if (this.faces > 8 && (txt === '6' || txt === '9')) g.fillRect(-tam * .28, tam * .42, tam * .56, tam * .07); g.setTransform(1, 0, 0, 1, 0, 0);
      });
    }
    // sobe, gira no ar, cai, quica duas vezes e para; devolve as batidas na mesa
    lancar(ms, atraso) {
      const R = Math.random, f = Math.max(.45, Math.min(1, ms / 1000)), alto = (105 + R() * 35) * Math.max(.6, f), sg = () => R() < .5 ? -1 : 1, ga = sg() * (900 + R() * 360) * f, gb = sg() * (540 + R() * 360) * f;
      this.ea = [1, R() * .7 - .35, R() * .5 - .25]; this.eb = [R() * .5 - .25, 1, R() * .7 - .35]; this.q = { a: [[0, ga], [.62, ga * .16, 0], [.92, 0, 1]], b: [[0, gb], [.62, gb * .16, 0], [.92, 0, 1]], y: [[0, 0], [.31, -alto, 1], [.62, 0, 2], [.72, -alto * .2, 1], [.82, 0, 2], [.87, -alto * .05, 1], [.92, 0, 2]], x: [[0, R() * 69 - 34], [.92, 0, 1]], z: [[0, .8], [.31, 1.3, 1], [.62, 1, 2]], s: [[0, .8], [.31, .45, 1], [.62, 1, 2], [.72, .85, 1], [.82, 1, 2]], o: [[0, .8], [.31, .3, 1], [.62, 1, 2]] };
      this.medir(); this.cv.style.willChange = 'transform'; this.ini = performance.now() + atraso; this.dur = ms - atraso; rolando.add(this); if (rolando.size === 1) requestAnimationFrame(quadro);
      const peso = .75 + R() * .3, tom = this.faces <= 4 ? 1.18 : this.faces <= 8 ? 1.05 : this.faces <= 12 ? .95 : .86; return [[.62, 1], [.82, .42], [.92, .17]].map(b => ({ ms: atraso + this.dur * b[0], forca: b[1] * peso, tom }));
    }
    passo(agora) { const t = Math.max(0, Math.min(1, (agora - this.ini) / this.dur)), q = this.q, z = this.lado / 100, s = valor(q.s, t); this.desenhar(junta(giro(this.eb, valor(q.b, t)), junta(giro(this.ea, valor(q.a, t)), this.pose))); this.cv.style.transform = `translate(${valor(q.x, t) * z}px,${valor(q.y, t) * z}px) scale(${valor(q.z, t)})`; this.som.style.transform = `scale(${s})`; this.som.style.opacity = valor(q.o, t); }
    parar() { rolando.delete(this); this.pronto = true; this.aceso = true; if (this.cor) this.cs = [rgb(this.cor)]; this.cv.style.willChange = this.cv.style.transform = this.som.style.transform = this.som.style.opacity = ''; this.desenhar(this.pose); }
  }
  const rolando = new Set(); function quadro(t) { for (const d of rolando) d.passo(t); if (rolando.size) requestAnimationFrame(quadro); }

  // som: as batidas são sintetizadas no núcleo; aqui só tocam na hora certa
  let ac = null, golpes = [], pedido = null, saida = null;
  function preparar(pegar) { if (pedido) { if (ac && ac.state === 'suspended') ac.resume(); return; } const C = window.AudioContext || window.webkitAudioContext; if (!C) return; try { ac = new C(); } catch (e) { return; } saida = ac.createDynamicsCompressor(); saida.connect(ac.destination); pedido = pegar().then(l => Promise.all(l.map(b => new Promise((ok, ruim) => ac.decodeAudioData(bytes(b).buffer, ok, ruim))))).then(l => golpes = l).catch(() => { }); }
  let tocando = []; function tocar(bat) { if (!ac || !golpes.length) return; for (const b of bat) { const i = Math.max(0, Math.min(8, Math.round((b.tom - .78) / .055) + Math.floor(Math.random() * 3) - 1)), f = ac.createBufferSource(), v = ac.createGain(); f.buffer = golpes[i]; v.gain.value = b.forca * .85; f.connect(v); v.connect(saida); f.start(ac.currentTime + b.ms / 1000); tocando.push(f); f.onended = () => tocando = tocando.filter(x => x !== f); } }
  function calar() { for (const f of tocando) try { f.stop(); } catch (e) { } tocando = []; }
  const bytes = b => { const t = atob(b), n = t.length, r = new Uint8Array(n); for (let i = 0; i < n; i++) r[i] = t.charCodeAt(i); return r; };
  return { Dado, tocar, calar, preparar, bytes, corpos(c) { corpos = c; }, get audio() { return { estado: ac && ac.state, golpes: golpes.length, tocando: tocando.length }; } };
})();

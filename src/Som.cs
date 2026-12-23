using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Media;
namespace Astralis {
public class Batida { public double Ms, Forca, Tom; }
// Som sintetizado de dados numa mesa de madeira: estalo do plástico + ressonância do tampo
public static class Som {
  public const int Taxa = 44100; static readonly List<float[]> golpes = new List<float[]>(); static SoundPlayer tocador;
  static float[] Golpe(double tom, Random r) {
    int n = Taxa * 22 / 100; var s = new double[n]; double lento = 0, antes = 0; double[] fr = { 2150 * tom, 3480 * tom, 5200 * tom, 185, 412 * (.9 + .1 * tom), 790 * (.85 + .15 * tom) }, dec = { .014, .008, .004, .046, .030, .017 }, vol = { .34, .22, .12, .60, .42, .26 };
    for (int i = 0; i < n; i++) { double t = i / (double)Taxa, ruido = r.NextDouble() * 2 - 1, agudo = ruido - antes; antes = ruido; lento += (ruido - lento) * .09; double v = agudo * .42 * Math.Exp(-t / .0022) + lento * 1.5 * Math.Exp(-t / .018); for (int k = 0; k < fr.Length; k++) v += vol[k] * Math.Sin(2 * Math.PI * fr[k] * t) * Math.Exp(-t / dec[k]); s[i] = v * Math.Min(1, t / .0004); }
    int e1 = Taxa * 11 / 1000, e2 = Taxa * 24 / 1000; var f = new float[n]; for (int i = 0; i < n; i++) f[i] = (float)(s[i] + (i >= e1 ? s[i - e1] * .16 : 0) + (i >= e2 ? s[i - e2] * .08 : 0)); return f; }
  public static void Preparar() { lock (golpes) if (golpes.Count == 0) { var q = new Random(7); for (int i = 0; i < 9; i++) golpes.Add(Golpe(.78 + i * .055, q)); } }
  public static byte[] Montar(IEnumerable<Batida> batidas, int ms, Random r) {
    Preparar();
    var mix = new double[(int)(Taxa * (ms + 200L) / 1000)]; foreach (var b in batidas) { int ini = (int)(b.Ms * Taxa / 1000); var g = golpes[Math.Max(0, Math.Min(8, (int)Math.Round((b.Tom - .78) / .055) + r.Next(-1, 2)))]; for (int i = 0; i < g.Length && ini + i < mix.Length; i++) mix[ini + i] += g[i] * b.Forca; }
    using (var m = new MemoryStream()) using (var w = new BinaryWriter(m)) { int n = mix.Length * 2; w.Write("RIFF".ToCharArray()); w.Write(36 + n); w.Write("WAVEfmt ".ToCharArray()); w.Write(16); w.Write((short)1); w.Write((short)1); w.Write(Taxa); w.Write(Taxa * 2); w.Write((short)2); w.Write((short)16); w.Write("data".ToCharArray()); w.Write(n); foreach (var v in mix) w.Write((short)(Math.Tanh(v * .62) * .8 * 32767)); w.Flush(); return m.ToArray(); } }
  public static void Tocar(byte[] wav) { try { Parar(); tocador = new SoundPlayer(new MemoryStream(wav)); tocador.Load(); tocador.Play(); } catch (Exception) { } } // sem placa de som, segue mudo
  public static void Parar() { try { if (tocador != null) { tocador.Stop(); tocador.Dispose(); } } catch (Exception) { } tocador = null; }
}
}

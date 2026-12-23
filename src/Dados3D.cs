using System; using System.Collections.Generic; using System.Globalization; using System.Linq; using System.Windows; using System.Windows.Controls; using System.Windows.Media; using System.Windows.Media.Animation; using System.Windows.Media.Imaging; using System.Windows.Media.Media3D; using System.Windows.Shapes;
namespace Astralis {
// Poliedro convexo: as faces saem dos vértices, cada uma com seu eixo "para cima" para o número ficar em pé
public class Poliedro {
  public class Face { public Point3D[] V; public Vector3D N, U, Cima; public Point3D C; public Point[] Plano; public double Raio, Dentro; public MeshGeometry3D Malha; }
  public List<Face> Faces = new List<Face>(); static readonly Dictionary<int, Poliedro> feitos = new Dictionary<int, Poliedro>();
  public static int Tipo(int lados) { return lados <= 4 ? 4 : lados <= 6 ? 6 : lados <= 8 ? 8 : lados <= 10 ? 10 : lados <= 12 ? 12 : lados <= 20 ? 20 : 10; } // d100 usa o corpo do d10
  public static Poliedro De(int lados) { int t = Tipo(lados); Poliedro p; if (!feitos.TryGetValue(t, out p)) feitos[t] = p = new Poliedro(Vertices(t)); return p; }
  static List<Point3D> Vertices(int t) {
    var r = new List<Point3D>(); double f = (1 + Math.Sqrt(5)) / 2; int[] s = { -1, 1 };
    if (t == 4) { r.Add(new Point3D(1, 1, 1)); r.Add(new Point3D(1, -1, -1)); r.Add(new Point3D(-1, 1, -1)); r.Add(new Point3D(-1, -1, 1)); }
    if (t == 6 || t == 12) foreach (var a in s) foreach (var b in s) foreach (var c in s) r.Add(new Point3D(a, b, c));
    if (t == 8) foreach (var a in s) { r.Add(new Point3D(a, 0, 0)); r.Add(new Point3D(0, a, 0)); r.Add(new Point3D(0, 0, a)); }
    if (t == 10) { double c = (1 - Math.Cos(Math.PI / 5)) / (1 + Math.Cos(Math.PI / 5)); r.Add(new Point3D(0, 0, 1)); r.Add(new Point3D(0, 0, -1)); for (int k = 0; k < 10; k++) r.Add(new Point3D(Math.Cos(k * Math.PI / 5), Math.Sin(k * Math.PI / 5), k % 2 == 0 ? c : -c)); }
    if (t == 12) foreach (var a in s) foreach (var b in s) { r.Add(new Point3D(0, a / f, b * f)); r.Add(new Point3D(a / f, b * f, 0)); r.Add(new Point3D(a * f, 0, b / f)); }
    if (t == 20) foreach (var a in s) foreach (var b in s) { r.Add(new Point3D(0, a, b * f)); r.Add(new Point3D(a, b * f, 0)); r.Add(new Point3D(a * f, 0, b)); }
    double m = r.Max(p => ((Vector3D)p).Length); return r.Select(p => new Point3D(p.X / m, p.Y / m, p.Z / m)).ToList(); }
  Poliedro(List<Point3D> v) {
    for (int i = 0; i < v.Count; i++) for (int j = i + 1; j < v.Count; j++) for (int k = j + 1; k < v.Count; k++) {
      var n = Vector3D.CrossProduct(v[j] - v[i], v[k] - v[i]); if (n.Length < 1e-6) continue; n.Normalize(); double d = Vector3D.DotProduct(n, (Vector3D)v[i]); if (d < 0) { n = -n; d = -d; }
      if (v.Any(p => Vector3D.DotProduct(n, (Vector3D)p) > d + 1e-6) || Faces.Any(f => Vector3D.DotProduct(f.N, n) > 1 - 1e-6)) continue;
      Faces.Add(Nova(v.Where(p => Vector3D.DotProduct(n, (Vector3D)p) > d - 1e-6).ToList(), n)); } }
  static Face Nova(List<Point3D> pts, Vector3D n) {
    var c = new Point3D(pts.Average(p => p.X), pts.Average(p => p.Y), pts.Average(p => p.Z)); var longe = pts.OrderByDescending(p => (p - c).Length).First(); var cima = longe - c; cima.Normalize(); var u = Vector3D.CrossProduct(cima, n);
    bool quadrado = pts.Count == 4 && pts.All(p => Math.Abs((p - c).Length - (longe - c).Length) < 1e-6); if (quadrado) { cima = cima + u; cima.Normalize(); u = Vector3D.CrossProduct(cima, n); }
    var ord = pts.OrderBy(p => Math.Atan2(Vector3D.DotProduct(p - c, cima), Vector3D.DotProduct(p - c, u))).ToArray(); var f = new Face { V = ord, N = n, U = u, Cima = cima, C = c, Raio = pts.Max(p => (p - c).Length) };
    f.Plano = ord.Select(p => new Point(.5 + Vector3D.DotProduct(p - c, u) / (2.1 * f.Raio), .5 - Vector3D.DotProduct(p - c, cima) / (2.1 * f.Raio))).ToArray();
    f.Dentro = Enumerable.Range(0, ord.Length).Min(i => { var a = f.Plano[i]; var b = f.Plano[(i + 1) % ord.Length]; var e = b - a; return Math.Abs(Vector.CrossProduct(e, new Point(.5, .5) - a)) / e.Length; });
    var m = new MeshGeometry3D(); for (int i = 0; i < ord.Length; i++) { m.Positions.Add(ord[i]); m.Normals.Add(n); m.TextureCoordinates.Add(f.Plano[i]); } for (int i = 1; i + 1 < ord.Length; i++) { m.TriangleIndices.Add(0); m.TriangleIndices.Add(i); m.TriangleIndices.Add(i + 1); } m.Freeze(); f.Malha = m; return f; }
}

public class Dado3D : Grid {
  public readonly int Lados; public readonly string Final; public readonly int FaceFinal; readonly Poliedro corpo; readonly List<GeometryModel3D> faces = new List<GeometryModel3D>();
  readonly AxisAngleRotation3D giroA = new AxisAngleRotation3D(new Vector3D(1, 0, 0), 0), giroB = new AxisAngleRotation3D(new Vector3D(0, 1, 0), 0); readonly TranslateTransform voo = new TranslateTransform(); readonly ScaleTransform perto = new ScaleTransform(1, 1), sombraTam = new ScaleTransform(1, 1); readonly Ellipse sombra;
  readonly Viewport3D visor;
  public readonly Transform3DGroup Giro = new Transform3DGroup();
  public double Altura { get { return -voo.Y; } } public double Angulo { get { return giroA.Angle; } }

  public Dado3D(int lados, int valor, string final, string cor) {
    Lados = lados; Final = final; corpo = Poliedro.De(lados); FaceFinal = lados > 20 ? 0 : (valor - 1) % corpo.Faces.Count; Width = 74; Height = 80; System.Windows.Automation.AutomationProperties.SetName(this, "d" + lados + ": " + final);
    var g = new Model3DGroup(); g.Children.Add(new AmbientLight(Color.FromRgb(125, 125, 135))); g.Children.Add(new DirectionalLight(Color.FromRgb(175, 170, 155), new Vector3D(.45, -.8, -1)));
    var solido = new Model3DGroup(); foreach (var f in corpo.Faces) { var m = new GeometryModel3D(f.Malha, null); faces.Add(m); solido.Children.Add(m); }
    // orientação final: a face sorteada de frente, com o número em pé e uma leve inclinação para mostrar o volume
    var r = corpo.Faces[FaceFinal]; var a = new Matrix3D(r.U.X, r.Cima.X, r.N.X, 0, r.U.Y, r.Cima.Y, r.N.Y, 0, r.U.Z, r.Cima.Z, r.N.Z, 0, 0, 0, 0, 1); bool muitas = corpo.Faces.Count >= 10;
    Giro.Children.Add(new MatrixTransform3D(a)); Giro.Children.Add(new RotateTransform3D(new AxisAngleRotation3D(new Vector3D(1, 0, 0), muitas ? 10 : 20))); Giro.Children.Add(new RotateTransform3D(new AxisAngleRotation3D(new Vector3D(0, 1, 0), muitas ? -8 : -17))); Giro.Children.Add(new RotateTransform3D(giroA)); Giro.Children.Add(new RotateTransform3D(giroB)); solido.Transform = Giro; g.Children.Add(solido);
    var v = visor = new Viewport3D { Width = 100, Height = 100, Margin = new Thickness(-13, -12, -13, -8), IsHitTestVisible = false, Camera = new PerspectiveCamera(new Point3D(0, 0, 4.4), new Vector3D(0, 0, -1), new Vector3D(0, 1, 0), 34) }; v.Children.Add(new ModelVisual3D { Content = g });
    v.RenderTransformOrigin = new Point(.5, .5); v.RenderTransform = new TransformGroup { Children = { perto, voo } };
    sombra = new Ellipse { Width = 62, Height = 15, VerticalAlignment = VerticalAlignment.Bottom, HorizontalAlignment = HorizontalAlignment.Center, Fill = new RadialGradientBrush(Color.FromArgb(150, 20, 20, 35), Color.FromArgb(0, 20, 20, 35)), RenderTransformOrigin = new Point(.5, .5), RenderTransform = sombraTam }; Children.Add(sombra); Children.Add(v); Pintar(cor); }

  string Rotulo(int i) { return i == FaceFinal ? Final : Lados > 20 ? (i * 10).ToString("00") : (i % Lados + 1).ToString(); }
  public bool Aceso { get; private set; } public bool Elementar; public string Cores { get; private set; }
  // camadas a partir da face sorteada: com duas cores, faces vizinhas alternam
  int[] Camadas() { var c = Enumerable.Repeat(-1, corpo.Faces.Count).ToArray(); var q = new Queue<int>(); c[FaceFinal] = 0; q.Enqueue(FaceFinal); while (q.Count > 0) { int i = q.Dequeue(); for (int j = 0; j < c.Length; j++) if (c[j] < 0 && corpo.Faces[i].V.Count(a => corpo.Faces[j].V.Any(b => (a - b).Length < 1e-6)) == 2) { c[j] = c[i] + 1; q.Enqueue(j); } } return c; }
  static string Clarear(string h) { var c = (Color)ColorConverter.ConvertFromString(h); Func<byte, byte> f = x => (byte)(x + (255 - x) * .10); return Color.FromRgb(f(c.R), f(c.G), f(c.B)).ToString(); }
  // ao pousar, a face sorteada acende em dourado
  public void Pintar(string cor, bool acender = false) { Aceso = acender; Cores = cor; var cs = cor.Split((char)124); var cam = cs.Length > 1 ? Camadas() : null; for (int i = 0; i < faces.Count; i++) { bool r = acender && i == FaceFinal; var ci = cam == null ? cs[0] : cs[cam[i] % cs.Length]; faces[i].Material = Material(corpo.Faces[i], Poliedro.Tipo(Lados) + ":" + i + (r ? "r" : ""), Rotulo(i), r ? (Elementar ? Clarear(ci) : "#F3D27A") : ci, Lados, r && !Elementar ? new SolidColorBrush(Color.FromRgb(45, 38, 60)) : Brushes.White); } }
  static readonly Dictionary<string, Material> tintas = new Dictionary<string, Material>();
  static Material Material(Poliedro.Face f, string id, string txt, string cor, int lados, Brush tinta) {
    var chave = id + "|" + txt + "|" + cor + "|" + (lados > 8); Material m; if (tintas.TryGetValue(chave, out m)) return m; if (tintas.Count > 400) tintas.Clear();
    const int T = 160; var c = (Color)ColorConverter.ConvertFromString(cor); var claro = Color.FromRgb((byte)(c.R + (255 - c.R) * .28), (byte)(c.G + (255 - c.G) * .28), (byte)(c.B + (255 - c.B) * .28)); var ouro = new SolidColorBrush(Color.FromRgb(236, 214, 160));
    var dv = new DrawingVisual(); using (var d = dv.RenderOpen()) {
      d.DrawRectangle(ouro, null, new Rect(0, 0, T, T)); var g = new StreamGeometry(); using (var x = g.Open()) { x.BeginFigure(P(f.Plano[0], T), true, true); x.PolyLineTo(f.Plano.Skip(1).Select(q => P(q, T)).ToList(), true, true); } d.DrawGeometry(new LinearGradientBrush(claro, c, 90), new Pen(id.EndsWith("r") && tinta == Brushes.White ? Brushes.White : (Brush)ouro, id.EndsWith("r") && tinta == Brushes.White ? 11 : 7) { LineJoin = PenLineJoin.Round }, g);
      double dentro = f.Dentro * T; var ft = new FormattedText(txt, CultureInfo.InvariantCulture, FlowDirection.LeftToRight, new Typeface(new FontFamily("Segoe UI"), FontStyles.Normal, FontWeights.Bold, FontStretches.Normal), dentro * 1.25, tinta); double max = dentro * 1.75; if (ft.Width > max) ft.SetFontSize(dentro * 1.25 * max / ft.Width); if (lados > 8 && (txt == "6" || txt == "9")) ft.SetTextDecorations(TextDecorations.Underline);
      d.DrawText(ft, new Point(T / 2.0 - ft.Width / 2, T / 2.0 - ft.Height / 2)); }
    var b = new RenderTargetBitmap(T, T, 96, 96, PixelFormats.Pbgra32); b.Render(dv); b.Freeze(); var br = new ImageBrush(b) { ViewportUnits = BrushMappingMode.Absolute, TileMode = TileMode.None }; br.Freeze();
    var mg = new MaterialGroup(); mg.Children.Add(new DiffuseMaterial(br)); mg.Children.Add(new SpecularMaterial(new SolidColorBrush(Color.FromArgb(70, 255, 250, 230)), 30)); mg.Freeze(); tintas[chave] = mg; return mg; }
  static Point P(Point p, int t) { return new Point(p.X * t, p.Y * t); }

  static DoubleAnimationUsingKeyFrames Quadros(int ms, int atraso, params object[] q) { var a = new DoubleAnimationUsingKeyFrames { Duration = TimeSpan.FromMilliseconds(ms), FillBehavior = FillBehavior.HoldEnd }; double livre = ms - atraso; for (int i = 0; i < q.Length; i += 3) { var em = KeyTime.FromTimeSpan(TimeSpan.FromMilliseconds(atraso + livre * Convert.ToDouble(q[i]))); var e = (EasingMode?)q[i + 2]; a.KeyFrames.Add(e == null ? (DoubleKeyFrame)new LinearDoubleKeyFrame(Convert.ToDouble(q[i + 1]), em) : new EasingDoubleKeyFrame(Convert.ToDouble(q[i + 1]), em, new QuadraticEase { EasingMode = e.Value })); } return a; }
  // sobe, gira no ar, cai, quica duas vezes e para
  public List<Batida> Lancar(int ms, Random r, int at = 0) {
    object no = null, sai = EasingMode.EaseOut, cai = EasingMode.EaseIn; visor.CacheMode = null; double f = Math.Max(.45, Math.Min(1, ms / 1000.0)), alto = (105 + r.Next(0, 35)) * Math.Max(.6, f), lado = r.Next(-34, 35); double ga = (r.Next(2) == 0 ? 1 : -1) * (900 + r.Next(0, 360)) * f, gb = (r.Next(2) == 0 ? 1 : -1) * (540 + r.Next(0, 360)) * f;
    giroA.Axis = new Vector3D(1, r.NextDouble() * .7 - .35, r.NextDouble() * .5 - .25); giroB.Axis = new Vector3D(r.NextDouble() * .5 - .25, 1, r.NextDouble() * .7 - .35);
    giroA.BeginAnimation(AxisAngleRotation3D.AngleProperty, Quadros(ms, at, 0, ga, no, .62, ga * .16, no, .92, 0, sai)); giroB.BeginAnimation(AxisAngleRotation3D.AngleProperty, Quadros(ms, at, 0, gb, no, .62, gb * .16, no, .92, 0, sai));
    voo.BeginAnimation(TranslateTransform.YProperty, Quadros(ms, at, 0, 0, no, .31, -alto, sai, .62, 0, cai, .72, -alto * .2, sai, .82, 0, cai, .87, -alto * .05, sai, .92, 0, cai)); voo.BeginAnimation(TranslateTransform.XProperty, Quadros(ms, at, 0, lado, no, .92, 0, sai));
    foreach (var p in new[] { ScaleTransform.ScaleXProperty, ScaleTransform.ScaleYProperty }) { perto.BeginAnimation(p, Quadros(ms, at, 0, .8, no, .31, 1.3, sai, .62, 1, cai, .92, 1, no)); sombraTam.BeginAnimation(p, Quadros(ms, at, 0, .8, no, .31, .45, sai, .62, 1, cai, .72, .85, sai, .82, 1, cai)); }
    sombra.BeginAnimation(OpacityProperty, Quadros(ms, at, 0, .8, no, .31, .3, sai, .62, 1, cai));
    // instantes em que toca a mesa, cada quique mais fraco
    double peso = .75 + r.NextDouble() * .3, tom = Lados <= 4 ? 1.18 : Lados <= 8 ? 1.05 : Lados <= 12 ? .95 : .86; return new[] { new[] { .62, 1 }, new[] { .82, .42 }, new[] { .92, .17 } }.Select(q => new Batida { Ms = at + (ms - at) * q[0], Forca = q[1] * peso, Tom = tom }).ToList(); }
  // dado parado vira uma figura pronta: não é redesenhado em 3D enquanto os outros rolam
  public void Congelar(double escala) { visor.CacheMode = new BitmapCache(Math.Max(1, escala) * 1.25); }
  public void Pousar() { giroA.BeginAnimation(AxisAngleRotation3D.AngleProperty, null); giroB.BeginAnimation(AxisAngleRotation3D.AngleProperty, null); voo.BeginAnimation(TranslateTransform.XProperty, null); voo.BeginAnimation(TranslateTransform.YProperty, null); foreach (var p in new[] { ScaleTransform.ScaleXProperty, ScaleTransform.ScaleYProperty }) { perto.BeginAnimation(p, null); sombraTam.BeginAnimation(p, null); } sombra.BeginAnimation(OpacityProperty, null); }
  // número da face mais voltada para quem olha (usado nos testes)
  public string NumeroDeFrente() { int i = Enumerable.Range(0, corpo.Faces.Count).OrderByDescending(k => { var n = Giro.Value.Transform(corpo.Faces[k].N); return n.Z; }).First(); return Rotulo(i); }
  public double EmPe() { return Giro.Value.Transform(corpo.Faces[FaceFinal].Cima).Y; } public int TotalFaces { get { return corpo.Faces.Count; } }
}
}

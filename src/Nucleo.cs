using System; using System.Collections.Generic; using System.Globalization; using System.IO; using System.IO.Compression; using System.Linq; using System.Text; using System.Text.RegularExpressions; using System.Xml.Linq;
namespace Astralis {
public class Reacao { public string E1, E2, Nome, Dano, Efeito; }
public class Habilidade { public string Classe, Nome, Tipo, Efeito; public int Custo; }
public class NivelXp { public int Nivel { get; set; } public int Xp { get; set; } public int Pontos { get; set; } }

// Regras lidas da aba "Atributo" da planilha
public class Regras {
  public Dictionary<string,string> C = new Dictionary<string,string>();
  public Dictionary<string,int> LinhaArma = new Dictionary<string,int>();
  public List<string> Armas = new List<string>(), Visoes = new List<string>(), Ranks = new List<string>(), Classes = new List<string>(), Elementos = new List<string>();
  public Dictionary<string,double> Escala = new Dictionary<string,double>();
  public Dictionary<string,string> StatusArma = new Dictionary<string,string>();
  public Dictionary<string,double[]> BonusClasse = new Dictionary<string,double[]>();
  public List<Reacao> Reacoes = new List<Reacao>(); public List<Habilidade> Habilidades = new List<Habilidade>();
  public double VidaNivel, EnergiaNivel;
  string T(string r) { string v; return C.TryGetValue(r, out v) ? v.Trim() : ""; }
  public double N(string r) { double d; return double.TryParse(T(r), NumberStyles.Any, CultureInfo.InvariantCulture, out d) ? d : 0; }
  public static string Elem(string s) { return Regex.Replace(s ?? "", @"[^\p{L}]", ""); }
  public static Regras DeTexto(string tsv) {
    var d = new Dictionary<string,string>();
    foreach (var l in tsv.Split('\n')) { int i = l.IndexOf('\t'); if (i > 0) d[l.Substring(0, i)] = l.Substring(i + 1).TrimEnd('\r'); }
    var r = new Regras { C = d }; r.Montar(); return r; }
  public string ParaTexto() { return string.Join("\n", C.Select(k => k.Key + "\t" + Regex.Replace(k.Value, @"\s*[\r\n\t]+\s*", " "))); }
  void Montar() {
    for (int i = 2; i <= 49; i++) { var a = T("A" + i); if (a != "") { LinhaArma[a] = i; Armas.Add(a); } }
    for (int i = 52; i <= 59; i++) { if (T("D" + i) != "") { Ranks.Add(T("D" + i)); Escala[T("D" + i)] = N("E" + i); } if (T("A" + i) != "") StatusArma[T("A" + i)] = T("B" + i); }
    VidaNivel = N("C61"); EnergiaNivel = N("C62");
    for (int i = 62; i <= 70; i++) if (T("A" + i) != "") Visoes.Add(T("A" + i));
    for (int i = 76; T("A" + i) != "" && T("B" + i) != ""; i++) { var x = new Reacao { E1 = Elem(T("A" + i)), E2 = Elem(T("B" + i)), Nome = T("C" + i), Dano = T("D" + i), Efeito = T("E" + i) }; Reacoes.Add(x);
      foreach (var e in new[] { x.E1, x.E2 }) if (!Elementos.Contains(e)) Elementos.Add(e); }
    int h = 125; for (; h < 200 && T("A" + h) != "Classe"; h++) { }
    for (int i = h + 1; T("A" + i) != ""; i++) { Classes.Add(T("A" + i)); BonusClasse[T("A" + i)] = "BCDEFG".Select(c => N(c.ToString() + i)).ToArray(); }
    int k = h + 1; for (; k < 250 && T("B" + k) != "Habilidade"; k++) { }
    for (int i = k + 1; T("A" + i) != ""; i++) Habilidades.Add(new Habilidade { Classe = T("A" + i), Nome = T("B" + i), Tipo = T("C" + i), Custo = (int)N("D" + i), Efeito = T("E" + i) });
    var f = new List<string>();
    if (Armas.Count == 0) f.Add("armas"); if (Ranks.Count == 0) f.Add("ranks"); if (Visoes.Count == 0) f.Add("visões"); if (Reacoes.Count == 0) f.Add("reações"); if (Classes.Count == 0) f.Add("classes"); if (Habilidades.Count == 0) f.Add("habilidades");
    foreach (var a in Armas) if (!StatusArma.ContainsKey(a)) f.Add("o status de dano da arma " + a);
    if (f.Count > 0) throw new InvalidDataException("Não encontrei na aba Atributo: " + string.Join(", ", f) + ".");
  }
  public Reacao Achar(string a, string b) { return Reacoes.FirstOrDefault(r => r.E1 == a && r.E2 == b) ?? Reacoes.FirstOrDefault(r => r.E1 == b && r.E2 == a); }
  public static Regras DePlanilha(string arquivo) {
    using (var fs = new FileStream(arquivo, FileMode.Open, FileAccess.Read, FileShare.ReadWrite)) using (var z = new ZipArchive(fs, ZipArchiveMode.Read)) {
      Func<string, XDocument> ler = n => { var e = z.GetEntry(n); if (e == null) return null; using (var s = e.Open()) return XDocument.Load(s); };
      XNamespace m = "http://schemas.openxmlformats.org/spreadsheetml/2006/main", rr = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
      var wb = ler("xl/workbook.xml"); if (wb == null) throw new InvalidDataException("Este arquivo não é uma planilha .xlsx.");
      var sh = wb.Descendants(m + "sheet").FirstOrDefault(s => (string)s.Attribute("name") == "Atributo"); if (sh == null) throw new InvalidDataException("A planilha não tem a aba Atributo.");
      var alvo = ler("xl/_rels/workbook.xml.rels").Root.Elements().First(e => (string)e.Attribute("Id") == (string)sh.Attribute(rr + "id")).Attribute("Target").Value;
      var ss = ler("xl/sharedStrings.xml"); var txt = ss == null ? new List<string>() : ss.Root.Elements(m + "si").Select(si => string.Concat(si.Descendants(m + "t").Where(t => t.Parent.Name != m + "rPh").Select(t => t.Value))).ToList();
      var d = new Dictionary<string,string>();
      foreach (var c in ler(alvo.StartsWith("/") ? alvo.Substring(1) : "xl/" + alvo).Descendants(m + "c")) { var t = (string)c.Attribute("t"); if (t == "e") continue; string v = t == "inlineStr" ? string.Concat(c.Descendants(m + "t").Select(x => x.Value)) : (string)c.Element(m + "v"); if (v == null) continue; if (t == "s") v = txt[int.Parse(v)]; d[(string)c.Attribute("r")] = v; }
      var r = new Regras { C = d }; r.Montar(); return r; } }
}

public class Artefato { public int Estrelas, Total = -1; public string Principal = ""; public string[] Secundarios = { "", "", "", "", "" }; public int[] Pontos = new int[5]; }
public class Personagem {
  public string Id = Guid.NewGuid().ToString("N"), Nome = "", Titulo = "", Arma = "", Visao = "", Classe = "", Sexo = "Masculino", Idade = "", Altura = "", Rank = "E", Dados = "1d6", Anotacoes = "", ArmaDescricao = "", StatusDano = "";
  public int[] Atributos = { 5, 5, 5, 5, 5, 5 }; public double[] Set = new double[45]; public double Atri; public int Xp;
  public int VidaPerdida, EnergiaGasta, MemoVidaPerdida; public string MemoNome = "", MemoDados = "2d6"; public bool MemoAtaca = true;
  public string Retrato, ArmaImagem, MemoImagem; public string[] SetImagens = new string[5]; public Artefato[] Artefatos = { new Artefato(), new Artefato(), new Artefato(), new Artefato(), new Artefato() };
  public string AlvoElemento = ""; public double AlvoDesvio, BonusPrecisao, BonusCritico, BonusDano, BonusAtaque, BonusMaestria, BonusDefesa, BonusDesvio, BonusDanoCritico; public int AlvoVida;
}

public class Status {
  public int Nivel; public double Vida, Energia, Ataque, Precisao, Critico, Maestria, Defesa, Desvio, DanoCritico; public string StatusDano;
  public double Base { get { return StatusDano == "Ataque" ? Ataque : StatusDano == "Maestria Elemental" ? Maestria : StatusDano == "Maestria Elemental e Ataque" ? Ataque + Maestria : 0; } }
  public int VidaMax { get { return Calc.Arred(Vida); } } public int EnergiaMax { get { return Calc.Arred(Energia); } }
}

public class Rolagem { public string Texto; public int Total; public List<int[]> Dados = new List<int[]>(); public List<string> Termos = new List<string>(); }
public class Golpe { public bool Acertou, Critico, Automatico; public double DadoAcerto, Chance, DadoCritico, ChanceCritico, MultCritico, MultBonus; public Rolagem Dano; public int Fixo, Total; public Reacao Reacao; public Rolagem DanoReacao; public int Soma { get { return Total + (DanoReacao == null ? 0 : DanoReacao.Total); } } }

public static class Calc {
  static readonly Dictionary<string, string> cores = new Dictionary<string, string> { {"Anemo","#2FA187"},{"Cryo","#4BA6CC"},{"Dendro","#5E9A24"},{"Electro","#8E4FCB"},{"Geo","#C27A16"},{"Hydro","#2468C8"},{"Pyro","#D2401F"},{"Quantum","#4A3AA8"},{"Imaginário","#B59A1C"} };
  public static string CorElemento(string e) { string c; return cores.TryGetValue(e, out c) ? c : "#7A4E9E"; }
  // cor do dado da reação: a do elemento escrito no termo ("2d6 Cryo"); sem elemento, as duas da reação
  public static string CorReacao(string termo, Reacao r, IEnumerable<string> elementos) { var e = elementos.FirstOrDefault(x => Regex.IsMatch(termo, @"\b" + Regex.Escape(x) + @"\b", RegexOptions.IgnoreCase)); return e != null ? CorElemento(e) : r.E1 == r.E2 ? CorElemento(r.E1) : CorElemento(r.E1) + "|" + CorElemento(r.E2); }
  public static readonly string[] TiposDano = { "Ataque", "Maestria Elemental", "Maestria Elemental e Ataque" };
  // campo Atributos (O13): vale a escolha do jogador; sem escolha, o da arma
  public static string Tipo(Personagem p, Regras r) { return TiposDano.Contains(p.StatusDano) ? p.StatusDano : r.StatusArma[p.Arma]; }
  public static readonly string[] Atributos = { "Força", "Destreza", "Resistência", "Inteligência", "Espírito", "Vitalidade" };
  public static readonly string[] SetNomes = { "Colar", "Luvas", "Relógio", "Peitoral", "Capa" };
  public static readonly string[] SetStatus = { "Vida", "Ataque", "Defesa", "Energia", "Precisão", "Desvio", "Maestria Elemental", "Crítico", "Dano Crítico" };
  // ---- artefatos: 1 principal + secundários; cada secundário vale base + base x pontos colocados
  public static readonly string[][] SetPrincipais = { new[] { "Vida" }, new[] { "Ataque" }, new[] { "Vida", "Ataque", "Defesa", "Energia", "Precisão", "Desvio", "Maestria Elemental" }, new[] { "Vida", "Ataque", "Defesa", "Energia", "Precisão", "Desvio", "Maestria Elemental" }, new[] { "Ataque", "Maestria Elemental", "Crítico", "Dano Crítico" } };
  // por status: principal 3, 4 e 5 estrelas; secundário 3, 4 e 5 estrelas
  static readonly Dictionary<string, double[]> artValor = new Dictionary<string, double[]> { {"Vida", new[] { 60, 80, 100, 17, 21, 28.0 }}, {"Ataque", new[] { 8, 16.5, 26, 2, 4, 8 }}, {"Defesa", new[] { 8, 16.5, 26, 2, 4, 8 }}, {"Maestria Elemental", new[] { 8, 16.5, 26, 2, 4, 8 }}, {"Energia", new[] { 6, 9, 12, 1.5, 2.5, 3.5 }}, {"Precisão", new[] { .09, .16, .24, .025, .04, .07 }}, {"Desvio", new[] { .09, .12, .22, .025, .035, .065 }}, {"Crítico", new[] { .16, .24, .32, .025, .04, .055 }}, {"Dano Crítico", new[] { .321, .482, .642, .05, .08, .11 }} };
  public static double ValorArtefato(string status, int estrelas, bool principal) { double[] v; return estrelas < 3 || estrelas > 5 || !artValor.TryGetValue(status ?? "", out v) ? 0 : v[estrelas - 3 + (principal ? 0 : 3)]; }
  public static int QtdSecundarios(int estrelas) { return estrelas == 3 ? 2 : estrelas == 4 ? 3 : estrelas == 5 ? 5 : 0; }
  // bônus de uma peça num status; sem estrelas, valem os números digitados na versão antiga
  public static double SetPeca(Personagem p, int peca, int s) { var a = p.Artefatos[peca]; if (a.Estrelas == 0) return p.Set[peca * 9 + s]; var n = SetStatus[s]; return (a.Principal == n ? ValorArtefato(n, a.Estrelas, true) : 0) + Enumerable.Range(0, QtdSecundarios(a.Estrelas)).Where(i => a.Secundarios[i] == n).Sum(i => ValorArtefato(n, a.Estrelas, false) * (1 + a.Pontos[i])); }
  public const int PontosPadrao = 5; public static int PontosLivres(Artefato a) { return a.Total - a.Pontos.Sum(); }
  // mantém a peça dentro das regras: principal permitido, secundários sem repetir e sem o principal, pontos só onde há status
  public static void Arrumar(Personagem p) {
    if (p.Artefatos == null || p.Artefatos.Length != 5) p.Artefatos = Enumerable.Range(0, 5).Select(i => p.Artefatos != null && i < p.Artefatos.Length ? p.Artefatos[i] : new Artefato()).ToArray();
    for (int k = 0; k < 5; k++) { var a = p.Artefatos[k] ?? (p.Artefatos[k] = new Artefato()); if (a.Estrelas < 3 || a.Estrelas > 5) a.Estrelas = 0; if (a.Secundarios == null || a.Secundarios.Length != 5) a.Secundarios = new[] { "", "", "", "", "" }; if (a.Pontos == null || a.Pontos.Length != 5) a.Pontos = new int[5];
      if (!SetPrincipais[k].Contains(a.Principal)) a.Principal = SetPrincipais[k][0]; int q = QtdSecundarios(a.Estrelas);
      for (int i = 0; i < 5; i++) { var n = a.Secundarios[i]; if (!SetStatus.Contains(n) || n == a.Principal || a.Secundarios.Take(i).Contains(n)) a.Secundarios[i] = ""; if (i >= q || a.Secundarios[i] == "" || a.Pontos[i] < 0) a.Pontos[i] = 0; }
      if (a.Total < 0) a.Total = Math.Max(PontosPadrao, a.Pontos.Sum()); } } // peça nova ou salva quando os pontos eram um total só
  public static int Arred(double v) { return (int)Math.Round((decimal)Math.Round(v, 9), MidpointRounding.AwayFromZero); }
  public static int Modificador(int a) { if (a <= 1) return -5; int[] t = { 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 39 }, m = { -4, -3, -2, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9 }; for (int i = 0; i < t.Length; i++) if (a <= t[i]) return m[i]; return 10; }
  // o Atri da arma entra direto na rolagem (1d6 + Atri + conta), e não no Ataque ou na Maestria
  public static string DadosArma(Personagem p) { int a = Arred(p.Atri); return p.Dados + (a == 0 ? "" : " + " + a); }
  // o Memosprite soma o Atri da arma em dobro
  public static string DadosMemo(Personagem p) { int a = Arred(p.Atri) * 2; return p.MemoDados + (a == 0 ? "" : " + " + a); }
  public static Status Status(Personagem p, Regras r, int nivel) {
    int L = r.LinhaArma[p.Arma]; Func<char, double> soma = c => Enumerable.Range(0, 6).Sum(i => p.Atributos[i] * r.N(c.ToString() + (L + i))); Func<char, double> duas = c => Enumerable.Range(0, 2).Sum(i => p.Atributos[i] * r.N(c.ToString() + (L + i)));
    Func<int, double> set = s => Enumerable.Range(0, 5).Sum(k => SetPeca(p, k, s)); var b = r.BonusClasse[p.Classe]; var tipo = Tipo(p, r);
    return new Status { Nivel = nivel, StatusDano = tipo,
      Vida = soma('L') + r.VidaNivel * nivel + set(0) + b[0], Energia = soma('J') + r.EnergiaNivel * nivel + set(3) + b[1],
      Ataque = 5 + nivel + duas('C') + set(1), Precisao = .05 + duas('D') + set(4) + b[2], Critico = .05 + duas('E') + set(7),
      Maestria = 5 + nivel + soma('I') + set(6) + b[3], Defesa = 5 + nivel + soma('G') + set(2) + b[4], Desvio = .05 + soma('F') + set(5), DanoCritico = .5 + set(8) + b[5] }; }
  // bônus temporários, na ordem do quadro Status
  public static double[] Bonus(Personagem p) { return new[] { p.BonusAtaque, p.BonusPrecisao, p.BonusCritico, p.BonusMaestria, p.BonusDefesa, p.BonusDesvio, p.BonusDanoCritico }; }
  public static Status ComBonus(Status s, Personagem p) { return new Status { Nivel = s.Nivel, StatusDano = s.StatusDano, Vida = s.Vida, Energia = s.Energia, Ataque = Math.Max(0, s.Ataque + p.BonusAtaque), Precisao = s.Precisao + p.BonusPrecisao, Critico = s.Critico + p.BonusCritico, Maestria = Math.Max(0, s.Maestria + p.BonusMaestria), Defesa = Math.Max(0, s.Defesa + p.BonusDefesa), Desvio = s.Desvio + p.BonusDesvio, DanoCritico = Math.Max(0, s.DanoCritico + p.BonusDanoCritico) }; }
  public static Status Memosprite(Status s) { return new Status { Nivel = s.Nivel, StatusDano = s.StatusDano, Vida = s.Vida * 3, Ataque = s.Ataque * 2, Precisao = s.Precisao / 2, Critico = s.Critico, Maestria = s.Maestria * 2, Defesa = s.Defesa * 2, Desvio = s.Desvio / 2, DanoCritico = s.DanoCritico }; }
  public static int Nivel(IEnumerable<NivelXp> t, int xp) { return Math.Max(1, t.Where(n => xp >= n.Xp).Select(n => n.Nivel).DefaultIfEmpty(1).Max()); }
  public static int Pontos(IEnumerable<NivelXp> t, int nivel, Personagem p, int iniciais) { return iniciais + t.Where(n => n.Nivel <= nivel).Sum(n => n.Pontos) - p.Atributos.Sum(a => a - 5); }
  public static List<NivelXp> TabelaPadrao() { return Enumerable.Range(1, 20).Select(n => new NivelXp { Nivel = n, Xp = 50 * n * (n - 1), Pontos = n == 1 ? 0 : 3 }).ToList(); }
  public static string Efeito(string t, Status s) {
    t = Regex.Replace(t, @"(\d+)% da (?:sua )?Vida Máxima(?! do alvo)(?: do usuário)?", m => Arred(s.Vida * int.Parse(m.Groups[1].Value) / 100).ToString());
    return Regex.Replace(t, @"(\d+)% da Maestria Elemental do usuário", m => Arred(s.Maestria * int.Parse(m.Groups[1].Value) / 100).ToString()); }
}

public class Dado {
  Random rnd = new Random(); public Func<int, int> Rolar; public Dado() { Rolar = n => rnd.Next(1, n + 1); }
  static readonly Regex D = new Regex(@"(\d+)\s*[dD]\s*(\d+)");
  public static bool Valido(string s) { return Regex.IsMatch(s ?? "", @"^\s*(\d{1,3}\s*[dD]\s*[1-9]\d{0,3}|\d{1,6})(\s*\+\s*(\d{1,3}\s*[dD]\s*[1-9]\d{0,3}|\d{1,6}))*\s*$"); }
  // "2d6 + 3", "2d8 + 75% Maestria", "2d6 + 1d6 Electro por 3 turnos" (a parte por turnos não entra no total)
  public Rolagem Avaliar(string expr, double maestria) {
    int total = 0; var dados = new List<int[]>(); var termos = new List<string>(); var partes = new List<string>(); string extra = "";
    foreach (var p0 in (expr ?? "").Split('+')) { var p = p0.Trim(); if (p == "" || p == "-") continue;
      if (Regex.IsMatch(p, @"por \d+ turno")) { extra += "; mais " + p; continue; }
      var m = D.Match(p); if (m.Success) { int n = Math.Min(999, int.Parse(m.Groups[1].Value)), f = Math.Max(1, int.Parse(m.Groups[2].Value)); var v = Enumerable.Range(0, n).Select(_ => Rolar(f)).ToList(); total += v.Sum(); dados.AddRange(v.Select(x => new[] { f, x })); termos.AddRange(v.Select(x => p)); partes.Add(n + "d" + f + " (" + (n > 12 ? v.Sum().ToString() : string.Join(", ", v)) + ")"); continue; }
      m = Regex.Match(p, @"(\d+)% Maestria"); if (m.Success) { int v = Calc.Arred(maestria * int.Parse(m.Groups[1].Value) / 100); total += v; partes.Add(v + " de Maestria"); continue; }
      int k; if (int.TryParse(p, out k)) { total += k; partes.Add(k.ToString()); } }
    return new Rolagem { Dados = dados, Termos = termos, Total = total, Texto = (partes.Count == 0 ? "sem dano" : string.Join(" + ", partes)) + extra }; }
  double Cem() { return Rolar(1000) / 10.0; }
  public Golpe Atacar(Status s, string dados, double escala, double baseAcerto, double desvio, double bPrec, double bCrit, double bDano, Reacao reacao, bool automatico) {
    var g = new Golpe { Automatico = automatico, Chance = Math.Max(0, Math.Min(1, baseAcerto + s.Precisao + bPrec - desvio)) };
    if (automatico) g.Acertou = true; else { g.DadoAcerto = Cem(); g.Acertou = g.DadoAcerto <= g.Chance * 100 + 1e-9; }
    if (!g.Acertou) return g;
    // segunda rolagem, só quando acerta: é crítico se tirar até a taxa crítica
    g.ChanceCritico = Math.Max(0, Math.Min(1, s.Critico + bCrit)); g.MultCritico = 1 + s.DanoCritico; g.MultBonus = 1 + bDano; g.DadoCritico = Cem(); g.Critico = g.DadoCritico <= g.ChanceCritico * 100 + 1e-9;
    g.Dano = Avaliar(dados, 0); g.Fixo = Calc.Arred(s.Base * escala); g.Total = Calc.Arred((g.Dano.Total + g.Fixo) * (g.Critico ? g.MultCritico : 1) * g.MultBonus);
    if (reacao != null) { g.Reacao = reacao; g.DanoReacao = Avaliar(reacao.Dano, s.Maestria); }
    return g; }
  public string RolarNoTexto(string efeito) { var l = new List<string>(); foreach (Match m in Regex.Matches(efeito, @"\d+d\d+(?: \+ \d+(?!\s*d\d|%))?")) { var r = Avaliar(m.Value, 0); l.Add(m.Value + " = " + r.Total); } return string.Join("   •   ", l); }
}
}

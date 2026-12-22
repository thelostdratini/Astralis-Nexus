using System; using System.Diagnostics; using System.IO; using System.Linq; using System.Net; using System.Reflection; using System.Security.Cryptography; using System.Text; using System.Threading;
namespace Astralis {
// Procura versão nova nas releases do GitHub do projeto, baixa, confere e troca o arquivo do programa. Não envia nenhum dado da ficha.
public class Atualizacao {
  public Version Numero; public string Resumo = "", Novidades = "";
#if LOCAL
  static string Fonte { get { return Environment.GetEnvironmentVariable("ASTRALIS_FONTE"); } } // só na versão de teste
#else
  const string Fonte = "https://github.com/thelostdratini/Astralis-Nexus/releases/latest/download/";
#endif
  public static string Exe { get { return Assembly.GetExecutingAssembly().Location; } }
  static string Antigo { get { return Exe + ".antigo"; } }
  public static Version Atual { get { return Assembly.GetExecutingAssembly().GetName().Version; } }
  public static string Curta(Version v) { return v.Build > 0 ? v.ToString(3) : v.ToString(2); }
  class Rede : WebClient { protected override WebRequest GetWebRequest(Uri u) { var r = base.GetWebRequest(u); r.Timeout = 20000; return r; } }
  static byte[] Baixar(string nome) { ServicePointManager.SecurityProtocol |= (SecurityProtocolType)3072; var u = Fonte + nome; if (u.StartsWith("http")) u += "?t=" + DateTime.UtcNow.Ticks; using (var w = new Rede()) return w.DownloadData(u); }
  static string Sha(byte[] b) { using (var s = SHA256.Create()) return string.Concat(s.ComputeHash(b).Select(x => x.ToString("x2"))); }

  // null quando já é a mais nova
  public static Atualizacao Procurar() {
    var a = new Atualizacao(); foreach (var l in Encoding.UTF8.GetString(Baixar("versao.txt")).Split('\n')) { int i = l.IndexOf('='); if (i < 1) continue; var c = l.Substring(0, i).Trim(); var v = l.Substring(i + 1).Trim(); if (c == "versao") a.Numero = Version.Parse(v); else if (c == "sha256") a.Resumo = v.ToLowerInvariant(); else if (c == "novidades") a.Novidades = v; }
    if (a.Numero == null || a.Resumo.Length != 64) throw new InvalidDataException("O arquivo de versão do GitHub está incompleto."); var n = a.Numero; a.Numero = new Version(n.Major, n.Minor, Math.Max(0, n.Build), Math.Max(0, n.Revision)); return a.Numero > Atual ? a : null; }

  // o Windows deixa renomear um programa aberto, então o antigo sai do lugar e o novo entra; se falhar, volta como estava
  public void Instalar() {
    var b = Baixar("AstralisNexus.exe"); if (b.Length < 1000 || b[0] != 'M' || b[1] != 'Z' || Sha(b) != Resumo) throw new InvalidDataException("O arquivo baixado não confere com o do GitHub. Tente de novo em alguns minutos.");
    var novo = Exe + ".novo"; File.WriteAllBytes(novo, b); if (File.Exists(Antigo)) File.Delete(Antigo); File.Move(Exe, Antigo); try { File.Move(novo, Exe); } catch (Exception) { File.Move(Antigo, Exe); throw; } }
  public static void Reabrir() { Process.Start(new ProcessStartInfo(Exe, string.Join(" ", Environment.GetCommandLineArgs().Skip(1).Select(x => "\"" + x.TrimEnd('\\') + "\""))) { UseShellExecute = false, WorkingDirectory = Path.GetDirectoryName(Exe) }); }
  // apaga a versão anterior, esperando ela terminar de fechar
  public static void Limpar() { for (int i = 0; i < 20 && File.Exists(Antigo); i++) try { File.Delete(Antigo); } catch (Exception) { Thread.Sleep(500); } }
}
}

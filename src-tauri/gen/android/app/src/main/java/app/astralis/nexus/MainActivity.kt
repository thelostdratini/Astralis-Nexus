package app.astralis.nexus

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInfo
import android.content.pm.PackageInstaller
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.util.Base64
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import java.io.File

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge(SystemBarStyle.dark(Color.TRANSPARENT), SystemBarStyle.dark(Color.TRANSPARENT))
    super.onCreate(savedInstanceState)
    // a tela fica fora da barra de status, dos botões do aparelho, do recorte da câmera e do teclado
    ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { v, i ->
      val b = i.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
      v.setPadding(b.left, b.top, b.right, b.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    webView.addJavascriptInterface(Aparelho(this), "Aparelho")
  }
}

/** Abre a janela de compartilhar do Android com o arquivo da ficha. Devolve o erro, ou vazio se deu certo. */
class Aparelho(private val tela: MainActivity) {
  @JavascriptInterface
  fun compartilhar(nome: String, dados: String): String = try {
    val pasta = File(tela.cacheDir, "enviar").apply { deleteRecursively(); mkdirs() }
    val arq = File(pasta, File(nome).name).apply { writeBytes(Base64.decode(dados, Base64.DEFAULT)) }
    val uri = FileProvider.getUriForFile(tela, tela.packageName + ".fileprovider", arq)
    val i = Intent(Intent.ACTION_SEND).setType("application/octet-stream").putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    i.clipData = ClipData.newRawUri(arq.name, uri)
    tela.runOnUiThread { tela.startActivity(Intent.createChooser(i, "Enviar ficha")) }
    ""
  } catch (e: Exception) { e.message ?: "erro desconhecido" }

  /** a pessoa já permitiu que o Astralis instale apps? */
  @JavascriptInterface
  fun podeInstalar(): Boolean = tela.packageManager.canRequestPackageInstalls()

  /** abre a tela do Android onde se permite */
  @JavascriptInterface
  fun pedirPermissao(): String = try {
    val i = Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + tela.packageName))
    tela.runOnUiThread { try { tela.startActivity(i) } catch (_: Exception) { tela.startActivity(Intent(Settings.ACTION_SECURITY_SETTINGS)) } }
    ""
  } catch (e: Exception) { e.message ?: "erro desconhecido" }

  /** Entrega ao Android o app novo, já baixado. O Android só aceita se a assinatura for a mesma. Devolve o erro, ou vazio se começou. */
  @JavascriptInterface
  fun instalar(): String = try {
    Instalacao.situacao = ""
    val arq = File(tela.cacheDir, "atualizar/AstralisNexus.apk"); val pm = tela.packageManager
    val novo = pm.getPackageArchiveInfo(arq.path, 0)
    if (novo == null || novo.packageName != tela.packageName || numero(novo) <= numero(pm.getPackageInfo(tela.packageName, 0))) "O arquivo baixado não é uma versão mais nova. Tente de novo em alguns minutos."
    else {
      val p = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
      p.setAppPackageName(tela.packageName); p.setSize(arq.length())
      // Android 12 em diante: depois de permitido uma vez, atualiza sem perguntar
      if (Build.VERSION.SDK_INT >= 31) p.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
      val ins = pm.packageInstaller; ins.mySessions.forEach { try { ins.abandonSession(it.sessionId) } catch (_: Exception) { } }
      val id = ins.createSession(p)
      ins.openSession(id).use { s ->
        s.openWrite("app", 0, arq.length()).use { o -> arq.inputStream().use { it.copyTo(o, 1 shl 16) }; s.fsync(o) }
        val volta = PendingIntent.getBroadcast(tela, id, Intent(tela, Instalacao::class.java), PendingIntent.FLAG_UPDATE_CURRENT or (if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0))
        s.commit(volta.intentSender)
      }
      ""
    }
  } catch (e: Exception) { e.message ?: "erro desconhecido" }

  /** vazio enquanto instala; se não deu certo, o motivo */
  @JavascriptInterface
  fun situacao(): String = Instalacao.situacao

  @Suppress("DEPRECATION")
  private fun numero(p: PackageInfo): Long = if (Build.VERSION.SDK_INT >= 28) p.longVersionCode else p.versionCode.toLong()
}

/** Respostas do instalador do Android: ou ele quer a confirmação da pessoa, ou deu errado. Quando dá certo, o app é trocado. */
class Instalacao : BroadcastReceiver() {
  @Suppress("DEPRECATION")
  override fun onReceive(c: Context, i: Intent) {
    when (i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
      PackageInstaller.STATUS_PENDING_USER_ACTION -> try {
        (i.getParcelableExtra<Intent>(Intent.EXTRA_INTENT))?.let { c.startActivity(it.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) }
      } catch (e: Exception) { situacao = "O Android não abriu a instalação." }
      PackageInstaller.STATUS_SUCCESS -> { }
      PackageInstaller.STATUS_FAILURE_ABORTED -> situacao = "A instalação foi cancelada."
      PackageInstaller.STATUS_FAILURE_STORAGE -> situacao = "Não há espaço livre no celular."
      else -> situacao = "O Android recusou a instalação. " + (i.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE) ?: "")
    }
  }
  companion object { @Volatile var situacao = "" }
}

/** Já na versão nova: apaga o arquivo baixado e tenta abrir o app de volta (só o Android 9 e anteriores deixam). */
class Atualizado : BroadcastReceiver() {
  override fun onReceive(c: Context, i: Intent) {
    if (i.action != Intent.ACTION_MY_PACKAGE_REPLACED) return
    File(c.cacheDir, "atualizar").deleteRecursively()
    try { c.packageManager.getLaunchIntentForPackage(c.packageName)?.let { c.startActivity(it.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) } } catch (_: Exception) { }
  }
}

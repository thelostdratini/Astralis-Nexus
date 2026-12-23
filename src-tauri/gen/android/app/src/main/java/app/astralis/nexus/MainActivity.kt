package app.astralis.nexus

import android.content.ClipData
import android.content.Intent
import android.graphics.Color
import android.os.Bundle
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
}

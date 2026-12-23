package dev.lumi.translator

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Intent
import android.os.Bundle
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import android.view.WindowInsets
import android.widget.FrameLayout
import android.webkit.JavascriptInterface
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import org.json.JSONObject
import java.io.File
import java.security.KeyStore
import java.util.concurrent.Executors
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

class MainActivity : Activity() {
    companion object {
        init { System.loadLibrary("lumi") }
        private const val ALIAS = "lumi-settings"
        private const val PICK = 42
    }

    private external fun translate(input: String): String?
    private external fun listModels(provider: String, key: String): String?
    private lateinit var web: WebView
    private val worker = Executors.newSingleThreadExecutor()
    private var picking: Pair<Int, String>? = null

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        val frame = FrameLayout(this)
        web = WebView(this)
        frame.addView(web)
        web.settings.apply {
            useWideViewPort = true
            loadWithOverviewMode = false
            javaScriptEnabled = true
            allowFileAccess = false
            allowContentAccess = false
            blockNetworkLoads = true
            cacheMode = android.webkit.WebSettings.LOAD_NO_CACHE
        }
        web.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest) = true
        }
        web.addJavascriptInterface(Bridge(), "ipc")
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            window.setDecorFitsSystemWindows(false)
            // Resize the WebView itself so CSS viewport units exclude bars and the IME.
            frame.setOnApplyWindowInsetsListener { view, insets ->
                val bars = insets.getInsets(WindowInsets.Type.systemBars() or
                    WindowInsets.Type.displayCutout() or WindowInsets.Type.ime())
                view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
                WindowInsets.CONSUMED
            }
        }
        setContentView(frame)
        frame.requestApplyInsets()
        val page = assets.open("index.html").bufferedReader().use { it.readText() }
        web.loadDataWithBaseURL("https://lumi.invalid/", page, "text/html", "UTF-8", null)
    }

    private fun key(): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (store.getKey(ALIAS, null) as? SecretKey)?.let { return it }
        val spec = KeyGenParameterSpec.Builder(ALIAS,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build()
        return KeyGenerator.getInstance("AES", "AndroidKeyStore").apply { init(spec) }.generateKey()
    }

    private fun readSettings(): JSONObject {
        val file = AtomicFile(File(noBackupFilesDir, "settings.dat"))
        val bytes = try {
            file.readFully()
        } catch (e: java.io.FileNotFoundException) {
            if (file.baseFile.exists()) throw e
            return JSONObject()
        }
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, bytes, 0, 12))
        return JSONObject(String(cipher.doFinal(bytes, 12, bytes.size - 12), Charsets.UTF_8))
    }

    private fun publicSettings(data: JSONObject): JSONObject {
        data.put("hasOpenAI", !((data.remove("openai") as? String).isNullOrEmpty()))
        data.put("hasGoogle", !((data.remove("google") as? String).isNullOrEmpty()))
        return data.put("platform", "android")
    }

    private fun saveSettings(patch: JSONObject): JSONObject {
        val data = readSettings()
        for (name in patch.keys()) {
            if (name !in listOf("hasOpenAI", "hasGoogle", "platform")) {
                data.put(name, patch.get(name))
            }
        }
        val file = AtomicFile(File(noBackupFilesDir, "settings.dat"))
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key())
        val bytes = cipher.iv + cipher.doFinal(data.toString().toByteArray())
        val stream = file.startWrite()
        try {
            stream.write(bytes)
            file.finishWrite(stream)
        } catch (e: Exception) {
            file.failWrite(stream)
            throw e
        }
        return publicSettings(data)
    }

    private fun send(id: Int, value: JSONObject) = runOnUiThread {
        if (!isDestroyed) web.evaluateJavascript("window.receive($id,$value)", null)
    }

    private fun error(id: Int, message: String) = send(id, JSONObject().put("error", message))

    inner class Bridge {
        @JavascriptInterface
        fun postMessage(raw: String) {
            val msg = JSONObject(raw)
            val id = msg.getInt("id")
            worker.execute {
                try {
                    when (msg.getString("op")) {
                        "load" -> send(id, publicSettings(readSettings()))
                        "save" -> send(id, saveSettings(msg.getJSONObject("data")))
                        "models" -> {
                            val data = msg.getJSONObject("data")
                            val provider = data.getString("provider")
                            require(provider == "openai" || provider == "google")
                            val credential = if (data.has("key")) data.getString("key")
                                else readSettings().optString(provider)
                            val response = listModels(provider, credential)
                            if (response == null) error(id, "모델 목록을 가져오지 못했습니다.")
                            else send(id, JSONObject(response))
                        }
                        "translate" -> {
                            val data = msg.getJSONObject("data")
                            when (data.getString("engine")) {
                                "gpt" -> data.put("key", readSettings().optString("openai"))
                                "gemini", "gemma" -> data.put("key", readSettings().optString("google"))
                            }
                            val response = translate(data.toString())
                            if (response == null) error(id, "번역을 완료하지 못했습니다.")
                            else send(id, JSONObject(response))
                        }
                        "copy" -> {
                            val clip = ClipData.newPlainText("Lumi", msg.getString("data"))
                            getSystemService(ClipboardManager::class.java).setPrimaryClip(clip)
                            send(id, JSONObject())
                        }
                        "pick" -> runOnUiThread {
                            picking = id to if (msg.getString("data") == "Q8_0") "Q8_0" else "Q4_K_M"
                            try {
                                startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                                    type = "*/*"
                                    addCategory(Intent.CATEGORY_OPENABLE)
                                }, PICK)
                            } catch (_: Exception) {
                                picking = null
                                error(id, "파일 선택기를 열 수 없습니다.")
                            }
                        }
                        else -> error(id, "요청을 확인하세요.")
                    }
                } catch (_: Exception) {
                    error(id, "작업을 완료하지 못했습니다. 저장 공간과 기기 잠금 설정을 확인하세요.")
                }
            }
        }
    }

    @Deprecated("Uses platform document picker without AndroidX")
    override fun onActivityResult(code: Int, result: Int, data: Intent?) {
        super.onActivityResult(code, result, data)
        if (code != PICK) return
        val (id, format) = picking ?: return
        picking = null
        val uri = data?.data
        if (result != RESULT_OK || uri == null) return send(id, JSONObject())
        worker.execute {
            val file = File(filesDir, "Hy-MT3-1.8B-$format.gguf")
            val temp = File(filesDir, "$format.part")
            try {
                require(uri.scheme == "content")
                contentResolver.openInputStream(uri)!!.buffered().use { input ->
                    val magic = ByteArray(4)
                    require(input.read(magic) == 4 && String(magic) == "GGUF")
                    temp.outputStream().use { out ->
                        out.write(magic)
                        input.copyTo(out, 256 * 1024)
                    }
                }
                check(temp.renameTo(file))
                send(id, JSONObject().put("path", file.path))
            } catch (_: Exception) {
                temp.delete()
                error(id, "모델을 가져오지 못했습니다. GGUF 파일과 저장 공간을 확인하세요.")
            }
        }
    }

    override fun onDestroy() {
        worker.shutdown()
        web.destroy()
        super.onDestroy()
    }
}

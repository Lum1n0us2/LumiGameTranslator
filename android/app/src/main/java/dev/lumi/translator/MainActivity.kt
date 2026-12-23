package dev.lumi.translator

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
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
    }

    private external fun translate(input: String): String?
    private external fun localControl(job: Long, cancel: Boolean): String?
    private var localJob = 0L
    private external fun listModels(provider: String, key: String): String?
    private external fun reasoningOptions(model: String): String?
    private lateinit var web: WebView
    private val worker = Executors.newSingleThreadExecutor()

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
        // v0.0.4 imported files already live in the managed directory.
        // Consult the filesystem so deleting a model cannot revive its old path.
        data.remove("Q4_K_M")
        data.remove("Q8_0")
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
                        "reasoning" -> {
                            val response = reasoningOptions(msg.getString("data"))
                            if (response == null) error(id, "추론 단계를 확인하지 못했습니다.")
                            else send(id, JSONObject(response))
                        }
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
                            else {
                                val result = JSONObject(response)
                                if (result.has("job")) localJob = result.getLong("job")
                                send(id, result)
                            }
                        }
                        "localStatus", "localStop" -> {
                            val job = msg.getLong("data")
                            require(job == localJob && job > 0)
                            val response = localControl(job, msg.getString("op") == "localStop")
                            if (response == null) error(id, "번역 상태를 확인하지 못했습니다.")
                            else {
                                val result = JSONObject(response)
                                if (result.optBoolean("finished")) localJob = 0L
                                send(id, result)
                            }
                        }
                        "copy" -> {
                            val clip = ClipData.newPlainText("LumiTrans", msg.getString("data"))
                            getSystemService(ClipboardManager::class.java).setPrimaryClip(clip)
                            send(id, JSONObject())
                        }
                        "downloads" -> send(id, ModelDownloads.handle(
                            applicationContext, msg.getJSONObject("data")
                        ))
                        else -> error(id, "요청을 확인하세요.")
                    }
                } catch (_: Exception) {
                    error(id, "작업을 완료하지 못했습니다. 저장 공간과 기기 잠금 설정을 확인하세요.")
                }
            }
        }
    }

    override fun onDestroy() {
        worker.execute { if (localJob != 0L) localControl(localJob, true) }
        worker.shutdown()
        web.destroy()
        super.onDestroy()
    }
}

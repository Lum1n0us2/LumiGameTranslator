package dev.lumi.translator

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.net.ConnectivityManager
import android.os.Handler
import android.os.Looper
import org.json.JSONObject

internal object ModelDownloads {
    init { System.loadLibrary("lumi") }

    private external fun command(dir: String, action: String, format: String): String?

    fun query(context: Context, action: String = "status", format: String = ""): JSONObject {
        val reply = command(context.filesDir.path, action, format)
        return if (reply != null) JSONObject(reply)
            else JSONObject().put("error", "모델 상태를 확인하지 못했습니다.")
    }

    fun handle(context: Context, data: JSONObject): JSONObject {
        val action = data.getString("action")
        val format = data.optString("format")
        if (action == "start" && !data.optBoolean("allowMetered") &&
            context.getSystemService(ConnectivityManager::class.java).isActiveNetworkMetered) {
            return JSONObject().put("metered", true)
        }
        val result = query(context, action, format)
        if (action == "start" && result.optString("active") == format) {
            try {
                context.startForegroundService(Intent(context, DownloadService::class.java))
            } catch (_: IllegalStateException) {
                query(context, "pause", format)
                return JSONObject().put("error", "앱을 화면에 열고 다시 다운로드하세요.")
            }
        }
        return result
    }
}

// Keep the Rust worker in this process while the user switches apps.
// A process kill leaves the partial file for an explicit resume.
class DownloadService : Service() {
    private val handler = Handler(Looper.getMainLooper())
    private val channel = "model_downloads"
    private val notificationId = 5
    private var current = ""

    override fun onBind(intent: Intent?) = null

    private fun notification(text: String, percent: Int = -1): Notification =
        Notification.Builder(this, channel)
            .setSmallIcon(android.R.drawable.stat_sys_download)
            .setContentTitle("LumiTrans · Hy-MT3 1.8B")
            .setContentText(text)
            .setOnlyAlertOnce(true)
            .setOngoing(true)
            .setProgress(100, percent.coerceAtLeast(0), percent < 0)
            .build()

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val manager = getSystemService(NotificationManager::class.java)
        manager.createNotificationChannel(
            NotificationChannel(channel, "모델 다운로드", NotificationManager.IMPORTANCE_LOW)
        )
        startForeground(notificationId, notification("모델을 준비하고 있습니다."))
        handler.removeCallbacksAndMessages(null)
        handler.post(object : Runnable {
            override fun run() {
                val status = ModelDownloads.query(this@DownloadService)
                if (status.isNull("active")) {
                    stopSelf(startId)
                    return
                }
                current = status.getString("active")
                val item = status.getJSONObject("items").getJSONObject(current)
                val percent = (100L * item.getLong("bytes") / item.getLong("total")).toInt()
                val label = if (item.optString("phase") == "verifying") "파일 검사 중" else "다운로드 중 · $percent%"
                manager.notify(notificationId, notification("$current $label", percent))
                handler.postDelayed(this, 1500)
            }
        })
        return START_NOT_STICKY
    }

    override fun onTimeout(startId: Int, fgsType: Int) {
        ModelDownloads.query(this, "pause", current)
        stopSelf()
    }

    override fun onDestroy() {
        handler.removeCallbacksAndMessages(null)
        super.onDestroy()
    }
}

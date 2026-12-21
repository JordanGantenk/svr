package id.stardew.meshnet

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.roundToInt

/**
 * Foreground Service Android agar koneksi UDP Rust tetap hidup di latar belakang
 * saat pemain membuka Stardew Valley, sekaligus menampilkan notifikasi live
 * (Room ID, Ping, dan jumlah pemain di room).
 */
class MeshnetForegroundService : Service() {
    companion object {
        const val CHANNEL_ID = "stardew_meshnet_bg"
        const val NOTIF_ID = 25100
        const val ACTION_STOP = "id.stardew.meshnet.ACTION_STOP_SERVICE"
    }

    private val running = AtomicBoolean(false)
    private var pollThread: Thread? = null
    private var wakeLock: PowerManager.WakeLock? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            stopMeshnetCleanly()
            return START_NOT_STICKY
        }

        ensureChannel()
        val initialNotif = buildNotification(
            "Stardew Meshnet berjalan",
            "Siaga di latar belakang • Belum masuk room"
        )

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(
                NOTIF_ID,
                initialNotif,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC
            )
        } else {
            startForeground(NOTIF_ID, initialNotif)
        }

        if (running.compareAndSet(false, true)) {
            startStatusPoller()
        }

        return START_STICKY
    }

    private fun ensureChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = NotificationChannel(
                CHANNEL_ID,
                "Status Stardew Meshnet",
                NotificationManager.IMPORTANCE_LOW
            ).apply {
                description = "Menjaga koneksi room Stardew Valley tetap aktif di latar belakang"
                setShowBadge(false)
            }
            val manager = getSystemService(NotificationManager::class.java)
            manager.createNotificationChannel(channel)
        }
    }

    private fun buildNotification(title: String, content: String): Notification {
        val openIntent = Intent(this, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        val piFlags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        } else {
            PendingIntent.FLAG_UPDATE_CURRENT
        }
        val openPending = PendingIntent.getActivity(this, 0, openIntent, piFlags)

        val stopIntent = Intent(this, MeshnetForegroundService::class.java).apply {
            action = ACTION_STOP
        }
        val stopPending = PendingIntent.getService(this, 1, stopIntent, piFlags)

        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(this, CHANNEL_ID)
        } else {
            @Suppress("DEPRECATION")
            Notification.Builder(this)
        }

        @Suppress("DEPRECATION")
        return builder
            .setContentTitle(title)
            .setContentText(content)
            .setSmallIcon(applicationInfo.icon)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setContentIntent(openPending)
            .addAction(
                android.R.drawable.ic_menu_close_clear_cancel,
                "Tutup Room & Keluar",
                stopPending
            )
            .build()
    }

    private fun acquireWakeLockIfNeeded() {
        if (wakeLock?.isHeld == true) return
        try {
            val pm = getSystemService(Context.POWER_SERVICE) as PowerManager
            wakeLock = pm.newWakeLock(
                PowerManager.PARTIAL_WAKE_LOCK,
                "StardewMeshnet::KeepAliveLock"
            ).apply {
                setReferenceCounted(false)
                acquire(6 * 60 * 60 * 1000L) // maksimal 6 jam
            }
        } catch (_: Throwable) {
        }
    }

    private fun releaseWakeLock() {
        try {
            if (wakeLock?.isHeld == true) {
                wakeLock?.release()
            }
        } catch (_: Throwable) {
        } finally {
            wakeLock = null
        }
    }

    private fun startStatusPoller() {
        val manager = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        pollThread = Thread {
            while (running.get()) {
                try {
                    val url = URL("http://127.0.0.1:25100/local/status")
                    val conn = (url.openConnection() as HttpURLConnection).apply {
                        connectTimeout = 1000
                        readTimeout = 1000
                        requestMethod = "GET"
                    }
                    if (conn.responseCode == 200) {
                        val body = conn.inputStream.bufferedReader().use { it.readText() }
                        val json = JSONObject(body)
                        val hasRoom = !json.isNull("room_id")
                        if (hasRoom) {
                            acquireWakeLockIfNeeded()
                            val roomId = json.optInt("room_id", 0)
                            val mode = json.optString("mode", "")
                            val roleLabel = when (mode) {
                                "host" -> "Host"
                                "guest" -> "Guest"
                                else -> "Aktif"
                            }
                            val pingText = if (!json.isNull("ping_ms")) {
                                "${json.optDouble("ping_ms", 0.0).roundToInt()} ms"
                            } else {
                                "Menghitung..."
                            }
                            val players = json.optInt("connected_devices", 1).coerceAtLeast(1)
                            val notif = buildNotification(
                                "Room #$roomId ($roleLabel)",
                                "Ping: $pingText • Pemain: $players orang"
                            )
                            manager.notify(NOTIF_ID, notif)
                        } else {
                            releaseWakeLock()
                            val notif = buildNotification(
                                "Stardew Meshnet berjalan",
                                "Siaga di latar belakang • Belum masuk room"
                            )
                            manager.notify(NOTIF_ID, notif)
                        }
                    }
                    conn.disconnect()
                } catch (_: Throwable) {
                }

                try {
                    Thread.sleep(3000)
                } catch (_: InterruptedException) {
                    break
                }
            }
        }.apply {
            isDaemon = true
            start()
        }
    }

    private fun stopMeshnetCleanly() {
        running.set(false)
        pollThread?.interrupt()
        releaseWakeLock()
        Thread {
            try {
                val url = URL("http://127.0.0.1:25100/local/app/quit")
                val conn = (url.openConnection() as HttpURLConnection).apply {
                    connectTimeout = 600
                    readTimeout = 600
                    requestMethod = "POST"
                    doOutput = true
                }
                conn.outputStream.close()
                conn.responseCode
                conn.disconnect()
            } catch (_: Throwable) {
            }
        }.start()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            stopForeground(STOP_FOREGROUND_REMOVE)
        } else {
            @Suppress("DEPRECATION")
            stopForeground(true)
        }
        stopSelf()
    }

    override fun onDestroy() {
        running.set(false)
        pollThread?.interrupt()
        releaseWakeLock()
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null
}

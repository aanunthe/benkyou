package dev.dioxus.main

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.webkit.WebView
import android.widget.Toast
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import java.io.ByteArrayOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicReference

typealias BuildConfig = org.aanunthe.benkyou.BuildConfig

class MainActivity : WryActivity() {
    override val handleBackNavigation: Boolean = false

    private var activeWebView: WebView? = null
    private val pendingOpenItemId = AtomicInteger(-1)
    private val pendingExportJson = AtomicReference<String?>(null)
    private val pendingImportJson = AtomicReference<String?>(null)
    private val pendingUpdateResult = AtomicReference<String?>(null)
    private val updateCheckInFlight = AtomicBoolean(false)

    private val backCallback = object : OnBackPressedCallback(false) {
        override fun handleOnBackPressed() {
            activeWebView?.evaluateJavascript(
                "window.__benkyouDispatchBack && window.__benkyouDispatchBack();",
                null,
            )
        }
    }

    private val createBackupLauncher = registerForActivityResult(
        ActivityResultContracts.StartActivityForResult(),
    ) { result ->
        val json = pendingExportJson.getAndSet(null)
        val uri = result.data?.data
        if (result.resultCode == Activity.RESULT_OK && uri != null && json != null) {
            try {
                val stream = try {
                    contentResolver.openOutputStream(uri, "wt")
                } catch (_: Exception) {
                    null
                } ?: contentResolver.openOutputStream(uri)
                if (stream != null) {
                    stream.use { out ->
                        out.write(json.toByteArray(Charsets.UTF_8))
                        out.flush()
                    }
                    Toast.makeText(this, "Backup saved.", Toast.LENGTH_SHORT).show()
                } else {
                    Toast.makeText(this, "Could not save backup.", Toast.LENGTH_SHORT).show()
                }
            } catch (_: Exception) {
                Toast.makeText(this, "Could not save backup.", Toast.LENGTH_SHORT).show()
            }
        }
    }

    private val openBackupLauncher = registerForActivityResult(
        ActivityResultContracts.StartActivityForResult(),
    ) { result ->
        val uri = result.data?.data
        if (result.resultCode == Activity.RESULT_OK && uri != null) {
            val worker = Thread {
                try {
                    val maxBytes = 8 * 1024 * 1024
                    val input = contentResolver.openInputStream(uri)
                    if (input == null) {
                        runOnUiThread {
                            Toast.makeText(this, "Could not read backup file.", Toast.LENGTH_SHORT).show()
                        }
                        return@Thread
                    }
                    val bytes = input.use { stream ->
                        val out = ByteArrayOutputStream()
                        val buf = ByteArray(8192)
                        var total = 0
                        while (true) {
                            val n = stream.read(buf)
                            if (n <= 0) break
                            total += n
                            if (total > maxBytes) {
                                runOnUiThread {
                                    Toast.makeText(this, "Backup file is too large.", Toast.LENGTH_SHORT).show()
                                }
                                return@Thread
                            }
                            out.write(buf, 0, n)
                        }
                        out.toByteArray()
                    }
                    pendingImportJson.set(String(bytes, Charsets.UTF_8))
                    notifyNativeActionReady()
                } catch (_: Exception) {
                    runOnUiThread {
                        Toast.makeText(this, "Could not read backup file.", Toast.LENGTH_SHORT).show()
                    }
                }
            }
            worker.isDaemon = true
            worker.start()
        }
    }

    override fun onWebViewCreate(webView: WebView) {
        super.onWebViewCreate(webView)
        activeWebView = webView
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        onBackPressedDispatcher.addCallback(this, backCallback)
        captureWidgetIntent(intent)
        BenkyouReminderScheduler.ensureChannel(this)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        captureWidgetIntent(intent)
    }

    private fun notifyNativeActionReady() {
        runOnUiThread {
            activeWebView?.evaluateJavascript(
                "window.__benkyouDispatchNative && window.__benkyouDispatchNative();",
                null,
            )
        }
    }

    private fun captureWidgetIntent(incoming: Intent?) {
        if (incoming != null && incoming.hasExtra(WordOfTheDayWidgetProvider.EXTRA_OPEN_ITEM_ID)) {
            val id = incoming.getIntExtra(WordOfTheDayWidgetProvider.EXTRA_OPEN_ITEM_ID, -1)
            incoming.removeExtra(WordOfTheDayWidgetProvider.EXTRA_OPEN_ITEM_ID)
            if (id >= 0) {
                pendingOpenItemId.set(id)
                notifyNativeActionReady()
            }
        }
    }

    fun setCanGoBack(enabled: Boolean) {
        runOnUiThread {
            backCallback.isEnabled = enabled
        }
    }

    fun requestNotificationPermissionIfNeeded() {
        if (Build.VERSION.SDK_INT >= 33) {
            val granted = ContextCompat.checkSelfPermission(
                this,
                Manifest.permission.POST_NOTIFICATIONS,
            ) == PackageManager.PERMISSION_GRANTED
            if (!granted) {
                runOnUiThread {
                    ActivityCompat.requestPermissions(
                        this,
                        arrayOf(Manifest.permission.POST_NOTIFICATIONS),
                        4101,
                    )
                }
            }
        }
    }

    fun syncReminders(scheduleJson: String) {
        BenkyouReminderScheduler.syncFromJson(this, scheduleJson)
    }

    fun syncWidgetPool(poolJson: String) {
        WordOfTheDayWidgetProvider.savePoolAndRefresh(this, poolJson)
    }

    fun exportBackupToFiles(filename: String, json: String): Boolean {
        pendingExportJson.set(json)
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "application/json"
            putExtra(Intent.EXTRA_TITLE, filename)
        }
        runOnUiThread {
            try {
                createBackupLauncher.launch(intent)
            } catch (_: Exception) {
                pendingExportJson.set(null)
                Toast.makeText(this, "Could not open Files.", Toast.LENGTH_SHORT).show()
            }
        }
        return true
    }

    fun openBackupFromFiles(): Boolean {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            putExtra(Intent.EXTRA_MIME_TYPES, arrayOf("application/json", "text/plain"))
        }
        runOnUiThread {
            try {
                openBackupLauncher.launch(intent)
            } catch (_: Exception) {
                Toast.makeText(this, "Could not open Files.", Toast.LENGTH_SHORT).show()
            }
        }
        return true
    }

    fun checkForUpdatesAsync(apiUrl: String) {
        if (apiUrl != ALLOWED_UPDATE_API_URL) {
            return
        }
        if (!updateCheckInFlight.compareAndSet(false, true)) {
            return
        }
        pendingUpdateResult.set(null)
        val worker = Thread {
            var result = UPDATE_ERROR_SENTINEL
            var conn: HttpURLConnection? = null
            try {
                conn = (URL(apiUrl).openConnection() as HttpURLConnection).apply {
                    requestMethod = "GET"
                    connectTimeout = 6_000
                    readTimeout = 6_000
                    useCaches = false
                    instanceFollowRedirects = true
                    setRequestProperty("Accept", "application/vnd.github+json")
                    setRequestProperty("User-Agent", "Benkyou")
                    setRequestProperty("X-GitHub-Api-Version", "2022-11-28")
                }
                val code = conn.responseCode
                if (code == HttpURLConnection.HTTP_OK) {
                    val maxBytes = 512 * 1024
                    conn.inputStream.use { stream ->
                        val out = ByteArrayOutputStream()
                        val buf = ByteArray(8192)
                        var total = 0
                        var overflow = false
                        while (true) {
                            val n = stream.read(buf)
                            if (n <= 0) break
                            total += n
                            if (total > maxBytes) {
                                overflow = true
                                break
                            }
                            out.write(buf, 0, n)
                        }
                        if (!overflow) {
                            result = String(out.toByteArray(), Charsets.UTF_8)
                        }
                    }
                }
            } catch (_: Exception) {
                result = UPDATE_ERROR_SENTINEL
            } finally {
                conn?.disconnect()
                pendingUpdateResult.set(result)
                updateCheckInFlight.set(false)
                runOnUiThread {
                    activeWebView?.evaluateJavascript(
                        "window.__benkyouDispatchUpdate && window.__benkyouDispatchUpdate();",
                        null,
                    )
                }
            }
        }
        worker.isDaemon = true
        worker.start()
    }

    fun consumePendingUpdateResult(): String? = pendingUpdateResult.getAndSet(null)

    fun openExternalUrl(url: String): Boolean {
        if (!url.startsWith(ALLOWED_RELEASE_PREFIX)) {
            return false
        }
        val uri = try {
            Uri.parse(url)
        } catch (_: Exception) {
            return false
        }
        runOnUiThread {
            try {
                startActivity(Intent(Intent.ACTION_VIEW, uri))
            } catch (_: Exception) {
                Toast.makeText(this, "Could not open browser.", Toast.LENGTH_SHORT).show()
            }
        }
        return true
    }

    fun consumePendingImportJson(): String? = pendingImportJson.getAndSet(null)

    fun consumePendingOpenItemId(): Int = pendingOpenItemId.getAndSet(-1)

    companion object {
        private const val ALLOWED_UPDATE_API_URL =
            "https://api.github.com/repos/aanunthe/benkyou/releases/latest"
        private const val ALLOWED_RELEASE_PREFIX =
            "https://github.com/aanunthe/benkyou/"
        private const val UPDATE_ERROR_SENTINEL = "__ERROR__"
    }
}

package dev.dioxus.main

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import java.util.concurrent.atomic.AtomicInteger

typealias BuildConfig = org.aanunthe.benkyou.BuildConfig

class MainActivity : WryActivity() {
    private val pendingOpenItemId = AtomicInteger(-1)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        captureWidgetIntent(intent)
        BenkyouReminderScheduler.ensureChannel(this)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        captureWidgetIntent(intent)
    }

    private fun captureWidgetIntent(incoming: Intent?) {
        if (incoming != null && incoming.hasExtra(WordOfTheDayWidgetProvider.EXTRA_OPEN_ITEM_ID)) {
            val id = incoming.getIntExtra(WordOfTheDayWidgetProvider.EXTRA_OPEN_ITEM_ID, -1)
            incoming.removeExtra(WordOfTheDayWidgetProvider.EXTRA_OPEN_ITEM_ID)
            if (id >= 0) {
                pendingOpenItemId.set(id)
            }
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

    fun consumePendingOpenItemId(): Int = pendingOpenItemId.getAndSet(-1)
}

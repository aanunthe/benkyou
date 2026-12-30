package dev.dioxus.main

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import org.aanunthe.benkyou.R
import org.json.JSONObject
import java.util.Calendar

class BenkyouReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        BenkyouReminderScheduler.ensureChannel(context)

        val slotId = intent.getIntExtra(BenkyouReminderScheduler.EXTRA_SLOT_ID, 1)
        var title = intent.getStringExtra(BenkyouReminderScheduler.EXTRA_TITLE)
            ?: "Hey! Quick Japanese check-in"
        var body = intent.getStringExtra(BenkyouReminderScheduler.EXTRA_BODY)
            ?: "Five relaxed minutes keeps your kanji fresh. You've got this!"

        // Rotate casually through the offline message pool by day-of-year and slot id.
        val savedJson = BenkyouReminderScheduler.getSavedJson(context)
        if (!savedJson.isNullOrBlank()) {
            try {
                val messages = JSONObject(savedJson).optJSONArray("messages")
                if (messages != null && messages.length() > 0) {
                    val dayOfYear = Calendar.getInstance().get(Calendar.DAY_OF_YEAR)
                    val idx = (dayOfYear + slotId) % messages.length()
                    val msg = messages.optJSONObject(idx)
                    if (msg != null) {
                        title = msg.optString("title", title)
                        body = msg.optString("body", body)
                    }
                }
            } catch (_: Exception) {
                // Fall back to slot extras.
            }
        }

        val openIntent = Intent(context, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        val tapPi = PendingIntent.getActivity(
            context,
            22000 + (slotId and 0x0FFF),
            openIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val notification = NotificationCompat.Builder(context, BenkyouReminderScheduler.CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_stat_benkyou)
            .setContentTitle(title)
            .setContentText(body)
            .setStyle(NotificationCompat.BigTextStyle().bigText(body))
            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
            .setAutoCancel(true)
            .setContentIntent(tapPi)
            .build()

        val nm = NotificationManagerCompat.from(context)
        if (nm.areNotificationsEnabled()) {
            try {
                nm.notify(23000 + (slotId and 0x0FFF), notification)
            } catch (_: SecurityException) {
                // Permission revoked after scheduling.
            }
        }

        // Re-arm the next weekday occurrence immediately.
        BenkyouReminderScheduler.rescheduleAll(context)
    }
}

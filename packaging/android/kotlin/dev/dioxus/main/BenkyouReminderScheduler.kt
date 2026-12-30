package dev.dioxus.main

import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import org.aanunthe.benkyou.R
import org.json.JSONArray
import org.json.JSONObject
import java.util.Calendar

object BenkyouReminderScheduler {
    const val CHANNEL_ID = "benkyou_practice_reminders"
    const val EXTRA_SLOT_ID = "org.aanunthe.benkyou.extra.SLOT_ID"
    const val EXTRA_TITLE = "org.aanunthe.benkyou.extra.TITLE"
    const val EXTRA_BODY = "org.aanunthe.benkyou.extra.BODY"

    private const val PREFS_NAME = "benkyou_reminders"
    private const val KEY_JSON = "schedule_json"
    private const val KEY_ACTIVE_IDS = "active_request_codes"
    private const val REQUEST_CODE_BASE = 21000
    private const val ALL_WEEKDAYS_MASK = 0x7F

    fun ensureChannel(context: Context) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val manager = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            if (manager.getNotificationChannel(CHANNEL_ID) == null) {
                val channel = NotificationChannel(
                    CHANNEL_ID,
                    context.getString(R.string.reminder_channel_name),
                    NotificationManager.IMPORTANCE_DEFAULT,
                ).apply {
                    description = context.getString(R.string.reminder_channel_desc)
                }
                manager.createNotificationChannel(channel)
            }
        }
    }

    fun getSavedJson(context: Context): String? =
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).getString(KEY_JSON, null)

    fun syncFromJson(context: Context, json: String) {
        ensureChannel(context)
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager

        // Cancel previously scheduled slot alarms before writing new schedule.
        val oldCodes = prefs.getStringSet(KEY_ACTIVE_IDS, emptySet()) ?: emptySet()
        for (rawCode in oldCodes) {
            val code = rawCode.toIntOrNull() ?: continue
            val pi = PendingIntent.getBroadcast(
                context,
                code,
                Intent(context, BenkyouReminderReceiver::class.java),
                PendingIntent.FLAG_NO_CREATE or PendingIntent.FLAG_IMMUTABLE,
            )
            if (pi != null) {
                alarmManager.cancel(pi)
                pi.cancel()
            }
        }

        prefs.edit().putString(KEY_JSON, json).putStringSet(KEY_ACTIVE_IDS, emptySet()).apply()

        val root = try {
            JSONObject(json)
        } catch (_: Exception) {
            return
        }
        if (!root.optBoolean("enabled", false)) {
            return
        }

        val slots = root.optJSONArray("slots") ?: JSONArray()
        val nowMillis = System.currentTimeMillis()
        val newCodes = mutableSetOf<String>()

        for (i in 0 until slots.length()) {
            val slot = slots.optJSONObject(i) ?: continue
            val slotId = slot.optInt("id", i + 1)
            val hour = slot.optInt("hour", 19).coerceIn(0, 23)
            val minute = slot.optInt("minute", 30).coerceIn(0, 59)
            val mask = slot.optInt("weekdays_mask", ALL_WEEKDAYS_MASK) and ALL_WEEKDAYS_MASK
            if (mask == 0) continue

            val triggerAt = computeNextTriggerMillis(hour, minute, mask, nowMillis) ?: continue
            val requestCode = REQUEST_CODE_BASE + (slotId and 0x0FFF)
            val intent = Intent(context, BenkyouReminderReceiver::class.java).apply {
                putExtra(EXTRA_SLOT_ID, slotId)
                putExtra(EXTRA_TITLE, slot.optString("title", "Quick Japanese check-in"))
                putExtra(
                    EXTRA_BODY,
                    slot.optString("body", "Five minutes in Benkyou keeps your kanji fresh. You've got this!"),
                )
            }
            val pi = PendingIntent.getBroadcast(
                context,
                requestCode,
                intent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            try {
                alarmManager.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAt, pi)
                newCodes.add(requestCode.toString())
            } catch (_: SecurityException) {
                // Ignore gracefully if restricted by device policy.
            }
        }

        prefs.edit().putStringSet(KEY_ACTIVE_IDS, newCodes).apply()
    }

    fun rescheduleAll(context: Context) {
        val saved = getSavedJson(context) ?: return
        syncFromJson(context, saved)
    }

    /** Maps Benkyou bitmask (bit 0=Mon .. bit 6=Sun) to the earliest Calendar timestamp > now + 5s. */
    private fun computeNextTriggerMillis(
        hour: Int,
        minute: Int,
        weekdaysMask: Int,
        nowMillis: Long,
    ): Long? {
        var earliest: Long? = null
        val minMillis = nowMillis + 5_000L

        for (dayOffset in 0..7) {
            val cal = Calendar.getInstance().apply {
                timeInMillis = nowMillis
                add(Calendar.DAY_OF_YEAR, dayOffset)
                set(Calendar.HOUR_OF_DAY, hour)
                set(Calendar.MINUTE, minute)
                set(Calendar.SECOND, 0)
                set(Calendar.MILLISECOND, 0)
            }
            val calDay = cal.get(Calendar.DAY_OF_WEEK)
            // Convert Calendar.DAY_OF_WEEK (Sun=1, Mon=2 .. Sat=7) -> Benkyou bit (Mon=0 .. Sun=6)
            val bitIdx = if (calDay == Calendar.SUNDAY) 6 else calDay - 2
            if ((weekdaysMask and (1 shl bitIdx)) == 0) continue

            val candidate = cal.timeInMillis
            if (candidate > minMillis && (earliest == null || candidate < earliest)) {
                earliest = candidate
            }
        }
        return earliest
    }
}

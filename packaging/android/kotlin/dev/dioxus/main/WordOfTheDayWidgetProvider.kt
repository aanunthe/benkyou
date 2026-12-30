package dev.dioxus.main

import android.app.AlarmManager
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.os.Bundle
import android.util.TypedValue
import android.widget.RemoteViews
import org.aanunthe.benkyou.R
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import kotlin.math.min

class WordOfTheDayWidgetProvider : AppWidgetProvider() {
    override fun onReceive(context: Context, intent: Intent) {
        super.onReceive(context, intent)
        when (intent.action) {
            ACTION_NEXT_WORD -> {
                val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
                val nextOffset = prefs.getInt(KEY_MANUAL_OFFSET, 0) + 1
                prefs.edit().putInt(KEY_MANUAL_OFFSET, nextOffset).apply()
                refreshAllWidgets(context)
            }
            ACTION_AUTO_ROTATE -> {
                refreshAllWidgets(context)
                scheduleNextRotation(context)
            }
        }
    }

    override fun onEnabled(context: Context) {
        super.onEnabled(context)
        scheduleNextRotation(context)
    }

    override fun onDisabled(context: Context) {
        super.onDisabled(context)
        cancelRotationAlarm(context)
    }

    override fun onUpdate(
        context: Context,
        appWidgetManager: AppWidgetManager,
        appWidgetIds: IntArray,
    ) {
        for (widgetId in appWidgetIds) {
            updateWidget(context, appWidgetManager, widgetId, null)
        }
        scheduleNextRotation(context)
    }

    override fun onAppWidgetOptionsChanged(
        context: Context,
        appWidgetManager: AppWidgetManager,
        appWidgetId: Int,
        newOptions: Bundle,
    ) {
        super.onAppWidgetOptionsChanged(context, appWidgetManager, appWidgetId, newOptions)
        updateWidget(context, appWidgetManager, appWidgetId, newOptions)
    }

    companion object {
        const val EXTRA_OPEN_ITEM_ID = "org.aanunthe.benkyou.extra.OPEN_ITEM_ID"
        private const val ACTION_NEXT_WORD = "org.aanunthe.benkyou.action.WOTD_NEXT"
        private const val ACTION_AUTO_ROTATE = "org.aanunthe.benkyou.action.WOTD_AUTO_ROTATE"
        private const val POOL_FILENAME = "benkyou_widget_pool.json"
        private const val PREFS_NAME = "benkyou_widget_prefs"
        private const val KEY_MANUAL_OFFSET = "manual_offset"
        private const val ROTATION_INTERVAL_MS = 14_400_000L // 4 hours
        private const val ROTATE_ALARM_REQUEST_CODE = 24001

        private const val FALLBACK_POOL_JSON = """{
            "active_level": "N5",
            "words": [
                {"item_id": -1, "level": "N5", "word": "勉強", "kana": "べんきょう", "romaji": "benkyou", "english": "study"},
                {"item_id": -1, "level": "N5", "word": "学校", "kana": "がっこう", "romaji": "gakkou", "english": "school"},
                {"item_id": -1, "level": "N5", "word": "食べる", "kana": "たべる", "romaji": "taberu", "english": "to eat"},
                {"item_id": -1, "level": "N5", "word": "日本", "kana": "にほん", "romaji": "nihon", "english": "Japan"},
                {"item_id": -1, "level": "N5", "word": "時間", "kana": "じかん", "romaji": "jikan", "english": "time; hour"},
                {"item_id": -1, "level": "N5", "word": "友達", "kana": "ともだち", "romaji": "tomodachi", "english": "friend"},
                {"item_id": -1, "level": "N5", "word": "天気", "kana": "てんき", "romaji": "tenki", "english": "weather"},
                {"item_id": -1, "level": "N5", "word": "毎日", "kana": "まいにち", "romaji": "mainichi", "english": "every day"},
                {"item_id": -1, "level": "N5", "word": "音楽", "kana": "おんがく", "romaji": "ongaku", "english": "music"},
                {"item_id": -1, "level": "N5", "word": "図書館", "kana": "としょかん", "romaji": "toshokan", "english": "library"},
                {"item_id": -1, "level": "N5", "word": "新しい", "kana": "あたらしい", "romaji": "atarashii", "english": "new"},
                {"item_id": -1, "level": "N5", "word": "元気", "kana": "げんき", "romaji": "genki", "english": "energetic; well"}
            ]
        }"""

        fun savePoolAndRefresh(context: Context, poolJson: String) {
            try {
                File(context.filesDir, POOL_FILENAME).writeText(poolJson, Charsets.UTF_8)
            } catch (_: Exception) {
                return
            }
            refreshAllWidgets(context)
            scheduleNextRotation(context)
        }

        fun refreshAllWidgets(context: Context) {
            val manager = AppWidgetManager.getInstance(context)
            val ids = manager.getAppWidgetIds(
                ComponentName(context, WordOfTheDayWidgetProvider::class.java),
            )
            for (id in ids) {
                updateWidget(context, manager, id, null)
            }
        }

        private fun visualUnits(text: String): Float {
            var units = 0f
            var i = 0
            while (i < text.length) {
                val cp = text.codePointAt(i)
                i += Character.charCount(cp)
                units += if (cp >= 0x2E80) 1.0f else 0.56f
            }
            return units.coerceAtLeast(1f)
        }

        private fun updateWidget(
            context: Context,
            manager: AppWidgetManager,
            widgetId: Int,
            optionsOverride: Bundle?,
        ) {
            val entry = currentWord(context)
            val level = entry.optString("level", "N5")
            val word = entry.optString("word", "勉強")
            val kana = entry.optString("kana", "べんきょう")
            val romaji = entry.optString("romaji", "benkyou")
            val english = entry.optString("english", "study")
            val readingLine = "$kana · $romaji"
            val itemId = entry.optInt("item_id", -1)

            val options = optionsOverride ?: manager.getAppWidgetOptions(widgetId)
            val isLandscape =
                context.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE
            val minW = options.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH, 0)
            val maxW = options.getInt(AppWidgetManager.OPTION_APPWIDGET_MAX_WIDTH, 0)
            val minH = options.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_HEIGHT, 0)
            val maxH = options.getInt(AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT, 0)

            val widthDp = if (isLandscape) {
                if (maxW > 0) maxW.toFloat() else 220f
            } else {
                if (minW > 0) minW.toFloat() else 180f
            }
            val heightDp = if (isLandscape) {
                if (minH > 0) minH.toFloat() else 120f
            } else {
                if (maxH > 0) maxH.toFloat() else 140f
            }

            val padDp = (min(widthDp, heightDp) * 0.085f).coerceIn(10f, 24f)
            val padPx = TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP,
                padDp,
                context.resources.displayMetrics,
            ).toInt()
            val innerW = (widthDp - 2f * padDp).coerceAtLeast(80f)
            val innerH = (heightDp - 2f * padDp).coerceAtLeast(56f)
            val fontScale = context.resources.configuration.fontScale.coerceIn(0.85f, 1.4f)

            val headerSp = (min(innerW * 0.055f, innerH * 0.085f) / fontScale).coerceIn(10f, 17f)
            val btnSp = (headerSp * 1.35f).coerceIn(13f, 22f)
            val wordCodePoints = word.codePointCount(0, word.length).coerceAtLeast(1)

            var wordSp = min(
                innerH * 0.36f,
                innerW / (wordCodePoints * 1.08f),
            ).coerceIn(18f, 68f)

            val readingMaxLines = if (innerH >= 130f) 2 else 1
            val readingUnits = visualUnits(readingLine)
            var readingSp = min(
                innerH * 0.145f,
                (innerW * readingMaxLines * 0.96f) / readingUnits,
            ).coerceIn(11f, 26f)

            val meaningMaxLines = when {
                innerH >= 170f -> 3
                innerH >= 90f -> 2
                else -> 1
            }
            val meaningUnits = visualUnits(english)
            var meaningSp = min(
                innerH * 0.155f,
                (innerW * meaningMaxLines * 0.94f) / meaningUnits,
            ).coerceIn(11f, 28f)

            // Account for user fontScale and header height so text fills the tile without clipping.
            val headerEstDp = (btnSp * fontScale * 1.25f).coerceAtLeast(28f)
            val availBodyDp = (innerH - headerEstDp).coerceAtLeast(36f)
            val bodyEstDp = (wordSp * 1.15f + readingSp * 1.22f + meaningSp * 1.25f) * fontScale
            val maxBodyDp = innerH * 0.94f - headerEstDp
            val budgetDp = min(availBodyDp, maxBodyDp).coerceAtLeast(32f)
            if (bodyEstDp > budgetDp) {
                val factor = (budgetDp / bodyEstDp).coerceIn(0.45f, 1.0f)
                wordSp = (wordSp * factor).coerceAtLeast(15f)
                readingSp = (readingSp * factor).coerceAtLeast(10f)
                meaningSp = (meaningSp * factor).coerceAtLeast(10f)
            }

            val views = RemoteViews(context.packageName, R.layout.widget_word_of_day)
            views.setViewPadding(R.id.wotd_root, padPx, padPx, padPx, padPx)
            views.setTextViewText(R.id.wotd_header, "BENKYOU · $level")
            views.setTextViewText(R.id.wotd_word, word)
            views.setTextViewText(R.id.wotd_reading, readingLine)
            views.setTextViewText(R.id.wotd_meaning, english)

            views.setTextViewTextSize(R.id.wotd_header, TypedValue.COMPLEX_UNIT_SP, headerSp)
            views.setTextViewTextSize(R.id.wotd_next_btn, TypedValue.COMPLEX_UNIT_SP, btnSp)
            views.setTextViewTextSize(R.id.wotd_word, TypedValue.COMPLEX_UNIT_SP, wordSp)
            views.setTextViewTextSize(R.id.wotd_reading, TypedValue.COMPLEX_UNIT_SP, readingSp)
            views.setTextViewTextSize(R.id.wotd_meaning, TypedValue.COMPLEX_UNIT_SP, meaningSp)
            views.setInt(R.id.wotd_reading, "setMaxLines", readingMaxLines)
            views.setInt(R.id.wotd_meaning, "setMaxLines", meaningMaxLines)

            val openIntent = Intent(context, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
                if (itemId >= 0) {
                    putExtra(EXTRA_OPEN_ITEM_ID, itemId)
                }
            }
            val openPi = PendingIntent.getActivity(
                context,
                24100 + widgetId,
                openIntent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            views.setOnClickPendingIntent(R.id.wotd_root, openPi)

            val nextIntent = Intent(context, WordOfTheDayWidgetProvider::class.java).apply {
                action = ACTION_NEXT_WORD
            }
            val nextPi = PendingIntent.getBroadcast(
                context,
                24500 + widgetId,
                nextIntent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            views.setOnClickPendingIntent(R.id.wotd_next_btn, nextPi)

            manager.updateAppWidget(widgetId, views)
        }

        private fun currentWord(context: Context): JSONObject {
            val file = File(context.filesDir, POOL_FILENAME)
            val raw = if (file.exists()) {
                try {
                    file.readText(Charsets.UTF_8)
                } catch (_: Exception) {
                    FALLBACK_POOL_JSON
                }
            } else {
                FALLBACK_POOL_JSON
            }

            val words = try {
                val parsed = JSONObject(raw).optJSONArray("words")
                if (parsed != null && parsed.length() > 0) {
                    parsed
                } else {
                    JSONObject(FALLBACK_POOL_JSON).getJSONArray("words")
                }
            } catch (_: Exception) {
                JSONObject(FALLBACK_POOL_JSON).getJSONArray("words")
            }

            val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            val offset = prefs.getInt(KEY_MANUAL_OFFSET, 0).coerceAtLeast(0).toLong()
            val slot = (System.currentTimeMillis().coerceAtLeast(0L) / ROTATION_INTERVAL_MS) + offset
            val idx = (slot % words.length().toLong()).toInt()
            return words.optJSONObject(idx) ?: JSONArray(JSONObject(FALLBACK_POOL_JSON).getJSONArray("words").toString()).getJSONObject(0)
        }

        private fun scheduleNextRotation(context: Context) {
            val manager = AppWidgetManager.getInstance(context)
            val ids = manager.getAppWidgetIds(
                ComponentName(context, WordOfTheDayWidgetProvider::class.java),
            )
            if (ids.isEmpty()) return

            val now = System.currentTimeMillis()
            val nextBoundary = ((now / ROTATION_INTERVAL_MS) + 1L) * ROTATION_INTERVAL_MS + 10_000L
            val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
            val intent = Intent(context, WordOfTheDayWidgetProvider::class.java).apply {
                action = ACTION_AUTO_ROTATE
            }
            val pi = PendingIntent.getBroadcast(
                context,
                ROTATE_ALARM_REQUEST_CODE,
                intent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            try {
                alarmManager.setAndAllowWhileIdle(AlarmManager.RTC, nextBoundary, pi)
            } catch (_: SecurityException) {
                // System will still refresh via updatePeriodMillis.
            }
        }

        private fun cancelRotationAlarm(context: Context) {
            val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
            val pi = PendingIntent.getBroadcast(
                context,
                ROTATE_ALARM_REQUEST_CODE,
                Intent(context, WordOfTheDayWidgetProvider::class.java).apply {
                    action = ACTION_AUTO_ROTATE
                },
                PendingIntent.FLAG_NO_CREATE or PendingIntent.FLAG_IMMUTABLE,
            )
            if (pi != null) {
                alarmManager.cancel(pi)
                pi.cancel()
            }
        }
    }
}

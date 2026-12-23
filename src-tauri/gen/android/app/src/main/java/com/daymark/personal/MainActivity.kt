package com.daymark.personal

import android.graphics.Color
import android.os.Bundle
import android.view.View
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
        )
        super.onCreate(savedInstanceState)

        // The WebView draws behind the system bars. Pad it with the real window
        // insets so content stays clear of the status bar, navigation bar and
        // display cutouts on every Android version.
        val systemBarMask =
            WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
        val content = findViewById<View>(android.R.id.content)
        ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
            val bars = insets.getInsets(systemBarMask)
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom)

            // System bars and cutouts are handled by the padding above. Keep the
            // remaining insets, such as the keyboard, available to the WebView.
            WindowInsetsCompat.Builder(insets)
                .setInsets(systemBarMask, Insets.NONE)
                .build()
        }
        ViewCompat.requestApplyInsets(content)
    }
}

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
        // insets so content stays clear of the status bar, navigation bar, display
        // cutouts and the keyboard on every Android version.
        val insetMask =
            WindowInsetsCompat.Type.systemBars() or
                WindowInsetsCompat.Type.displayCutout() or
                WindowInsetsCompat.Type.ime()
        val content = findViewById<View>(android.R.id.content)
        ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
            val space = insets.getInsets(insetMask)
            view.setPadding(space.left, space.top, space.right, space.bottom)

            WindowInsetsCompat.Builder(insets)
                .setInsets(insetMask, Insets.NONE)
                .build()
        }
        ViewCompat.requestApplyInsets(content)
    }
}

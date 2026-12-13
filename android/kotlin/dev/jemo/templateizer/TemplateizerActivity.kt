package dev.jemo.templateizer

import android.os.Bundle
import dev.rune.RuneActivity

/**
 * Installs the app-private data directory before the Rust app spec runs.
 *
 * Rune starts the Rust app inside `super.onCreate()`, and an Android process has no usable
 * HOME or XDG_DATA_HOME, so the store would fall back to the process working directory.
 * Loading the library first makes this native method callable before that happens.
 */
class TemplateizerActivity : RuneActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        System.loadLibrary("templateizer")
        installDataDir(filesDir.absolutePath)
        super.onCreate(savedInstanceState)
    }

    private external fun installDataDir(path: String)
}

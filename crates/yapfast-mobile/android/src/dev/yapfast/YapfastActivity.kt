package dev.yapfast

import android.os.Bundle
import dev.rune.RuneActivity

/**
 * Rune's activity, after handing Rust what only Java has: the folder the app
 * keeps its data in, and the application's context for audio and calls.
 */
class YapfastActivity : RuneActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        // Loads the library, which Rune would do next; its start then finds
        // the folder set.
        System.loadLibrary(nativeLibraryName())
        initialize(applicationContext, filesDir.absolutePath)
        super.onCreate(savedInstanceState)
    }

    private external fun initialize(context: android.content.Context, files: String)
}

package dev.yapfast

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Bundle
import dev.rune.RuneActivity

/**
 * Rune's activity, after handing Rust what only Java has: the folder the app
 * keeps its data in, and the application's context for audio and calls. It
 * also asks for the permissions Rust says it needs, and hands the answers
 * back.
 */
class YapfastActivity : RuneActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        // Loads the library, which Rune would do next; its start then finds
        // the folder set.
        System.loadLibrary(nativeLibraryName())
        initialize(applicationContext, filesDir.absolutePath)
        current = this
        super.onCreate(savedInstanceState)
    }

    override fun onDestroy() {
        if (current === this) current = null
        super.onDestroy()
    }

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray,
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        permissionResult(requestCode, arrayOf(*permissions), grantResults)
    }

    private external fun initialize(context: Context, files: String)

    /** Rust's `permissionResult`: the answer to a prompt, by its request code. */
    private external fun permissionResult(
        code: Int,
        permissions: Array<String>,
        results: IntArray,
    )

    companion object {
        /** The request code of the microphone's prompt; the notifications' is Rune's. */
        const val MICROPHONE = 7101

        @Volatile
        private var current: YapfastActivity? = null

        /** Whether recording is allowed; Rust calls this from any thread. */
        @JvmStatic
        fun microphoneGranted(): Boolean {
            val activity = current ?: return false
            return activity.checkSelfPermission(Manifest.permission.RECORD_AUDIO) ==
                PackageManager.PERMISSION_GRANTED
        }

        /** Shows the system's prompt; the answer reaches `onRequestPermissionsResult`. */
        @JvmStatic
        fun askMicrophone() {
            val activity = current ?: return
            activity.runOnUiThread {
                activity.requestPermissions(arrayOf(Manifest.permission.RECORD_AUDIO), MICROPHONE)
            }
        }
    }
}

/* A file from a web page, saved in the phone's Downloads. */
package app.homecam.adapters.web

import android.Manifest
import android.app.Activity
import android.content.ContentValues
import android.content.pm.PackageManager
import android.media.MediaScannerConnection
import android.os.Build
import android.os.Environment
import android.os.Handler
import android.provider.MediaStore
import android.widget.Toast
import androidx.annotation.RequiresApi
import app.homecam.R
import java.io.File

/** the request for the permission to save */
private const val SAVE = 5

internal fun saveToDownloads(ctx: Activity, main: Handler, filename: String, mime: String, bytes: ByteArray) {
    val safeName = safeName(ctx, filename)
    if (!maySave(ctx, main)) return
    val ok = runCatching {
        if (Build.VERSION.SDK_INT < 29) saveAsFile(ctx, safeName, bytes) else saveInStore(ctx, safeName, mime, bytes)
    }.getOrDefault(false)
    main.post {
        Toast.makeText(
            ctx,
            if (ok) {
                ctx.getString(R.string.web_video_saved, safeName)
            } else {
                ctx.getString(
                    R.string.web_video_not_saved,
                    safeName
                )
            },
            Toast.LENGTH_SHORT
        ).show()
    }
}

/** Before Android 10, saving where other apps see it needs the person's yes. False: asked now. */
private fun maySave(ctx: Activity, main: Handler): Boolean {
    val write = Manifest.permission.WRITE_EXTERNAL_STORAGE
    if (Build.VERSION.SDK_INT >= 29 || ctx.checkSelfPermission(write) == PackageManager.PERMISSION_GRANTED) return true
    main.post {
        ctx.requestPermissions(arrayOf(write), SAVE)
        Toast.makeText(ctx, ctx.getString(R.string.web_allow_saving), Toast.LENGTH_LONG).show()
    }
    return false
}

@Suppress("DEPRECATION") // the only way before Android 10
private fun saveAsFile(ctx: Activity, name: String, bytes: ByteArray): Boolean {
    val dir = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS).apply { mkdirs() }
    val dot = name.lastIndexOf('.').takeIf { it > 0 } ?: name.length
    // never over another file
    val file = generateSequence(0) { it + 1 }
        .map { File(dir, if (it == 0) name else "${name.take(dot)}-$it${name.drop(dot)}") }
        .first { !it.exists() }
    file.writeBytes(bytes)
    // and the gallery finds it
    MediaScannerConnection.scanFile(ctx, arrayOf(file.path), null, null)
    return true
}

@RequiresApi(29)
private fun saveInStore(ctx: Activity, name: String, mime: String, bytes: ByteArray): Boolean {
    val values = ContentValues().apply {
        put(MediaStore.Downloads.DISPLAY_NAME, name)
        put(MediaStore.Downloads.MIME_TYPE, mime.ifBlank { "application/octet-stream" })
        put(MediaStore.Downloads.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS)
        put(MediaStore.Downloads.IS_PENDING, 1)
    }
    val resolver = ctx.contentResolver
    val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values) ?: return false
    resolver.openOutputStream(uri)?.use { it.write(bytes) } ?: return false
    values.clear()
    values.put(MediaStore.Downloads.IS_PENDING, 0)
    resolver.update(uri, values, null, null)
    return true
}

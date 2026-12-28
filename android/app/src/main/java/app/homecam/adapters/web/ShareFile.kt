/* A file from a web page, handed to another app through Android's share sheet. */
package app.homecam.adapters.web

import android.app.Activity
import android.content.ClipData
import android.content.Intent
import android.os.Handler
import android.widget.Toast
import androidx.core.content.FileProvider
import app.homecam.R
import java.io.File

/** The name without what a file system or another app may not take. */
internal fun safeName(ctx: Activity, filename: String) = filename.replace(Regex("[^A-Za-z0-9._-]"), "_").trimStart('.')
    .ifBlank { ctx.getString(R.string.web_default_download_filename) }

internal class SharedFile(val name: String, val mime: String, val bytes: ByteArray, val title: String)

internal fun shareFile(ctx: Activity, main: Handler, shared: SharedFile) {
    val ok = runCatching {
        val dir = File(ctx.cacheDir, "shared")
        // the last one shared has been read by now
        dir.deleteRecursively()
        dir.mkdirs()
        val file = File(dir, safeName(ctx, shared.name)).apply { writeBytes(shared.bytes) }
        val uri = FileProvider.getUriForFile(ctx, "${ctx.packageName}.files", file)
        val send = Intent(Intent.ACTION_SEND).apply {
            type = shared.mime.ifBlank { "application/octet-stream" }
            putExtra(Intent.EXTRA_STREAM, uri)
            putExtra(Intent.EXTRA_SUBJECT, shared.title)
            clipData = ClipData.newRawUri(shared.title, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        main.post {
            ctx.startActivity(Intent.createChooser(send, shared.title).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        }
    }.isSuccess
    if (!ok) main.post { Toast.makeText(ctx, ctx.getString(R.string.web_share_failed), Toast.LENGTH_SHORT).show() }
}

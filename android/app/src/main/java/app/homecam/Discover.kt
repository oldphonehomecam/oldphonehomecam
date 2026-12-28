package app.homecam

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Handler
import android.os.Looper
import java.net.Inet4Address

/** A home announcing itself on this Wi-Fi (the home computer's mDNS `_homecam._tcp`): its name, page
 *  address and home id. */
data class Found(val name: String, val url: String, val homeId: String)

/** Looks for homes on this Wi-Fi, so the address is typed only when none answers. Calls
 *  [onFound] on the main thread, once per home. */
class Discover(ctx: Context, private val onFound: (Found) -> Unit) {
    private val nsd = ctx.getSystemService(Context.NSD_SERVICE) as NsdManager
    private val main = Handler(Looper.getMainLooper())
    private var listener: NsdManager.DiscoveryListener? = null
    private val seen = mutableSetOf<String>()

    fun start() {
        if (listener != null) return
        val l = object : NsdManager.DiscoveryListener {
            override fun onServiceFound(info: NsdServiceInfo) = resolve(info)

            override fun onServiceLost(info: NsdServiceInfo) {}

            override fun onDiscoveryStarted(type: String) {}

            override fun onDiscoveryStopped(type: String) {}

            override fun onStartDiscoveryFailed(type: String, error: Int) {
                listener = null
            }

            override fun onStopDiscoveryFailed(type: String, error: Int) {}
        }
        listener = l
        runCatching { nsd.discoverServices("_homecam._tcp", NsdManager.PROTOCOL_DNS_SD, l) }.onFailure { listener = null }
    }

    fun stop() {
        listener?.let { runCatching { nsd.stopServiceDiscovery(it) } }
        listener = null
    }

    // resolveService is deprecated from Android 14 but still works there, and is the only way
    // before it; one home at a time is enough
    @Suppress("DEPRECATION")
    private fun resolve(info: NsdServiceInfo) {
        runCatching {
            nsd.resolveService(
                info,
                object : NsdManager.ResolveListener {
                    override fun onResolveFailed(i: NsdServiceInfo, error: Int) {}

                    override fun onServiceResolved(i: NsdServiceInfo) {
                        val host = i.host as? Inet4Address ?: return
                        val name = i.attributes["name"]?.let { String(it) }?.ifBlank { null } ?: i.serviceName
                        val url = "http://${host.hostAddress}:${i.port}"
                        val homeId = i.attributes["home_id"]?.let { String(it) } ?: ""
                        main.post { if (seen.add(url)) onFound(Found(name, url, homeId)) }
                    }
                }
            )
        }
    }
}

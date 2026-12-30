/* The ways to join a home and start the camera, put together. */
package app.homecam.pages.setup

import androidx.core.content.edit
import app.homecam.adapters.preferences.isPaired
import app.homecam.models.Mode
import app.homecam.models.PairQr
import app.homecam.pages.Screen

/** Once the camera runs, it does [showRecording]; on QR decode, [hapticConfirm]. */
class Setup(private val screen: Screen, showRecording: () -> Unit, hapticConfirm: () -> Unit) {
    val cloud: CloudBox = CloudBox(screen, { scan.start() }, { scan.stop() }, { signIn.start() }, { cancelSwitch() })
    val local = LocalBox(screen) { cancelSwitch() }
    val ready: ReadyBox = ReadyBox(screen, { starter.begin() }, { starter.cancelSearch() }, { switchHome() })
    val scan: QrScan = QrScan(screen, cloud, hapticConfirm, ::paired)
    val signIn: SignIn = SignIn(screen, cloud, ::paired)
    val starter: StartCamera = StartCamera(screen, ready, local, { scan.stop() }, showRecording)

    fun selectMode(next: Mode) {
        if (screen.mode != next) {
            scan.stop()
            starter.cancelSearch()
            if (next != Mode.Cloud) cloud.clearSecrets()
        }
        screen.mode = next
        // a paired camera keeps the way it was paired until it's paired again
        if (!screen.saved.isPaired()) {
            screen.saved.edit {
                putString("mode", if (next == Mode.Cloud) "cloud" else "local")
            }
        }
        cloud.showError(null)
        screen.refresh()
    }

    private fun switchHome() {
        scan.stop()
        screen.editHome = true
        cloud.needCode = false
        cloud.showError(null)
        screen.refresh()
    }

    fun cancelSwitch() {
        scan.stop()
        starter.cancelSearch()
        cloud.clearSecrets()
        screen.editHome = false
        cloud.showError(null)
        screen.refresh()
    }

    /** Closes the topmost setup sub-state on Back; false when nothing is open to close. */
    fun back(): Boolean = when {
        screen.scanningQr -> {
            scan.stop()
            true
        }

        cloud.closeSubState() -> true

        starter.cancelSearch() -> true

        local.closeManual() -> true

        screen.editHome -> {
            cancelSwitch()
            true
        }

        else -> false
    }

    /** Pairs this phone from a web pairing link opened by the system. */
    fun pairFromLink(qr: PairQr) {
        scan.stop()
        screen.mode = Mode.Cloud
        screen.editHome = true
        cloud.needCode = false
        cloud.showError(null)
        screen.refresh()
        scan.redeem(qr)
    }

    private fun paired(server: String, endpoint: String, homeId: String, homeName: String) {
        cloud.showError(null)
        starter.paired(server, endpoint, homeId, homeName)
    }
}

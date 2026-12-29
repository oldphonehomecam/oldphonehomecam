package app.homecam.adapters.qr

import app.homecam.models.PairQr
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PairingCodeTest {
    @Test
    fun parsesNormalHttpsCameraPairingLink() {
        assertEquals(
            PairQr("https://app.oldphonehomecam.com", "home", "tok_123"),
            pairingCode("https://app.oldphonehomecam.com/camera?home_id=home#pair=tok_123")
        )
    }

    @Test
    fun parsesLegacyCustomSchemePairingCode() {
        assertEquals(
            PairQr("https://api.oldphonehomecam.com", "h-1", "tok_old"),
            pairingCode("homecam://pair?s=https://api.oldphonehomecam.com&h=h-1&t=tok_old")
        )
    }

    @Test
    fun allowsLocalEmulatorHttp() {
        assertEquals(
            PairQr("http://10.0.2.2:8790", "h-1", "tok_dev"),
            pairingCode("http://10.0.2.2:8790/camera?home_id=h-1#pair=tok_dev")
        )
    }

    @Test
    fun rejectsPlainHttpAndOtherPaths() {
        assertNull(pairingCode("http://example.com/camera?home_id=h-1#pair=tok"))
        assertNull(pairingCode("https://app.oldphonehomecam.com/watch?home_id=h-1#pair=tok"))
        assertNull(pairingCode("https://app.oldphonehomecam.com/camera?home_id=h-1"))
        assertNull(pairingCode("not a link"))
    }
}

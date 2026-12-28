package app.homecam.models

import app.homecam.models.Stop.Why
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** Why the camera stopped: as the core says it in the status (crates/recorder, Stopped), and as it's kept. */
class StopTest {
    private fun failed(json: String) = CameraStatus.of("""{"failed": $json}""").failed

    @Test
    fun readsEachOfTheCoresReasons() {
        assertEquals(Stop(Why.Replaced), failed("""{"code": "replaced"}"""))
        assertEquals(Stop(Why.Removed), failed("""{"code": "removed"}"""))
        assertEquals(Stop(Why.Storage, "disk full"), failed("""{"code": "storage", "detail": "disk full"}"""))
        assertEquals(Stop(Why.Encoder), failed("""{"code": "encoder"}"""))
    }

    @Test
    fun aNewerReasonCouldNotStartAndSaysItsCode() {
        assertEquals(Stop(Why.NotStarted, "melted"), failed("""{"code": "melted"}"""))
    }

    @Test
    fun runningHasNone() {
        assertNull(failed("null"))
        assertNull(CameraStatus.of("{}").failed)
    }

    @Test
    fun eachReasonIsKeptAndReadBack() {
        for (why in Why.entries) {
            val stop = Stop(why, "detail of ${why.code}")
            assertEquals(stop, Stop.of(stop.toString()))
        }
    }

    @Test
    fun nothingKeptIsNoStop() {
        assertNull(Stop.of(null as String?))
        assertNull(Stop.of("not json"))
    }
}

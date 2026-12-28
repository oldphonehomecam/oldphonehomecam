package app.homecam.models

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** The status as the core writes it (crates/recorder, Status, through serde). */
class CameraStatusTest {
    private val full = """
        {"camera": "c1", "link": {"state": "connected", "home": "Beach house"}, "encrypted": true,
         "recording": true, "live": true, "recordings": 3, "video": "1280×720", "outbox": [2, 1500000],
         "encode": [720, 15], "power": {"battery": 55, "charging": false, "hot": true, "saver": true},
         "failed": null, "orientation": "left"}
    """

    @Test
    fun readsEveryField() {
        val expected = CameraStatus(
            camera = "c1",
            link = HomeLink.In("Beach house"),
            encrypted = true,
            recording = true,
            live = true,
            recordings = 3,
            video = "1280×720",
            outbox = Outbox(2, 1_500_000),
            encode = Pair(720, 15),
            power = Power(battery = 55, charging = false, hot = true, saver = true),
            failed = null,
            orientation = Orientation.Left
        )
        assertEquals(expected, CameraStatus.of(full))
    }

    @Test
    fun nothingSaidIsTheDefaults() {
        assertEquals(CameraStatus.NONE, CameraStatus.of("{}"))
        assertEquals(HomeLink.Connecting, CameraStatus.NONE.link)
        assertEquals(Pair(0, 0), CameraStatus.NONE.encode)
        assertEquals(Outbox(0, 0), CameraStatus.NONE.outbox)
        assertEquals(Power(), CameraStatus.NONE.power)
    }

    @Test
    fun nullsAreMissing() {
        val s = CameraStatus.of(
            """{"power": {"battery": null, "charging": null, "hot": false, "saver": false},
                "failed": null, "orientation": null}"""
        )
        assertEquals(Power(battery = null, charging = null), s.power)
        assertNull(s.failed)
        assertNull(s.orientation)
    }

    @Test
    fun readsEachLink() {
        fun link(json: String) = CameraStatus.of("""{"link": $json}""").link
        assertEquals(HomeLink.Connecting, link("""{"state": "connecting"}"""))
        assertEquals(HomeLink.Away, link("""{"state": "away", "detail": "no route"}"""))
        assertEquals(HomeLink.Waiting, link("""{"state": "waiting"}"""))
        assertEquals(HomeLink.In("Flat"), link("""{"state": "connected", "home": "Flat"}"""))
        assertEquals(
            HomeLink.Refused(Reason("wait", seconds = 30)),
            link("""{"state": "refused", "reason": {"code": "wait", "seconds": 30}}""")
        )
        assertEquals(HomeLink.Connecting, link("""{"state": "a newer one"}"""))
    }

    @Test
    fun readsEachOrientation() {
        for (o in Orientation.entries) {
            assertEquals(o, CameraStatus.of("""{"orientation": "${o.code}"}""").orientation)
        }
        assertNull(CameraStatus.of("""{"orientation": "sideways"}""").orientation)
    }

    @Test
    fun theAppsOwnBlindIsNotTheCores() {
        assertEquals(false, CameraStatus.of("""{"blind": true}""").blind)
    }
}

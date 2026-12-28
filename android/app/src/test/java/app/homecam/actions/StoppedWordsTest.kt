package app.homecam.actions

import app.homecam.R
import app.homecam.models.Stop.Why
import org.junit.Assert.assertEquals
import org.junit.Test

/** What the Camera tab and the notification say for each reason the camera stopped. */
class StoppedWordsTest {
    @Test
    fun eachReasonHasItsSentence() {
        val expected = mapOf(
            Why.Person to R.string.camera_off_help,
            Why.Replaced to R.string.camera_stopped_replaced,
            Why.Removed to R.string.camera_stopped_removed,
            Why.Storage to R.string.camera_stopped_storage,
            Why.Encoder to R.string.camera_stopped_encoder,
            Why.Updated to R.string.camera_stopped_update,
            Why.Restarted to R.string.camera_stopped_restart,
            Why.Killed to R.string.camera_stopped_android,
            Why.NoPermission to R.string.camera_stopped_permission,
            Why.NotStarted to R.string.camera_stopped_start
        )
        assertEquals(Why.entries.toSet(), expected.keys)
        for ((why, text) in expected) assertEquals(why.name, text, stoppedText(why))
    }

    @Test
    fun noTwoReasonsSayTheSame() {
        assertEquals(Why.entries.size, Why.entries.map(::stoppedText).toSet().size)
    }

    @Test
    fun onlyStorageAndNotStartedSayWhatBroke() {
        assertEquals(setOf(Why.Storage, Why.NotStarted), withDetail)
    }
}

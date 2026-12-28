package app.homecam.services

import org.junit.Assert.assertEquals
import org.junit.Test

class HomeAddressesTest {
    @Test
    fun cloudEndpointHasOneSlash() {
        val expected = "https://oldphonehomecam.com/ws/camera?home_id=h1"
        assertEquals(expected, cloudEndpoint("https://oldphonehomecam.com", "h1"))
        assertEquals(expected, cloudEndpoint("https://oldphonehomecam.com//", "h1"))
    }

    @Test
    fun addressesAreEachOnceInOrder() {
        assertEquals(
            "http://10.0.0.2:8080 http://10.0.0.3:8080",
            addresses(listOf("http://10.0.0.2:8080  http://10.0.0.3:8080", "", " ", "http://10.0.0.2:8080"))
        )
        assertEquals("", addresses(emptyList()))
    }

    @Test
    fun anAddressByNameGoesFirst() {
        assertEquals(
            "https://home.example.com:8443 http://10.0.0.2:8080",
            secureFirst("https://home.example.com:8443", "http://10.0.0.2:8080")
        )
        assertEquals(
            "https://home.example.com http://10.0.0.2:8080 http://10.0.0.3:8080",
            secureFirst("https://home.example.com", "http://10.0.0.2:8080 http://10.0.0.3:8080")
        )
    }

    @Test
    fun anAddressByNumberOrWithoutHttpsIsLeftOut() {
        assertEquals("http://10.0.0.2:8080", secureFirst("https://10.0.0.2:8443", "http://10.0.0.2:8080"))
        assertEquals("http://10.0.0.2:8080", secureFirst("http://home.example.com", "http://10.0.0.2:8080"))
        assertEquals("http://10.0.0.2:8080", secureFirst("", "http://10.0.0.2:8080"))
    }

    @Test
    fun theSecureAddressIsNotTwice() {
        assertEquals(
            "https://home.example.com http://10.0.0.2:8080",
            secureFirst("https://home.example.com", "https://home.example.com http://10.0.0.2:8080")
        )
    }

    @Test
    fun aTypedAddressGetsHttp() {
        assertEquals("http://10.0.0.2:8080", typedAddress(" 10.0.0.2:8080 "))
        assertEquals("https://home.example.com", typedAddress("https://home.example.com"))
        assertEquals("http://10.0.0.2", typedAddress("http://10.0.0.2"))
        assertEquals("", typedAddress("   "))
    }

    @Test
    fun theAddressToEditIsTheTypedOne() {
        val saved = "https://home.example.com http://10.0.0.2:8080 https://oldphonehomecam.com/ws/camera?home_id=h1"
        assertEquals("http://10.0.0.2:8080", addressToEdit(saved))
        assertEquals("", addressToEdit("https://oldphonehomecam.com/ws/camera?home_id=h1"))
        assertEquals("", addressToEdit(""))
    }
}

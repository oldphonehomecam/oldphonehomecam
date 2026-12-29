/* The nouns of joining a home: a home found on the Wi-Fi, a home on the server, a login, a pairing. */
package app.homecam.models

/** A home announcing itself on this Wi-Fi (the home computer's mDNS `_homecam._tcp`): its name, page
 *  address and home id. */
data class Found(val name: String, val url: String, val homeId: String)

/** A home on the server: [lan] are its home computer's addresses on the home network. */
data class Home(val id: String, val name: String, val lan: List<String>)

/** A login: the login cookie, and the device cookie the server gives a phone that had none. */
data class Login(val cookie: String, val device: String?)

/** The owner signed in: at which server, with which login, and the homes there. */
data class SignedIn(val server: String, val cookie: String, val homes: List<Home>)

/** Parsed pairing link (`https://<server>/camera?home_id=<homeId>#pair=<token>`, or older `homecam://pair`). */
data class PairQr(val server: String, val homeId: String, val token: String)

/** Result of `POST /api/pair` after scanning a QR code. */
data class PairResult(val homeId: String, val homeName: String, val wsPath: String, val lan: List<String>)

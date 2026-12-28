//! A spare computer sends whoever asks it to the one in charge.

use crate::computer::Computer;

pub async fn it_sends_people_on(main: &Computer, spare: &Computer) {
    // a browser that opens the spare's page is sent to the one in charge
    let (code, page) = spare.get("/watch?home_id=home").await;
    assert_eq!(
        (
            code,
            page.contains(&format!("location: http://127.0.0.1:{}/watch?home_id=home", main.http))
        ),
        (307, true),
        "{page}"
    );
    let (code, why) = spare.get("/api/me").await;
    let there = format!(r#""code":"not_in_charge","page":"http://127.0.0.1:{}""#, main.http);
    assert_eq!(
        (code, why.contains(&there)),
        (503, true),
        "an open page goes there by itself: {why}"
    );
    assert_eq!(
        spare.get("/api/discover").await.0,
        405,
        "phones may ask it which home it is"
    );
}

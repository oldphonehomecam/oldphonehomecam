//! Two computers of a home prove who they are to each other: each signs a nonce of the other's and the
//! certificate it sees, so one in between can't pass for either. The one that calls first commits to its
//! nonce, and shows it last.

use protocol::computer::{signed, ComputerMsg, NotIn, VERSION};
use shared::{camera_key, token, Error};

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::computers::wire::{Wire, HELLO};

/// Calling: says hello, checks that the one that answers has `key` (any one, when joining) and sees
/// `certificate`, and proves this computer has its own. Its key, this one's nonce, and its.
pub(crate) async fn introduce(
    computer: &ThisComputer,
    w: &mut Wire,
    key: Option<&str>,
    certificate: &str,
) -> Result<(String, String, String), Error> {
    let me = &computer.computers;
    let mine = token::token();
    let commit = domain::hash(mine.as_bytes());
    w.say(&ComputerMsg::Hello {
        version: VERSION,
        home_id: computer.home_id.clone(),
        key: me.key.public.clone(),
        name: me.name.clone(),
        commit: commit.clone(),
        port: me.port.ok_or("no HTTPS page")?,
    });
    let (theirs, nonce, sig) = match w.next(HELLO).await? {
        ComputerMsg::Challenge { key, nonce, sig, .. } => (key, nonce, sig),
        ComputerMsg::Refused { why } => return Err(why.into()),
        _ => return Err("no challenge".into()),
    };
    if key.is_some_and(|k| k != theirs) {
        return Err("another computer answers there".into());
    }
    if !camera_key::camera_proof_ok(&theirs, &signed("other", &commit, &nonce, certificate), &sig) {
        return Err(NotIn::Unproven.into());
    }
    w.say(&ComputerMsg::Proof {
        sig: me.key.sign(&signed("dialer", &commit, &nonce, certificate))?,
        nonce: mine.clone(),
    });
    Ok((theirs, mine, nonce))
}

/// Answering: asks the one that called to prove it holds `key` and sees this computer's certificate, by
/// the nonce it `commit`ted to. This one's nonce, and its.
pub(crate) async fn challenge(
    computer: &ThisComputer,
    w: &mut Wire,
    key: &str,
    commit: &str,
) -> Result<(String, String), Error> {
    let me = &computer.computers;
    let nonce = token::token();
    w.say(&ComputerMsg::Challenge {
        key: me.key.public.clone(),
        name: me.name.clone(),
        sig: me.key.sign(&signed("other", commit, &nonce, &me.certificate))?,
        nonce: nonce.clone(),
    });
    let ComputerMsg::Proof { nonce: theirs, sig } = w.next(HELLO).await? else {
        return Err("no proof".into());
    };
    if domain::hash(theirs.as_bytes()) != commit
        || !camera_key::camera_proof_ok(key, &signed("dialer", commit, &nonce, &me.certificate), &sig)
    {
        return refuse(w, NotIn::Unproven);
    }
    Ok((nonce, theirs))
}

/// Tells it why it isn't let in.
pub(crate) fn refuse<T>(w: &Wire, why: NotIn) -> Result<T, Error> {
    w.say(&ComputerMsg::Refused { why: why.clone() });
    Err(why.into())
}

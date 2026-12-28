//! Puts a recording's piece in the player, letting others go when it's full.

use crate::adapters::player::open::{AppendError, Player};
use crate::services::parts::Parts;

impl Parts {
    /// Put a piece in the player, letting others go when it's full.
    pub(crate) async fn put(&mut self, pl: &Player, bytes: &[u8]) -> Result<(), AppendError> {
        let mut made_room = false;
        loop {
            match pl.append(bytes).await {
                Err(AppendError::Full) if self.ahead > 4.0 => {
                    // room was made, and it's still full: less ahead from now on
                    if made_room {
                        self.ahead /= 2.0;
                    }
                    pl.make_room(self.room_end(pl.now())).await;
                    made_room = true;
                }
                r => return r,
            }
        }
    }
}

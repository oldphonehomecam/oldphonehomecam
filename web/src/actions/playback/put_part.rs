//! Puts a recording's piece in the player, letting others go when it's full.

use crate::adapters::player::open::Player;
use crate::models::failure::Failure;
use crate::models::video_problem::VideoProblem;
use crate::services::parts::Parts;

impl Parts {
    /// Put a piece in the player, letting others go when it's full.
    pub(crate) async fn put(&mut self, pl: &Player, bytes: &[u8]) -> Result<(), VideoProblem> {
        let mut made_room = false;
        loop {
            match pl.append(bytes).await {
                Err(Failure::NoRoom) if self.ahead > 4.0 => {
                    // room was made, and it's still full: less ahead from now on
                    if made_room {
                        self.ahead /= 2.0;
                    }
                    pl.make_room(self.room_end(pl.now())).await;
                    made_room = true;
                }
                Err(Failure::NoRoom) => return Err(VideoProblem::BufferFull),
                r => return Ok(r?),
            }
        }
    }
}

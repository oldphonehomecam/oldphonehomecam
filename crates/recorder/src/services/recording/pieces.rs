//! The recording's times in UTC, and its pieces.

use domain::{Kind, Ms, Piece, Recording};

use crate::models::out::Out;
use crate::models::video::Gop;
use crate::services::recording::state::Rec;

impl<O: Out> Rec<O> {
    /// Seconds since the first frame.
    pub(super) fn secs(&mut self, t_us: i64) -> f64 {
        let now = self.out.now_ms();
        let (b, _) = *self.base.get_or_insert((t_us, now));
        (t_us - b) as f64 / 1e6
    }

    pub(super) fn utc(&self, t: f64) -> Ms {
        self.base.map_or(0, |(_, u)| u) + (t * 1000.0).round() as Ms
    }

    fn utc_us(&self, us: i64) -> Ms {
        self.base.map_or(0, |(_, u)| u) + us / 1000
    }

    pub(crate) fn piece(&self, kind: Kind, t0: Ms, t1: Ms, recording: Option<&str>, seq: u32, bytes: &[u8]) -> Piece {
        Piece::new(&self.home_id, &self.camera, kind, t0, t1, recording, seq, bytes)
    }

    pub(super) fn record(&mut self, rec: &Recording) {
        let json = serde_json::to_vec(rec).expect("records serialize");
        let p = self.piece(Kind::Recording, rec.start, rec.end, Some(&rec.id), rec.rev, &json);
        self.out.put(&p, &json);
    }

    pub(super) fn write_chunk(&mut self, g: &Gop) {
        let Some((id, seq)) = self.open.as_mut().map(|o| {
            o.seq += 1;
            (o.rec.id.clone(), o.seq)
        }) else {
            return;
        };
        let (t0, t1) = (self.utc_us(g.t0), self.utc_us(g.t1));
        if seq == 1 {
            if let Some(init) = &self.init {
                let bytes = media::tag_init(init, &id);
                let p = self.piece(Kind::Init, t0, t0, Some(&id), 0, &bytes);
                self.out.put(&p, &bytes);
            }
        }
        let bytes = g.fragment(seq);
        let p = self.piece(Kind::Chunk, t0, t1, Some(&id), seq, &bytes);
        if let Some(o) = &mut self.open {
            o.chunks.push(p.clone());
            o.rec.end = o.rec.end.max(t1);
        }
        let rec = self.open.as_ref().map(|o| o.rec.clone());
        self.out.open(rec.as_ref());
        self.out.put(&p, &bytes);
    }
}

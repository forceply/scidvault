//! Diagnostic-only sampling of exact native bytes and pre-move state.
use super::*;
use std::hint::black_box;

pub(crate) struct Sample {
    state: State,
    byte: u8,
    extra: [u8; 1],
    extra_len: usize,
    word: Move,
}
impl Sample {
    fn decode(&self) -> Result<Move> {
        let mut cursor = Cursor {
            bytes: &self.extra[..self.extra_len],
            pos: 0,
        };
        let word = decode_move(&self.state.board, &self.state.lists, self.byte, &mut cursor)?;
        if cursor.remaining() != 0 {
            return Err(Error::InvalidMove);
        }
        Ok(word)
    }

    fn transition(&self, word: Move) -> Result<State> {
        let mut state = self.state;
        let event = MoveEvent::from_validated(&state.board, word).ok_or(Error::InvalidMove)?;
        state
            .board
            .play_fast(word)
            .map_err(|_| Error::InvalidMove)?;
        state.lists.apply(event)?;
        Ok(state)
    }

    fn verify(&self) -> Result<()> {
        let word = self.decode()?;
        assert_eq!(word, self.word);
        let a = self.transition(word)?;
        let b = self.transition(self.word)?;
        assert_eq!(a.board.to_fen(), b.board.to_fen());
        assert_eq!(a.lists.squares, b.lists.squares);
        assert_eq!(a.lists.counts, b.lists.counts);
        assert_eq!(a.lists.slots, b.lists.slots);
        Ok(())
    }
}

pub(crate) struct Samples {
    pub samples: Vec<Sample>,
    pub physical_moves: usize,
    pub extensions: usize,
    pub sampled_extensions: usize,
}
impl Samples {
    pub fn new() -> Self {
        Self {
            samples: Vec::new(),
            physical_moves: 0,
            extensions: 0,
            sampled_extensions: 0,
        }
    }
    pub fn collect(&mut self, bytes: &[u8], chess960: bool, scratch: &mut Scratch) -> Result<()> {
        let mut failure = false;
        scan_control_traced::<true, false, false, false>(
            bytes,
            scratch,
            chess960,
            &|| false,
            |_| false,
            |state, byte, extra, word| {
                let ordinal = self.physical_moves;
                self.physical_moves += 1;
                self.extensions += usize::from(!extra.is_empty());
                if !ordinal.is_multiple_of(17) || failure {
                    return;
                }
                if self.samples.len() == 100_000
                    || self.samples.try_reserve(1).is_err()
                    || extra.len() > 1
                {
                    failure = true;
                    return;
                }
                let mut buf = [0; 1];
                buf[..extra.len()].copy_from_slice(extra);
                self.sampled_extensions += usize::from(!extra.is_empty());
                self.samples.push(Sample {
                    state: *state,
                    byte,
                    extra: buf,
                    extra_len: extra.len(),
                    word,
                });
            },
        )?;
        if failure {
            return Err(Error::ResourceLimit);
        }
        Ok(())
    }

    pub fn verify(&self) -> Result<()> {
        for sample in &self.samples {
            sample.verify()?;
        }
        Ok(())
    }

    pub fn capacity_bytes(&self) -> usize {
        self.samples.capacity() * std::mem::size_of::<Sample>()
    }

    pub fn pass<const DECODE: bool, const CHECKED: bool>(&self) -> Result<u64> {
        let mut digest = 0xcbf29ce484222325u64;
        for sample in black_box(self.samples.as_slice()) {
            let word = if DECODE {
                sample.decode()?
            } else {
                sample.word
            };
            if CHECKED {
                let state = sample.transition(word)?;
                black_box(&state);
            }
            digest = (digest ^ u64::from(word.word())).wrapping_mul(1099511628211);
        }
        Ok(digest)
    }
}

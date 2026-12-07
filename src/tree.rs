//! Canonical ChessDB variation paths from SCID's inline depth-first stream.
//! Reuse one path and frame stack; no per-move allocation. Alternatives
//! to the first move of an existing branch are logical siblings, as in
//! CBVault's alternative_path; propagate the ordinal across physical nesting.
use chessdb::query::{QueryError, Result};
#[derive(Clone, Copy, Default, Debug)]
struct Line {
    base: u32,
    ply: u32,
    next_alt: u32,
    first_sibling_next: u32,
}
#[derive(Clone, Copy, Debug)]
struct Frame {
    parent: Line,
    old_ordinal: Option<u32>,
}
#[derive(Default)]
pub(crate) struct TreeCursor {
    line: Line,
    path: Vec<u32>,
    stack: Vec<Frame>,
}
impl TreeCursor {
    pub fn reset(&mut self) {
        self.line = Line::default();
        self.path.clear();
        self.stack.clear();
    }
    pub fn path(&self) -> &[u32] {
        &self.path
    }
    pub fn depth(&self) -> usize {
        self.stack.len()
    }
    pub fn ply(&self) -> u32 {
        self.line.ply
    }
    pub fn at_root(&self) -> bool {
        !self.path.is_empty() && self.line.ply == self.line.base
    }
    pub fn played(&mut self, ply: u32) -> Result<()> {
        if self.line.ply.checked_add(1) != Some(ply) {
            return Err(QueryError::Undecodable("SCID tree ply"));
        }
        self.line.next_alt = if self.at_root() {
            self.line.first_sibling_next
        } else {
            0
        };
        self.line.ply = ply;
        Ok(())
    }
    pub fn enter(&mut self, ply: u32) -> Result<()> {
        if self.line.ply.checked_sub(1) != Some(ply) || ply < self.line.base {
            return Err(QueryError::Undecodable("SCID variation anchor"));
        }
        let local = ply - self.line.base;
        let ordinal = self.line.next_alt;
        self.line.next_alt = ordinal.checked_add(1).ok_or(QueryError::ResourceLimit)?;
        let collapse = local == 0 && !self.path.is_empty();
        let old_ordinal = if collapse {
            self.line.first_sibling_next = self.line.next_alt;
            let old = self
                .path
                .last_mut()
                .ok_or(QueryError::Undecodable("SCID variation path"))?;
            let value = *old;
            *old = ordinal;
            Some(value)
        } else {
            if self.path.len() >= 256 {
                return Err(QueryError::ResourceLimit);
            }
            self.path
                .try_reserve(2)
                .map_err(|_| QueryError::ResourceLimit)?;
            self.path.extend([local, ordinal]);
            None
        };
        self.stack
            .try_reserve(1)
            .map_err(|_| QueryError::ResourceLimit)?;
        self.stack.push(Frame {
            parent: self.line,
            old_ordinal,
        });
        self.line = Line {
            base: ply,
            ply,
            next_alt: 0,
            first_sibling_next: ordinal + 1,
        };
        Ok(())
    }
    pub fn leave(&mut self, ply: u32) -> Result<()> {
        if ply != self.line.ply {
            return Err(QueryError::Undecodable("SCID variation terminal"));
        }
        let frame = self
            .stack
            .pop()
            .ok_or(QueryError::Undecodable("SCID variation stack"))?;
        let next = self.line.first_sibling_next;
        self.line = frame.parent;
        self.line.next_alt = self.line.next_alt.max(next);
        if let Some(old) = frame.old_ordinal {
            *self
                .path
                .last_mut()
                .ok_or(QueryError::Undecodable("SCID variation path"))? = old;
            self.line.first_sibling_next = self.line.first_sibling_next.max(next);
        } else {
            self.path.truncate(
                self.path
                    .len()
                    .checked_sub(2)
                    .ok_or(QueryError::Undecodable("SCID variation path"))?,
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn siblings_and_first_move_nested_alternatives_are_unique() {
        let mut c = TreeCursor::default();
        c.played(1).unwrap();
        c.enter(0).unwrap();
        assert_eq!(c.path(), &[0, 0]);
        c.played(1).unwrap();
        c.enter(0).unwrap();
        assert_eq!(c.path(), &[0, 1]);
        c.played(1).unwrap();
        c.leave(1).unwrap();
        assert_eq!(c.path(), &[0, 0]);
        c.played(2).unwrap();
        c.enter(1).unwrap();
        assert_eq!(c.path(), &[0, 0, 1, 0]);
        c.played(2).unwrap();
        c.leave(2).unwrap();
        c.leave(2).unwrap();
        assert!(c.path().is_empty());
        c.enter(0).unwrap();
        assert_eq!(c.path(), &[0, 2]);
        c.leave(0).unwrap();
        assert_eq!(c.ply(), 1);
        assert!(c.path().is_empty());
    }
}

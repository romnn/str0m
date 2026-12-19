/// Reassembles one NAL unit from its fragmentation units.
///
/// A start fragment begins a NAL unit, the end fragment finishes it, and any other packet
/// interrupts it.
/// A fragment arriving while no NAL unit is in progress is dropped, so an orphan never borrows
/// bytes from an earlier NAL unit.
/// Every sample starts with a start fragment or another packet, so a NAL unit never spans
/// samples either.
/// The buffer keeps its capacity across NAL units.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Fragments {
    payload: Vec<u8>,
    in_progress: bool,
}

impl Fragments {
    /// Begins a NAL unit at a start fragment, dropping an unfinished one.
    pub(crate) fn start(&mut self) {
        self.payload.clear();
        self.in_progress = true;
    }

    /// Appends a fragment to the NAL unit in progress, if any.
    pub(crate) fn push(&mut self, fragment: &[u8]) {
        if self.in_progress {
            self.payload.extend_from_slice(fragment);
        }
    }

    /// Finishes the NAL unit in progress at its end fragment, and returns its payload.
    ///
    /// Returns `None` when no NAL unit is in progress.
    pub(crate) fn finish(&mut self) -> Option<&[u8]> {
        if !self.in_progress {
            return None;
        }
        self.in_progress = false;
        Some(&self.payload)
    }

    /// Ends the NAL unit in progress because another packet interrupts it.
    pub(crate) fn interrupt(&mut self) {
        self.in_progress = false;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn assembles_one_nal_unit_from_start_to_end() {
        let mut fragments = Fragments::default();
        fragments.start();
        for fragment in [[1], [2], [3]] {
            fragments.push(&fragment);
        }
        assert_eq!(fragments.finish(), Some(&[1, 2, 3][..]));
    }

    #[test]
    fn drops_fragments_without_a_start() {
        let mut fragments = Fragments::default();
        fragments.push(&[1]);
        assert_eq!(fragments.finish(), None);

        // A finished NAL unit is not continued by later fragments.
        fragments.start();
        fragments.push(&[1]);
        assert_eq!(fragments.finish(), Some(&[1][..]));
        fragments.push(&[2]);
        assert_eq!(fragments.finish(), None);
    }

    #[test]
    fn a_new_start_or_an_interruption_drops_the_unfinished_nal_unit() {
        let mut fragments = Fragments::default();
        fragments.start();
        fragments.push(&[1]);
        fragments.start();
        fragments.push(&[2]);
        assert_eq!(fragments.finish(), Some(&[2][..]));

        fragments.start();
        fragments.push(&[1]);
        fragments.interrupt();
        fragments.push(&[2]);
        assert_eq!(fragments.finish(), None);
    }
}

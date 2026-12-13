//! The words on the hint bar.
//!
//! Separate from [`Metrics`](crate::Metrics) because they are not measurements
//! and separate from the key row because they are not hardware: only the
//! application knows what language its user reads. This crate ships English
//! because something has to be shipped, and every one of these is meant to be
//! replaced.

/// The words on the hint bar: four standard, three for an open value, and two
/// for keys that walk a row.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Labels {
    /// The four standard hint words, in meaning order — back, confirm,
    /// previous, next — for when a screen passes
    /// [`Hint::Standard`](xpui::host::Hint).
    ///
    /// Which of these words lands over which key is the device's
    /// [`KeyRow`](xpui::KeyRow), not this.
    pub standard_hints: [&'static str; 4],
    /// The words a value control's mode needs, which the four above have no
    /// room for: opening one, keeping what it reads, and putting it back.
    ///
    /// Separate because the four are chosen by *which key* a slot sits over
    /// and these are chosen by what the framework is doing — no key implies
    /// "Edit".
    pub mode_hints: [&'static str; 3],
    /// The words over Previous and Next while the focus walks a row, such as
    /// a tab bar's cells: left, then right.
    ///
    /// Separate from the four for the same reason as the three above: the
    /// keys are the same, and what the framework is doing chose the word.
    pub axis_hints: [&'static str; 2],
}

impl Labels {
    /// English, in the words a full-width band has room for.
    pub const ENGLISH: Labels = Labels {
        standard_hints: ["Back", "Select", "Up", "Down"],
        mode_hints: ["Edit", "Done", "Cancel"],
        axis_hints: ["Left", "Right"],
    };

    /// The same, shorter, for a band that has to hold them in less room.
    ///
    /// Used by a 320-pixel panel whose row is three keys — about 106 pixels a
    /// slot, against 120 on a 480-pixel panel with a reader's four.
    pub const ENGLISH_NARROW: Labels = Labels {
        standard_hints: ["Back", "OK", "Up", "Down"],
        mode_hints: ["Edit", "Done", "Cancel"],
        axis_hints: ["Left", "Right"],
    };

    /// Shorter still, for the narrowest band here: a 296-pixel strip divided
    /// by three keys, about 98 pixels a slot.
    ///
    /// Where a word has to give, a shorter word beats a truncated one — `Dn`
    /// and `Undo`, never `Canc…`. Which words need it is a judgement about
    /// the face in use, not a calculation; these are the ones the small
    /// preset was built with.
    pub const ENGLISH_SHORT: Labels = Labels {
        standard_hints: ["Back", "OK", "Up", "Dn"],
        mode_hints: ["Edit", "Done", "Undo"],
        axis_hints: ["Left", "Right"],
    };
}

impl Labels {
    /// The words that go with [`Metrics::for_panel`](crate::Metrics::for_panel).
    ///
    /// The same dispatch, deliberately: a panel small enough to need
    /// [`Metrics::SMALL`](crate::Metrics::SMALL) is small enough to need the
    /// words that preset was measured with, and picking one without the other
    /// is how a hint bar ends up overrunning its slot.
    pub const fn for_panel(width: i32, height: i32) -> Labels {
        let _ = width;
        // Picked by reference and copied once: a copy per branch is a
        // `memcpy` call per branch, in every image.
        *if height <= 160 {
            &Labels::ENGLISH_SHORT
        } else if height <= 320 {
            &Labels::ENGLISH_NARROW
        } else {
            &Labels::ENGLISH
        }
    }
}

impl Default for Labels {
    fn default() -> Self {
        Labels::ENGLISH
    }
}

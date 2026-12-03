//! Selects which variants generated `Arbitrary` sampling may choose.
//!
//! The default mode samples every variant that parses back, which the round-trip tests of a
//! grammar need. A consumer that shows samples as examples can instead ask for
//! [`SampleMode::Plausible`]: the sampler then avoids every variant that the grammar marks
//! `#[implausible]`, a form that the language's parser accepts but a later step always refuses
//! (`docs/declared-rejections.md`, "Implausible variants").

use std::cell::Cell;

thread_local! {
    static PLAUSIBLE: Cell<bool> = const { Cell::new(false) };
}

/// Which variants generated `Arbitrary` sampling may choose.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum SampleMode {
    /// Every variant that parses back, with the same weight. The default.
    #[default]
    Exhaustive,
    /// Every variant that parses back, except the variants marked `#[implausible]`. An enum
    /// whose every sampled variant is implausible still chooses among them.
    Plausible,
}

impl SampleMode {
    /// Returns the mode that sampling on this thread uses now.
    pub fn current() -> Self {
        if PLAUSIBLE.with(Cell::get) {
            Self::Plausible
        } else {
            Self::Exhaustive
        }
    }

    /// Runs `sample` with this mode on the current thread, and restores the previous mode
    /// afterwards, also when `sample` panics.
    pub fn scope<R>(self, sample: impl FnOnce() -> R) -> R {
        /// Restores the previous mode on drop.
        struct Restore(bool);
        impl Drop for Restore {
            fn drop(&mut self) {
                PLAUSIBLE.with(|cell| cell.set(self.0));
            }
        }
        let _restore = Restore(PLAUSIBLE.with(|cell| cell.replace(self == Self::Plausible)));
        sample()
    }
}

/// Reports whether generated sampling avoids implausible variants now.
#[doc(hidden)]
pub fn plausible() -> bool {
    PLAUSIBLE.with(Cell::get)
}

#[cfg(test)]
mod tests {
    use super::SampleMode;

    #[test]
    fn a_scope_sets_the_mode_and_restores_the_previous_one() {
        assert_eq!(SampleMode::current(), SampleMode::Exhaustive);
        SampleMode::Plausible.scope(|| {
            assert_eq!(SampleMode::current(), SampleMode::Plausible);
            SampleMode::Exhaustive.scope(|| {
                assert_eq!(SampleMode::current(), SampleMode::Exhaustive);
            });
            assert_eq!(SampleMode::current(), SampleMode::Plausible);
        });
        assert_eq!(SampleMode::current(), SampleMode::Exhaustive);
    }

    #[test]
    fn a_panic_in_a_scope_restores_the_previous_mode() {
        let result = std::panic::catch_unwind(|| SampleMode::Plausible.scope(|| panic!("sample")));
        assert!(result.is_err());
        assert_eq!(SampleMode::current(), SampleMode::Exhaustive);
    }
}

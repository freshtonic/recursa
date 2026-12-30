//! Sampling with a context: what generated `Plausible` implementations need at run time.

use std::ops::{Deref, DerefMut};

use bumpalo::Bump;
use bumpalo::boxed::Box as BumpBox;
use bumpalo::collections::Vec as BumpVec;
use plausible::{Plausible, Result, Unstructured, UnstructuredExt as _};

use crate::{ArenaVec1, Vec1};

/// The context for sampling a tree that lives in an arena, together with that arena.
///
/// A grammar with `arena_ast` stores its boxes and lists in a [`Bump`], so each type of its tree
/// implements `Plausible` for `InArena<'arena, C>`, where `C` is the context of the grammar.
/// It dereferences to that context, so a sampler reads and changes the context directly.
///
/// ```
/// use bumpalo::Bump;
/// use recursa_core::__private::plausible::{Unstructured, UnstructuredExt};
/// use recursa_core::{ArenaVec, InArena};
///
/// let arena = Bump::new();
/// let mut context = InArena::new(&arena, ());
/// let mut input = Unstructured::new(&[1, 7, 1, 9]);
/// let levels: ArenaVec<'_, u8> = input.arbitrary_in(&mut context)?;
/// assert_eq!(levels.as_slice(), [7, 9]);
/// # Ok::<(), recursa_core::__private::plausible::Error>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct InArena<'arena, C> {
    /// The arena that the sampled tree lives in.
    pub arena: &'arena Bump,
    /// The context of the grammar.
    pub context: C,
}

impl<'arena, C> InArena<'arena, C> {
    /// Joins an arena and a context.
    pub fn new(arena: &'arena Bump, context: C) -> Self {
        Self { arena, context }
    }
}

impl<C> Deref for InArena<'_, C> {
    type Target = C;

    fn deref(&self) -> &C {
        &self.context
    }
}

impl<C> DerefMut for InArena<'_, C> {
    fn deref_mut(&mut self) -> &mut C {
        &mut self.context
    }
}

impl<'a, C: ?Sized, T: Plausible<'a, C>> Plausible<'a, C> for Vec1<T> {
    fn arbitrary_in(input: &mut Unstructured<'a>, context: &mut C) -> Result<Self> {
        let mut values = Self::new(input.arbitrary_in(context)?);
        values.append(&mut input.arbitrary_in(context)?);
        Ok(values)
    }
}

impl<'a, 'arena, C, T> Plausible<'a, InArena<'arena, C>> for BumpBox<'arena, T>
where
    T: Plausible<'a, InArena<'arena, C>>,
{
    fn arbitrary_in(input: &mut Unstructured<'a>, cx: &mut InArena<'arena, C>) -> Result<Self> {
        Ok(BumpBox::new_in(input.arbitrary_in(cx)?, cx.arena))
    }
}

impl<'a, 'arena, C, T> Plausible<'a, InArena<'arena, C>> for BumpVec<'arena, T>
where
    T: Plausible<'a, InArena<'arena, C>>,
{
    fn arbitrary_in(input: &mut Unstructured<'a>, cx: &mut InArena<'arena, C>) -> Result<Self> {
        let mut values = BumpVec::new_in(cx.arena);
        while input.arbitrary()? {
            values.push(input.arbitrary_in(cx)?);
        }
        Ok(values)
    }
}

impl<'a, 'arena, C, T> Plausible<'a, InArena<'arena, C>> for ArenaVec1<'arena, T>
where
    T: Plausible<'a, InArena<'arena, C>>,
{
    fn arbitrary_in(input: &mut Unstructured<'a>, cx: &mut InArena<'arena, C>) -> Result<Self> {
        let mut values = Self::new_in(input.arbitrary_in(cx)?, cx.arena);
        values.append(&mut input.arbitrary_in(cx)?);
        Ok(values)
    }
}

/// Calls the sampler of `#[plausible(with = ...)]`. The signature lets the compiler infer the
/// types of a closure.
pub fn plausible_with<'a, C: ?Sized, T>(
    input: &mut Unstructured<'a>,
    context: &mut C,
    sampler: impl FnOnce(&mut Unstructured<'a>, &mut C) -> Result<T>,
) -> Result<T> {
    sampler(input, context)
}

/// Calls the condition of `#[plausible(when = ...)]`.
pub fn plausible_when<C: ?Sized>(context: &C, condition: impl FnOnce(&C) -> bool) -> bool {
    condition(context)
}

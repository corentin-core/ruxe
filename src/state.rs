//! State slice access. Required to compose [`crate::SliceReducer`] over a
//! struct containing multiple slices.

use crate::hlist::HList;

/// Gives access to a state slice for reading and update.
///
/// Implement once per slice type your state contains. The state type holds
/// the slices as fields; this trait exposes them generically so reducers
/// can read and replace them without coupling to the concrete struct.
pub trait HasSlice<T> {
    /// Returns a reference to the slice.
    fn slice(&mut self) -> &mut T;
}

/// Declares the exhaustive list of slices a state contains.
///
/// Required by [`crate::ParallelRootReducer`] to walk the state's slices at
/// compile time and match each one to a reducer. Return a mutable reference
/// to each slice from [`Self::to_slices`]. [`HasSlice`] is used by the
/// [`crate::SequentialRootReducer`] instead.
///
/// # Why declare it
///
/// Rust's trait system cannot enumerate the `T` for which `HasSlice<T>` is
/// implemented — the user must list them explicitly. A future
/// `#[derive(StateSlices)]` macro will generate this impl from the struct's
/// fields.
///
/// # Ordering
///
/// The order of slices in `Self::Slices` is observable in one place: it
/// determines the order side events are concatenated in
/// [`ParallelRootReducer`](crate::ParallelRootReducer) output. The runtime
/// execution order of slice reducers is not constrained.
///
/// # Example
///
/// ```
/// use ruxe::{HList, IntoHList, StateSlices};
///
/// struct AppState {
///     count: u32,
///     active: bool,
/// }
///
/// impl StateSlices for AppState {
///     type Slices<'s> = HList!(&'s mut u32, &'s mut bool);
///
///     fn to_slices(&mut self) -> Self::Slices<'_> {
///         (&mut self.count, &mut self.active).into_hlist()
///     }
/// }
///
/// let mut state = AppState { count: 0, active: false };
/// let slices = state.to_slices();
/// *slices.head += 1;
/// *slices.tail.head = true;
/// assert_eq!((state.count, state.active), (1, true));
/// ```
pub trait StateSlices {
    /// The HList of slice types this state contains, in declaration order.
    type Slices<'s>: HList
    where
        Self: 's;

    fn to_slices(&mut self) -> Self::Slices<'_>;
}

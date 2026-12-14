//! Scalar lane kernel. Call the scalar definition to preserve its operation order.
use crate::{Error, Float};

pub(super) fn apply<A, T: Float>(
    mut inputs: impl Iterator<Item = A>,
    out: &mut [Result<T, Error>],
    lane: impl Fn(A) -> Result<T, Error>,
) {
    for chunk in out.chunks_mut(64) {
        for (slot, input) in chunk.iter_mut().zip(inputs.by_ref()) {
            *slot = lane(input);
        }
    }
}

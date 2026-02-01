use ark_ec::{AffineRepr, CurveGroup};

use crate::vector_commitment::pedersen::Commitment;

impl<C: CurveGroup> std::iter::Sum for Commitment<C> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Commitment::<C>(C::Affine::zero()), |acc, x| acc + x)
    }
}

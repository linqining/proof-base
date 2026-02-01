use super::{Parameters, Statement};
use crate::error::CryptoError;

use ark_ec::{CurveGroup};
use ark_marlin::rng::FiatShamirRng;
use ark_serialize::{CanonicalDeserialize, CanonicalSerialize};
use ark_std::UniformRand;
use digest::Digest;
use std::ops::Mul;
use crate::to_bytes;

#[derive(Copy, Clone, CanonicalDeserialize, CanonicalSerialize, Debug, PartialEq, Eq)]
pub struct Proof<C>
where
    C: CurveGroup,
{
    pub random_commit: C,
    pub opening: C::ScalarField,
}

impl<C: CurveGroup> Proof<C> {
    pub fn verify<D: Digest>(
        &self,
        pp: &Parameters<C>,
        statement: &Statement<C>,
        fs_rng: &mut FiatShamirRng<D>,
    ) -> Result<(), CryptoError> {
        fs_rng.absorb(&to_bytes![
            b"schnorr_identity",
            pp,
            statement,
            &self.random_commit
        ]?);

        let c = C::ScalarField::rand(fs_rng);

        if pp.mul(self.opening) + statement.mul(c) != self.random_commit {
            return Err(CryptoError::ProofVerificationError(String::from(
                "Schnorr Identification",
            )));
        }

        Ok(())
    }
}

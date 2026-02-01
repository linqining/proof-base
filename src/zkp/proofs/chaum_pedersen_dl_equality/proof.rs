use crate::error::CryptoError;

use super::{Parameters, Statement};

use ark_ec::{ CurveGroup};
use ark_marlin::rng::FiatShamirRng;
use ark_serialize::{CanonicalDeserialize, CanonicalSerialize};
use ark_std::UniformRand;
use digest::Digest;
use crate::to_bytes;
use std::ops::Mul;

#[derive(CanonicalDeserialize, CanonicalSerialize,Debug,Clone,Copy)]
pub struct Proof<C>
where
    C: CurveGroup,
{
    pub a: C,
    pub b: C,
    pub r: C::ScalarField,
}

impl<C: CurveGroup> Proof<C> {
    pub fn verify<D: Digest>(
        &self,
        parameters: &Parameters<C>,
        statement: &Statement<C>,
        fs_rng: &mut FiatShamirRng<D>,
    ) -> Result<(), CryptoError> {
        fs_rng.absorb(&to_bytes![
            b"chaum_pedersen",
            parameters.g,
            parameters.h,
            statement.0,
            statement.1
        ]?);
        fs_rng.absorb(&to_bytes![&self.a, &self.b]?);

        let c = C::ScalarField::rand(fs_rng);

        // g * r ==? a + x*c
        if parameters.g.mul(self.r) != self.a + statement.0.mul(c) {
            return Err(CryptoError::ProofVerificationError(String::from(
                "Chaum-Pedersen",
            )));
        }

        // h * r ==? b + y*c
        if parameters.h.mul(self.r) != self.b + statement.1.mul(c) {
            return Err(CryptoError::ProofVerificationError(String::from(
                "Chaum-Pedersen",
            )));
        }

        Ok(())
    }
}

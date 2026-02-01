use crate::error::CryptoError;

use super::proof::Proof;
use super::{Parameters, Statement, Witness};

use ark_ec::{CurveGroup};
use ark_marlin::rng::FiatShamirRng;
use ark_std::{rand::Rng, UniformRand};
use digest::Digest;

use std::marker::PhantomData;
use std::ops::Mul;
use ark_serialize::CanonicalSerialize;
use crate::to_bytes;

pub struct Prover<C>
where
    C: CurveGroup,
{
    phantom: PhantomData<C>,
}

impl<C> Prover<C>
where
    C: CurveGroup,
{
    pub fn create_proof<R: Rng, D: Digest>(
        rng: &mut R,
        parameters: &Parameters<C>,
        statement: &Statement<C>,
        witness: &Witness<C>,
        fs_rng: &mut FiatShamirRng<D>,
    ) -> Result<Proof<C>, CryptoError> {
        fs_rng.absorb(
            &to_bytes![
                b"chaum_pedersen",
                parameters.g,
                parameters.h,
                statement.0,
                statement.1
            ]?,
        );

        let omega = C::ScalarField::rand(rng);
        let a = parameters.g.mul(omega);
        let b = parameters.h.mul(omega);

        fs_rng.absorb(&to_bytes![a, b]?);

        let c = C::ScalarField::rand(fs_rng);

        let r = omega + c * *witness;

        Ok(Proof { a, b, r })
    }
}

use crate::error::CryptoError;
use ark_serialize::CanonicalSerialize;
use super::{proof::Proof, Parameters, Statement, Witness};

use ark_ec::{CurveGroup};
use ark_marlin::rng::FiatShamirRng;
use ark_std::rand::Rng;
use ark_std::UniformRand;
use digest::Digest;

use std::marker::PhantomData;
use std::ops::Mul;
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
        pp: &Parameters<C>,
        statement: &Statement<C>,
        witness: &Witness<C>,
        fs_rng: &mut FiatShamirRng<D>,
    ) -> Result<Proof<C>, CryptoError> {
        let random = C::ScalarField::rand(rng);

        let random_commit: C = pp.mul(random);

        fs_rng.absorb(&to_bytes![
            b"schnorr_identity",
            pp,
            statement,
            random_commit
        ]?);

        let c = C::ScalarField::rand(fs_rng);

        let opening = random - c * *witness;

        Ok(Proof {
            random_commit,
            opening,
        })
    }
}

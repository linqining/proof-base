use crate::error::CryptoError;
use crate::vector_commitment::HomomorphicCommitmentScheme;
use ark_std::Zero;



use ark_ec::{CurveGroup, AffineRepr, VariableBaseMSM};
// use ark_ff::{PrimeField};
use ark_serialize::{CanonicalDeserialize, CanonicalSerialize};
use ark_std::{
    // io::{Read, Write},
    marker::PhantomData,
};
use rand::Rng;

pub mod arithmetic_definitions;
mod tests;


// 为什么要实现CurveGroup
// 佩德森承诺的数学基础建立在群论和离散对数问题之上，我们这里基于椭圆曲线实现
// Pedersen承诺 生成的commitment 一定在椭圆曲线上
#[derive(Clone, Copy, Debug, PartialEq, CanonicalSerialize, CanonicalDeserialize)]
pub struct Commitment<C: CurveGroup>(pub C::Affine);

impl<C: CurveGroup> Zero for Commitment<C> {
    fn zero() -> Self {
        Self(C::Affine::zero())
    }

    fn is_zero(&self) -> bool {
        self.0.is_zero()
    }
}
impl<C: CurveGroup> std::ops::Add for Commitment<C> {
    type Output = Self;
    fn add(self, _rhs: Self) -> Self {
        Self((self.0 + _rhs.0).into())
    }
}

impl<C: CurveGroup> std::ops::Mul<C::ScalarField> for Commitment<C> {
    type Output = Self;
    fn mul(self, x: C::ScalarField) -> Self::Output {
        Self(self.0.mul(x).into_affine())
    }
}

// 功能的具体实现

// pedersen commitment 的具体实现
pub struct PedersenCommitment<C: CurveGroup> {
    _curve: PhantomData<C>,
}

#[derive(Clone, CanonicalSerialize, CanonicalDeserialize, Debug)]
pub struct CommitKey<C: CurveGroup> {
    g: Vec<C::Affine>,
    h: C::Affine,
}

impl<C: CurveGroup> CommitKey<C> {
    pub fn new(g: Vec<C::Affine>, h: C::Affine) -> Self {
        Self { g, h }
    }
}


impl<C: CurveGroup> HomomorphicCommitmentScheme<C::ScalarField> for PedersenCommitment<C> {
    type CommitKey = CommitKey<C>;
    type Commitment = Commitment<C>;

    fn setup<R: Rng>(public_randomess: &mut R, len: usize) -> CommitKey<C> {
        let mut g = Vec::with_capacity(len);
        for _ in 0..len {
            g.push(C::rand(public_randomess).into_affine());
        }
        let h = C::rand(public_randomess).into_affine();
        CommitKey::<C> { g, h }
    }

    fn commit(
        commit_key: &CommitKey<C>,
        x: &Vec<C::ScalarField>,
        r: C::ScalarField,
    ) -> Result<Self::Commitment, CryptoError> {
        if x.len() > commit_key.g.len() {
            let name = String::from_utf8(b"Pedersen Length Mismatch".to_vec()).unwrap();
            return Err(CryptoError::CommitmentLengthError(
                name,
                x.len(),
                commit_key.g.len(),
            ));
        }
        let scalars = [&[r], x.as_slice()]
            .concat()
            .into_iter()
            // .map(|x| x.into_repr())
            .collect::<Vec<_>>();

        let bases = [&[commit_key.h], &commit_key.g[0..x.len()]].concat();

        match <C as VariableBaseMSM>::msm(&bases, &scalars) {
            Ok(result) => Ok(Commitment(result.into_affine())),
            Err(_) => {
                let name = String::from_utf8(b"Pedersen MSM err".to_vec()).unwrap();
                Err(CryptoError::CommitmentLengthError(
                    name,
                    x.len(),
                    commit_key.g.len(),
                ))
            }
        }
    }
}

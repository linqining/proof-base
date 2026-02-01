use ark_serialize::{CanonicalDeserialize, CanonicalSerialize};
pub mod pedersen;
use ark_ff::{Field, Zero};
use rand::Rng;
use crate::error::CryptoError;
use std::ops;
use std::iter::Sum;






// TODO: 这个是通用定义，不应该放在pedersen里面
// 既然是同态commit，期待实现加法和乘法的同态特性
// 这里通过约束Field，从而满足同态
pub trait HomomorphicCommitmentScheme<Scalar: Field> {
    type CommitKey: Clone + CanonicalSerialize + CanonicalDeserialize ;

    /// Represent a ciphertext from a generic homomorphic encryption scheme. To manifest the homomorphic
    /// property of the scheme, we require that some arithmetic operations (add and multiply by scalar) are implemented.
    type Commitment: PartialEq
    + Copy
    + ops::Add
    + ops::Mul<Scalar, Output = Self::Commitment>
    + CanonicalSerialize
    + CanonicalDeserialize
    + Zero
    + Sum;

    /// Generate a commit key using the provided length
    fn setup<R: Rng>(public_randomess: &mut R, len: usize) -> Self::CommitKey;

    /// Commit to a vector of scalars using the commit key
    fn commit(
        commit_key: &Self::CommitKey,
        x: &Vec<Scalar>,
        r: Scalar,
    ) -> Result<Self::Commitment, CryptoError>;
}



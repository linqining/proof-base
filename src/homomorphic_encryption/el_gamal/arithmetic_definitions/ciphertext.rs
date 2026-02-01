use super::super::Ciphertext;
use ark_ec::{AffineRepr, CurveGroup};
use ark_std::{UniformRand, Zero};
use rand::Rng;
use std::ops::Mul;

impl<C: CurveGroup> std::ops::Add<Ciphertext<C>> for Ciphertext<C> {
    type Output = Self;

    fn add(self, _rhs: Self) -> Self {
        Self((self.0 + _rhs.0).into(), (self.1 + _rhs.1).into())
    }
}

impl<C: CurveGroup> Mul<C::ScalarField> for Ciphertext<C> {
    type Output = Self;
    fn mul(self, x: C::ScalarField) -> Self::Output {
        Self(self.0.mul(x).into_affine(), self.1.mul(x).into_affine())
    }
}

impl<C: CurveGroup> std::iter::Sum for Ciphertext<C> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::zero(), |a, b| a + b)
    }
}

impl<C: CurveGroup> Zero for Ciphertext<C> {
    fn zero() -> Self {
        Self(C::Affine::zero(), C::Affine::zero())
    }

    fn is_zero(&self) -> bool {
        *self == Self(C::Affine::zero(), C::Affine::zero())
    }
}

impl<C: CurveGroup> UniformRand for Ciphertext<C> {
    fn rand<R: Rng + ?Sized>(rng: &mut R) -> Self {
        let c0 = C::rand(rng).into_affine();
        let c1 = C::rand(rng).into_affine();

        Self(c0, c1)
    }
}

#[cfg(test)]
mod test {

    use super::*;
    use ark_serialize::{CanonicalDeserialize, CanonicalSerialize, Compress, Validate};
    use ark_std::UniformRand;
    use rand::thread_rng;
    use ark_bls12_381::G1Projective;

    #[test]
    fn serialize_unserialize_test() {
        let mut rng = thread_rng();
        let c0 = G1Projective::rand(&mut rng).into_affine();
        let c1 = G1Projective::rand(&mut rng).into_affine();

        let cipher = Ciphertext::<G1Projective>(c0, c1);

        let mut serialized = vec![0; cipher.serialized_size(Compress::Yes)];
        cipher.serialize_with_mode(&mut serialized[..],Compress::Yes).unwrap();
        println!("{:?}", serialized.as_slice());
       let deserialized = Ciphertext::<G1Projective>::deserialize_with_mode(&serialized[..], Compress::Yes, Validate::Yes).unwrap();
        assert_eq!(cipher, deserialized);
    }
}

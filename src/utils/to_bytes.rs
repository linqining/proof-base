#[macro_export]
macro_rules! to_bytes {
    ($($x:expr),*) => ({
        let mut buf = vec![];
        $(
            $x.serialize_compressed(&mut buf).map_err(|e| crate::error::CryptoError::ProofVerificationError(e.to_string()))?;
        )*
        Ok(buf)
    })
}
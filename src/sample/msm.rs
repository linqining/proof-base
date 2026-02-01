use ark_bls12_381::{Fr, G1Affine, G1Projective};
use ark_ec::VariableBaseMSM;
use ark_std::UniformRand;
use std::ops::Mul;

// n: 定义标量和点的数量
pub fn msm(n: u32) {
    // 初始化随机数生成器
    let mut rng = ark_std::rand::thread_rng();
    // 生成随机标量向量
    let scalars: Vec<Fr> = (0..n).map(|_| Fr::rand(&mut rng)).collect();

    // 生成随机点向量
    let points: Vec<G1Affine> = (0..n).map(|_| G1Affine::rand(&mut rng)).collect();

    // 使用 VariableBaseMSM 计算多标量乘法
    let result = <G1Projective as VariableBaseMSM>::msm(&points, &scalars)
        .expect("MSM computation failed");

    let raw_mul = points[0].mul(scalars[0]);
    // 输出结果（通常是一个椭圆曲线点）
    println!("MSM points: {:?}", points);
    println!("MSM scalars: {:?}", scalars);
    println!("MSM result: {}", result);
    println!("Raw mul result (first point): {}", raw_mul);
}


pub fn msm_pack( points: &Vec<Affine>,scalars: Vec<Fr> ) -> Vec<G1Affine> {
    VariableBaseMSM::msm(&points, &scalars)
        .expect("MSM computation failed")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ark_ec::CurveGroup;

    #[test]
    fn test_msm_correctness() {
        let n = 5;
        let mut rng = ark_std::rand::thread_rng();
        
        let scalars: Vec<Fr> = (0..n).map(|_| Fr::rand(&mut rng)).collect();
        let points: Vec<G1Affine> = (0..n).map(|_| G1Affine::rand(&mut rng)).collect();

        // MSM computation
        let msm_result = <G1Projective as VariableBaseMSM>::msm(&points, &scalars)
            .expect("MSM computation failed");

        // Naive computation for verification
        let mut naive_result = G1Projective::zero();
        for (p, s) in points.iter().zip(scalars.iter()) {
            naive_result += p.mul(s);
        }
        println!("MSM result: {}", msm_result);
        println!("Native result: {}", naive_result);
        assert_eq!(msm_result, naive_result, "MSM result should match naive computation");
    }
}

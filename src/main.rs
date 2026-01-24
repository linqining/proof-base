use ark_bls12_381::FrConfig;
use ark_ec::{ VariableBaseMSM};
use ark_ff::{Fp, MontBackend};
use ark_std::{UniformRand, Zero};

// 假设选用 BLS12-381 曲线和相关的群类型
// 请根据你的项目配置替换为实际使用的曲线和群类型，例如 `ark_bls12_381::G1Projective`
type G = ark_bls12_381::G1Projective; // 示例群类型
type Affine = ark_bls12_381::G1Affine;

fn main() {
    // 初始化随机数生成器
    let mut rng = ark_std::rand::thread_rng();

    // 定义标量和点的数量
    let n = 1000;

    // 生成随机标量向量
    let scalars:Vec<Fp<MontBackend<FrConfig, 4>, 4>>= (0..n).map(|_| ark_bls12_381::Fr::rand(&mut rng)).collect();

    // 生成随机点向量
    let points: Vec<Affine> = (0..n).map(|_| Affine::rand(&mut rng)).collect();

    // 使用 VariableBaseMSM 计算多标量乘法
    let result = <G as VariableBaseMSM>::msm(&points, &scalars)
        .expect("MSM computation failed");

    // 输出结果（通常是一个椭圆曲线点）
    println!("MSM result: {}", result);
}
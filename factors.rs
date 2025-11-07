use std::time::Instant;

fn main() {
    let k: u64 = 4325;
    let denom: u64 = 32767;
    let base: u64 = 48000;

    let goal = k as f64 / denom as f64;
    let divisors: Vec<_> = (1..=base/2)
        .filter(|&x| base % x == 0)
        .collect();

    println!("{:?}", divisors);

    // let start = Instant::now();
    // let min = (1..=base)
    //     .flat_map(|i|
    //         divisors.iter()
    //             .skip_while(move |&&x| x < i)
    //             .map(move |&x| (i, x, (goal - (i as f64 / x as f64)).abs()))
    //     )
    //     .min_by(|&(_, _, r1), &(_, _, r2)| r1.partial_cmp(&r2).unwrap())
    //     .unwrap();

    // println!("Time taken: {:?}", start.elapsed());
    // println!("{k}/{denom} ≈ {}/{}, Δ = {:.6e}", min.0, min.1, min.2);

    let start = Instant::now();
    let min2 = divisors.iter()
        .flat_map(|&div|
            (1..=div).map(move |i| (i, div, (goal - i as f64 / div as f64).abs())))
        .min_by(|&(_, _, r1), &(_, _, r2)| r1.partial_cmp(&r2).unwrap())
        .unwrap();

    println!("Time taken: {:?}", start.elapsed());
    println!("{k}/{denom} ≈ {}/{}, Δ = {:.6e}", min2.0, min2.1, min2.2);
}


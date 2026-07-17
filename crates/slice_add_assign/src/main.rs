use std::time::Instant;

fn main() {
    let mut args = std::env::args();

    args.next().expect("Program name is always provided");

    let name = args.next().expect("Expect a name of crate as input");

    match name.as_str() {
        // "tokio" => test_tokio(),
        "rayon" => test_rayon(),
        "micropool" => test_micropool(),
        "chili" => test_chili(),
        "single_thread" => test_single_thread(),
        _ => println!("Not supported: {}", name),
    }
}

const N_ITER: usize = 1000;
const N_ELEMENT: usize = 1000000;

fn workload(x: &mut u8) {
    *x = x.wrapping_add(1);
}

fn test_rayon() {
    use rayon::iter::*;

    let mut array = vec![0u8; N_ELEMENT];

    let t = Instant::now();

    for _ in 0..N_ITER {
        array.par_iter_mut().for_each(workload);
    }

    println!("{:?}", t.elapsed());
}

fn test_micropool() {
    use micropool::iter::*;

    let mut array = vec![0u8; N_ELEMENT];

    let t = Instant::now();

    for _ in 0..N_ITER {
        array
            .par_iter_mut()
            .with_thread_pool(micropool::split_by_threads())
            .for_each(workload);
    }

    println!("{:?}", t.elapsed());
}

fn test_chili() {
    use par_iter::iter::*;

    chili::ThreadPool::new().set_global().unwrap();
    let mut array = vec![0u8; N_ELEMENT];

    let t = Instant::now();

    for _ in 0..N_ITER {
        array.par_iter_mut().for_each(workload);
    }

    println!("{:?}", t.elapsed());
}

fn test_single_thread() {
    let mut array = vec![0u8; N_ELEMENT];

    let t = Instant::now();
    for _ in 0..N_ITER {
        array.iter_mut().for_each(workload);
    }
    println!("{:?}", t.elapsed());
}

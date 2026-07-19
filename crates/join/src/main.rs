use std::time::Instant;

fn main() {
    let mut args = std::env::args();

    args.next().expect("Program name is always provided");

    let name = args.next().expect("Expect a name of crate as input");

    match name.as_str() {
        "tokio" => test_tokio(),
        "rayon" => test_rayon(),
        "micropool" => test_micropool(),
        "chili" => test_chili(),
        "chili_par_core" => test_chili_par_core(),
        "single_thread" => test_single_thread(),
        _ => println!("Not supported: {}", name),
    }
}

const N_ITER: usize = 1e7 as usize;

fn test_tokio() {
    let rt = tokio::runtime::Runtime::new().unwrap();

    let join_handle = rt.spawn(async {
        let t1 = Instant::now();

        for _ in 0..N_ITER {
            let task1 = tokio::spawn(async {});
            let task2 = tokio::spawn(async {});

            task1.await.unwrap();
            task2.await.unwrap();
        }

        println!("{:?}", t1.elapsed());
    });

    rt.block_on(join_handle).unwrap();
}

fn test_rayon() {
    let t1 = Instant::now();

    for _ in 0..N_ITER {
        rayon::join(|| {}, || {});
    }

    println!("{:?}", t1.elapsed());
}

fn test_micropool() {
    let t1 = Instant::now();

    for _ in 0..N_ITER {
        micropool::join(|| {}, || {});
    }

    println!("{:?}", t1.elapsed());
}

fn test_chili() {
    let mut s = chili::ThreadPool::global().scope();

    let t1 = Instant::now();

    for _ in 0..N_ITER {
        s.join(|_| {}, |_| {});
    }

    println!("{:?}", t1.elapsed());
}

fn test_chili_par_core() {
    // test on chili but do not have local Scope

    let t1 = Instant::now();

    for _ in 0..N_ITER {
        par_core::join(|| {}, || {});
    }

    println!("{:?}", t1.elapsed());
}

fn test_single_thread() {
    let t1 = Instant::now();

    #[inline(never)]
    fn join<R1, R2>(f1: impl FnOnce() -> R1, f2: impl FnOnce() -> R2) -> (R1, R2) {
        (f1(), f2())
    }

    for _ in 0..N_ITER {
        join(core::hint::black_box(|| {}), core::hint::black_box(|| {}));
    }

    println!("{:?}", t1.elapsed());
}

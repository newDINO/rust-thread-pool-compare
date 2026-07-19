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
        "chili_linear" => test_chili_linear(),
        "chili_par_iter" => test_chili_par_iter(),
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
    use chili::Scope;

    let mut array = vec![0u8; N_ELEMENT];

    let mut scope = Scope::global();

    let splits = std::thread::available_parallelism().unwrap().get();

    let t = Instant::now();
    for _ in 0..N_ITER {
        dispatch(&mut scope, &mut array, splits);
    }
    println!("{:?}", t.elapsed());

    fn dispatch(scope: &mut Scope, slice: &mut [u8], splits: usize) {
        if splits == 0 {
            slice.iter_mut().for_each(workload);
        } else {
            let splits = splits / 2;
            let (left, right) = slice.split_at_mut(slice.len() / 2);
            scope.join(
                |scope| dispatch(scope, left, splits),
                |scope| dispatch(scope, right, splits),
            );
        }
    }
}

fn test_chili_linear() {
    use chili::Scope;

    let mut array = vec![0u8; N_ELEMENT];

    let mut scope = Scope::global();

    let num_threads = std::thread::available_parallelism().unwrap().get();

    let chunk_size = array.len() / num_threads;

    let t = Instant::now();
    for _ in 0..N_ITER {
        dispatch(&mut scope, &mut array, chunk_size);
    }
    println!("{:?}", t.elapsed());

    fn dispatch(scope: &mut Scope, slice: &mut [u8], chunk_size: usize) {
        if let Some((left, right)) = slice.split_at_mut_checked(chunk_size) {
            scope.join(
                |_| left.iter_mut().for_each(workload),
                |scope| dispatch(scope, right, chunk_size),
            );
        } else {
            slice.iter_mut().for_each(workload);
        }
    }
}

fn test_chili_par_iter() {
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

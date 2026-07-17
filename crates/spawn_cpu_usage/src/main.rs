use std::time::Duration;

fn main() {
    let mut args = std::env::args();

    args.next().expect("Program name is always provided");

    let name = args.next().expect("Expect a name of crate as input");

    let dt = Duration::from_millis(1);

    match name.as_str() {
        "tokio" => test_tokio(dt),
        "rayon" => test_rayon(dt),
        "micropool" => test_micropool(dt),
        _ => println!("Not supported: {}", name),
    }
}

fn test_tokio(dt: Duration) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    loop {
        rt.spawn(async {});

        std::thread::sleep(dt);
    }
}

fn test_rayon(dt: Duration) {
    loop {
        rayon::spawn(|| {});

        std::thread::sleep(dt);
    }
}

fn test_micropool(dt: Duration) {
    loop {
        micropool::spawn_owned(|| {});
        std::thread::sleep(dt);
    }
}

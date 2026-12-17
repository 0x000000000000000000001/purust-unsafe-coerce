pub fn scenario() -> i64 {
    std::env::args()
        .nth(1)
        .unwrap_or_else(|| "0".to_owned())
        .parse()
        .expect("integer test scenario")
}

pub fn hide<T>(value: T) -> T {
    value
}

pub fn callBoundary<A, B>(function: impl Fn(A) -> B, value: A) -> B {
    function(value)
}

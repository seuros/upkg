use std::future::Future;
use std::hash::{BuildHasher, RandomState};
use std::num::NonZeroU8;
use std::time::Duration;

use chrono_machines::{Exponential, Retry, Strategy};

pub enum Hold {
    Backoff,
    For(Duration),
    GiveUp,
}

pub const fn doubling(base: Duration, max: Duration, jitter: f64, attempts: u8) -> Retry {
    let Some(shape) = Exponential::new(base, 2.0, max, jitter) else {
        panic!("an invalid backoff");
    };
    Retry::new(Strategy::Exponential(shape), NonZeroU8::new(attempts))
}

pub async fn retrying<T, E, Fut>(
    mut retry: Retry,
    mut attempt: impl FnMut() -> Fut,
    mut hold: impl FnMut(&E) -> Hold,
    mut notify: impl FnMut(Duration, u8),
) -> Result<T, E>
where
    Fut: Future<Output = Result<T, E>>,
{
    let draws = RandomState::new();
    loop {
        let error = match attempt().await {
            Ok(value) => return Ok(value),
            Err(error) => error,
        };
        let delay = match hold(&error) {
            Hold::Backoff => retry.failed(draws.hash_one(retry.failures())),
            Hold::For(delay) => retry.hinted(delay),
            Hold::GiveUp => return Err(error),
        };
        let Ok(delay) = delay else {
            return Err(error);
        };
        notify(delay, retry.failures());
        tokio::time::sleep(delay).await;
    }
}

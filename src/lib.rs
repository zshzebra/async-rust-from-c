use std::cell::UnsafeCell;
use std::future::Future;
use std::mem::MaybeUninit;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use embassy_executor::raw::Executor;

struct SyncExecutor(UnsafeCell<MaybeUninit<Executor>>);
unsafe impl Sync for SyncExecutor {}

static EXECUTOR: SyncExecutor = SyncExecutor(UnsafeCell::new(MaybeUninit::uninit()));

#[unsafe(export_name = "__pender")]
fn pender(_context: *mut ()) {}

struct Timer {
    deadline: Instant,
}

impl Timer {
    fn after(duration: Duration) -> Self {
        Self {
            deadline: Instant::now() + duration,
        }
    }
}

impl Future for Timer {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if Instant::now() >= self.deadline {
            Poll::Ready(())
        } else {
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[embassy_executor::task]
async fn task_a() {
    let mut count: u32 = 0;
    loop {
        println!("task_a tick {count}");
        count += 1;
        Timer::after(Duration::from_secs(1)).await;
    }
}

#[embassy_executor::task]
async fn task_b() {
    let mut count: u32 = 0;
    loop {
        println!("task_b tick {count}");
        count += 1;
        Timer::after(Duration::from_secs(3)).await;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_init() {
    unsafe {
        let ptr = EXECUTOR.0.get();
        (*ptr).write(Executor::new(std::ptr::null_mut()));
        let executor: &'static Executor = (*ptr).assume_init_ref();
        let spawner = executor.spawner();
        spawner.must_spawn(task_a());
        spawner.must_spawn(task_b());
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_poll() {
    unsafe {
        let executor: &'static Executor = (*EXECUTOR.0.get()).assume_init_ref();
        executor.poll();
    }
}

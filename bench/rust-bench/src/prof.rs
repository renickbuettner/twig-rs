//! Optional SIGPROF sampling profiler (feature `prof`, x86_64 Linux only), used because
//! `perf` is not permitted on the benchmark host. Build with `RUSTFLAGS="-C force-frame-pointers=yes"`;
//! raw stacks are written to the file given by `PROF_OUT` (one sample per line, hex addresses).

use std::sync::atomic::{AtomicUsize, Ordering};

const DEPTH: usize = 48;
const MAX: usize = 200_000;
static COUNT: AtomicUsize = AtomicUsize::new(0);
static mut STACKS: [[usize; DEPTH]; MAX] = [[0; DEPTH]; MAX];

extern "C" fn handler(_sig: i32, _info: *mut libc::siginfo_t, ctx: *mut libc::c_void) {
    let i = COUNT.fetch_add(1, Ordering::Relaxed);
    if i >= MAX {
        return;
    }
    unsafe {
        let uc = ctx as *mut libc::ucontext_t;
        let g = &(*uc).uc_mcontext.gregs;
        let mut rip = g[libc::REG_RIP as usize] as usize;
        let mut rbp = g[libc::REG_RBP as usize] as usize;
        let slot = &mut (*std::ptr::addr_of_mut!(STACKS))[i];
        let mut d = 0;
        while d < DEPTH && rip != 0 {
            slot[d] = rip;
            d += 1;
            if rbp == 0 || rbp % 8 != 0 {
                break;
            }
            let next_rbp = *(rbp as *const usize);
            rip = *((rbp + 8) as *const usize);
            if next_rbp <= rbp {
                break;
            }
            rbp = next_rbp;
        }
    }
}

pub fn start() {
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_sigaction = handler as usize;
        sa.sa_flags = libc::SA_SIGINFO | libc::SA_RESTART;
        libc::sigaction(libc::SIGPROF, &sa, std::ptr::null_mut());
        let tv = libc::timeval {
            tv_sec: 0,
            tv_usec: 500,
        };
        let it = libc::itimerval {
            it_interval: tv,
            it_value: tv,
        };
        libc::setitimer(libc::ITIMER_PROF, &it, std::ptr::null_mut());
    }
}

pub fn finish() {
    unsafe {
        let it: libc::itimerval = std::mem::zeroed();
        libc::setitimer(libc::ITIMER_PROF, &it, std::ptr::null_mut());
    }
    let Ok(path) = std::env::var("PROF_OUT") else {
        return;
    };
    let n = COUNT.load(Ordering::Relaxed).min(MAX);
    let mut out = String::new();
    let base = std::fs::read_to_string("/proc/self/maps")
        .ok()
        .and_then(|m| {
            m.lines()
                .next()
                .map(|l| l.split('-').next().unwrap_or("0").to_owned())
        })
        .unwrap_or_default();
    out.push_str(&format!("base {base}\n"));
    for i in 0..n {
        let s = unsafe { &(*std::ptr::addr_of!(STACKS))[i] };
        let line: Vec<String> = s
            .iter()
            .take_while(|a| **a != 0)
            .map(|a| format!("{a:x}"))
            .collect();
        out.push_str(&line.join(" "));
        out.push('\n');
    }
    let _ = std::fs::write(path, out);
}

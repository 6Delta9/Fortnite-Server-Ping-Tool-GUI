use crate::model::{LOCATIONS, ProbeSample, TestPreset};
use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

const PROBE_INTERVAL: Duration = Duration::from_millis(500);
const PROBE_TIMEOUT_MS: u32 = 2_000;
const EVENT_CHANNEL_CAPACITY: usize = 512;

#[derive(Debug)]
pub enum WorkerEvent {
    Resolved {
        run_id: u64,
        index: usize,
        ip: String,
    },
    Probe {
        run_id: u64,
        index: usize,
        sample: ProbeSample,
    },
    Failed {
        run_id: u64,
        index: usize,
        message: String,
    },
    Finished {
        run_id: u64,
        index: usize,
        stopped: bool,
    },
}

/// Manages background ICMP worker threads with run-generation isolation and clean cancellation.
pub struct PingCoordinator {
    tx: SyncSender<WorkerEvent>,
    rx: Receiver<WorkerEvent>,
    next_run_id: u64,
    active_run_id: u64,
    active_stop: Arc<AtomicBool>,
    active_workers: usize,
    completed_workers: usize,
    probes_per_location: u8,
    completed_probes: usize,
    total_probes: usize,
    probes_seen: [u8; LOCATIONS.len()],
    stopping: bool,
}

impl Default for PingCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

impl PingCoordinator {
    #[must_use]
    pub fn new() -> Self {
        let (tx, rx) = mpsc::sync_channel(EVENT_CHANNEL_CAPACITY);
        Self {
            tx,
            rx,
            next_run_id: 1,
            active_run_id: 0,
            active_stop: Arc::new(AtomicBool::new(false)),
            active_workers: 0,
            completed_workers: 0,
            probes_per_location: TestPreset::Quick.probes(),
            completed_probes: 0,
            total_probes: 0,
            probes_seen: [0; LOCATIONS.len()],
            stopping: false,
        }
    }

    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.active_workers > self.completed_workers
    }

    #[must_use]
    pub const fn is_stopping(&self) -> bool {
        self.stopping
    }

    #[must_use]
    pub const fn progress(&self) -> (usize, usize) {
        (self.completed_workers, self.active_workers)
    }

    #[must_use]
    pub const fn probe_progress(&self) -> (usize, usize) {
        (self.completed_probes, self.total_probes)
    }

    #[must_use]
    pub const fn probes_per_location(&self) -> u8 {
        self.probes_per_location
    }

    /// Cancels any previous run and starts a fresh ping run for `indices` (deduplicated).
    /// Returns the new monotonic `run_id`, or `None` if no valid indices were provided.
    pub fn start_run(&mut self, indices: &[usize], probes_per_location: u8) -> Option<u64> {
        let mut unique: Vec<usize> = Vec::with_capacity(indices.len());
        for &idx in indices {
            if idx < LOCATIONS.len() && !unique.contains(&idx) {
                unique.push(idx);
            }
        }
        if unique.is_empty() {
            return None;
        }
        // Cancel any lingering previous run so its threads wind down promptly.
        self.active_stop.store(true, Ordering::Relaxed);

        let probes = probes_per_location.max(1);
        let run_id = self.next_run_id;
        self.next_run_id = self.next_run_id.saturating_add(1);
        self.active_run_id = run_id;
        self.active_stop = Arc::new(AtomicBool::new(false));
        self.active_workers = unique.len();
        self.completed_workers = 0;
        self.probes_per_location = probes;
        self.completed_probes = 0;
        self.total_probes = unique.len() * usize::from(probes);
        self.probes_seen = [0; LOCATIONS.len()];
        self.stopping = false;

        for (ordinal, index) in unique.into_iter().enumerate() {
            let tx = self.tx.clone();
            let stop = Arc::clone(&self.active_stop);
            thread::spawn(move || run_location(run_id, index, ordinal, probes, &tx, &stop));
        }
        Some(run_id)
    }

    pub fn request_stop(&mut self) {
        if self.is_running() && !self.stopping {
            self.stopping = true;
            self.active_stop.store(true, Ordering::Relaxed);
        }
    }

    /// Drains all pending events belonging to the active run, discarding stale events.
    pub fn drain_events(&mut self, mut on_event: impl FnMut(WorkerEvent)) {
        while let Ok(event) = self.rx.try_recv() {
            let event_run_id = match &event {
                WorkerEvent::Resolved { run_id, .. }
                | WorkerEvent::Probe { run_id, .. }
                | WorkerEvent::Failed { run_id, .. }
                | WorkerEvent::Finished { run_id, .. } => *run_id,
            };
            if event_run_id != self.active_run_id {
                continue;
            }
            match event {
                WorkerEvent::Probe { index, .. } => {
                    if let Some(seen) = self.probes_seen.get_mut(index) {
                        *seen = seen.saturating_add(1).min(self.probes_per_location);
                    }
                    self.completed_probes = self
                        .completed_probes
                        .saturating_add(1)
                        .min(self.total_probes);
                }
                WorkerEvent::Finished { index, .. } => {
                    if let Some(seen) = self.probes_seen.get_mut(index) {
                        let remaining = self.probes_per_location.saturating_sub(*seen);
                        *seen = self.probes_per_location;
                        self.completed_probes = self
                            .completed_probes
                            .saturating_add(usize::from(remaining))
                            .min(self.total_probes);
                    }
                    self.completed_workers = self.completed_workers.saturating_add(1);
                    if self.completed_workers >= self.active_workers {
                        self.stopping = false;
                    }
                }
                WorkerEvent::Resolved { .. } | WorkerEvent::Failed { .. } => {}
            }
            on_event(event);
        }
    }
}

fn run_location(
    run_id: u64,
    index: usize,
    ordinal: usize,
    probes_per_location: u8,
    tx: &SyncSender<WorkerEvent>,
    stop: &AtomicBool,
) {
    let Some(location) = LOCATIONS.get(index) else {
        return;
    };
    if stop.load(Ordering::Relaxed) {
        let _ = tx.send(WorkerEvent::Finished {
            run_id,
            index,
            stopped: true,
        });
        return;
    }

    // Small stagger avoids bursting all DNS + ICMP packets simultaneously on tick 0.
    let stagger_ms = (ordinal as u64).min(16) * 35;
    interruptible_sleep(Duration::from_millis(stagger_ms), stop);
    if stop.load(Ordering::Relaxed) {
        let _ = tx.send(WorkerEvent::Finished {
            run_id,
            index,
            stopped: true,
        });
        return;
    }

    let Some(address) = resolve_ipv4(location.host) else {
        let _ = tx.send(WorkerEvent::Failed {
            run_id,
            index,
            message: "Could not resolve hostname to an IPv4 address.".to_owned(),
        });
        let _ = tx.send(WorkerEvent::Finished {
            run_id,
            index,
            stopped: false,
        });
        return;
    };

    let _ = tx.send(WorkerEvent::Resolved {
        run_id,
        index,
        ip: address.to_string(),
    });

    let mut pinger = match IcmpPinger::new() {
        Ok(pinger) => pinger,
        Err(message) => {
            let _ = tx.send(WorkerEvent::Failed {
                run_id,
                index,
                message,
            });
            let _ = tx.send(WorkerEvent::Finished {
                run_id,
                index,
                stopped: false,
            });
            return;
        }
    };

    let mut was_stopped = false;
    for probe in 0..probes_per_location {
        if stop.load(Ordering::Relaxed) {
            was_stopped = true;
            break;
        }
        let started = Instant::now();
        let sample = match pinger.send(address) {
            Some(ms) => ProbeSample::ReplyMs(ms),
            None => ProbeSample::Timeout,
        };
        let _ = tx.send(WorkerEvent::Probe {
            run_id,
            index,
            sample,
        });
        if probe + 1 < probes_per_location {
            let remaining = PROBE_INTERVAL.saturating_sub(started.elapsed());
            interruptible_sleep(remaining, stop);
        }
    }

    let _ = tx.send(WorkerEvent::Finished {
        run_id,
        index,
        stopped: was_stopped || stop.load(Ordering::Relaxed),
    });
}

fn resolve_ipv4(host: &str) -> Option<Ipv4Addr> {
    (host, 0)
        .to_socket_addrs()
        .ok()?
        .find_map(|addr| match addr.ip() {
            IpAddr::V4(ip) => Some(ip),
            IpAddr::V6(_) => None,
        })
}

fn interruptible_sleep(duration: Duration, stop: &AtomicBool) {
    let deadline = Instant::now() + duration;
    while !stop.load(Ordering::Relaxed) {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        thread::sleep(remaining.min(Duration::from_millis(35)));
    }
}

#[cfg(windows)]
struct IcmpPinger(isize);

#[cfg(windows)]
impl IcmpPinger {
    fn new() -> Result<Self, String> {
        // SAFETY: `IcmpCreateFile` takes no parameters and returns either a valid
        // Windows ICMP handle or INVALID_HANDLE_VALUE (-1) on failure.
        let handle = unsafe { IcmpCreateFile() };
        if handle == -1 {
            // SAFETY: `GetLastError` reads the calling thread's last Win32 error code.
            let code = unsafe { GetLastError() };
            Err(format!("Could not open Windows ICMP handle (error {code})."))
        } else {
            Ok(Self(handle))
        }
    }

    fn send(&mut self, address: Ipv4Addr) -> Option<u32> {
        const PAYLOAD: [u8; 12] = *b"FortnitePing";
        // 16 * 8 = 128 bytes, 8-byte aligned — comfortably holds IpEchoReply + payload +
        // Windows' mandatory 8-byte ICMP error slack + 16-byte internal IO_STATUS_BLOCK on x64.
        const _: () = assert!(
            std::mem::size_of::<[u64; 16]>() >= std::mem::size_of::<IpEchoReply>() + PAYLOAD.len() + 24
        );
        const _: () = assert!(std::mem::align_of::<u64>() >= std::mem::align_of::<IpEchoReply>());

        let mut reply = [0u64; 16];
        let destination = u32::from_ne_bytes(address.octets());

        // SAFETY: `self.0` is a live handle opened by `IcmpCreateFile`; `PAYLOAD` is valid
        // for reads of `PAYLOAD.len()` bytes; `reply` is properly aligned and writable for
        // `size_of_val(&reply)` bytes, verified at compile time above.
        let received = unsafe {
            IcmpSendEcho(
                self.0,
                destination,
                PAYLOAD.as_ptr().cast(),
                PAYLOAD.len() as u16,
                std::ptr::null(),
                reply.as_mut_ptr().cast(),
                std::mem::size_of_val(&reply) as u32,
                PROBE_TIMEOUT_MS,
            )
        };
        if received == 0 {
            return None;
        }
        // SAFETY: `received > 0` guarantees Windows wrote at least one initialized
        // `IpEchoReply` at the start of `reply`, and `[u64; 16]` satisfies its alignment.
        let echo = unsafe { &*(reply.as_ptr().cast::<IpEchoReply>()) };
        (echo.status == 0).then_some(echo.round_trip_time)
    }
}

#[cfg(windows)]
impl Drop for IcmpPinger {
    fn drop(&mut self) {
        // SAFETY: `self.0` is a valid ICMP handle owned exclusively by this `IcmpPinger`
        // and is closed exactly once on drop.
        unsafe {
            IcmpCloseHandle(self.0);
        }
    }
}

#[cfg(windows)]
#[repr(C)]
struct IpOptionInformation {
    ttl: u8,
    tos: u8,
    flags: u8,
    options_size: u8,
    options_data: *mut u8,
}

#[cfg(windows)]
#[repr(C)]
struct IpEchoReply {
    address: u32,
    status: u32,
    round_trip_time: u32,
    data_size: u16,
    reserved: u16,
    data: *mut std::ffi::c_void,
    options: IpOptionInformation,
}

#[cfg(windows)]
#[link(name = "iphlpapi")]
unsafe extern "system" {
    fn IcmpCreateFile() -> isize;
    fn IcmpCloseHandle(icmp_handle: isize) -> i32;
    fn IcmpSendEcho(
        icmp_handle: isize,
        destination_address: u32,
        request_data: *const std::ffi::c_void,
        request_size: u16,
        request_options: *const IpOptionInformation,
        reply_buffer: *mut std::ffi::c_void,
        reply_size: u32,
        timeout: u32,
    ) -> u32;
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLastError() -> u32;
}

#[cfg(not(windows))]
struct IcmpPinger;

#[cfg(not(windows))]
impl IcmpPinger {
    fn new() -> Result<Self, String> {
        Err("This portable build targets Windows.".to_owned())
    }

    fn send(&mut self, _address: Ipv4Addr) -> Option<u32> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordinator_discards_stale_run_events() {
        let mut coord = PingCoordinator::new();
        coord.active_run_id = 2;
        coord.active_workers = 1;

        coord
            .tx
            .send(WorkerEvent::Probe {
                run_id: 1,
                index: 0,
                sample: ProbeSample::ReplyMs(42),
            })
            .unwrap();
        coord
            .tx
            .send(WorkerEvent::Probe {
                run_id: 2,
                index: 0,
                sample: ProbeSample::ReplyMs(19),
            })
            .unwrap();

        let mut received = Vec::new();
        coord.drain_events(|ev| {
            if let WorkerEvent::Probe { sample, .. } = ev {
                received.push(sample);
            }
        });
        assert_eq!(received, vec![ProbeSample::ReplyMs(19)]);
    }

    #[test]
    fn coordinator_ignores_empty_and_out_of_bounds_runs() {
        let mut coord = PingCoordinator::new();
        assert_eq!(coord.start_run(&[], 5), None);
        assert_eq!(coord.start_run(&[LOCATIONS.len() + 5], 5), None);
        assert!(!coord.is_running());
    }

    #[test]
    fn coordinator_stop_sets_stopping_flag_only_when_running() {
        let mut coord = PingCoordinator::new();
        coord.request_stop();
        assert!(!coord.is_stopping());

        coord.active_workers = 2;
        coord.completed_workers = 0;
        coord.request_stop();
        assert!(coord.is_stopping());
    }

    #[test]
    fn coordinator_probe_progress_tracks_probes_and_early_finish() {
        let mut coord = PingCoordinator::new();
        coord.active_run_id = 3;
        coord.active_workers = 2;
        coord.probes_per_location = 5;
        coord.total_probes = 10;

        coord
            .tx
            .send(WorkerEvent::Probe {
                run_id: 3,
                index: 0,
                sample: ProbeSample::ReplyMs(24),
            })
            .unwrap();
        coord
            .tx
            .send(WorkerEvent::Probe {
                run_id: 3,
                index: 0,
                sample: ProbeSample::ReplyMs(25),
            })
            .unwrap();
        coord
            .tx
            .send(WorkerEvent::Finished {
                run_id: 3,
                index: 1,
                stopped: false,
            })
            .unwrap();

        coord.drain_events(|_| {});
        assert_eq!(coord.probe_progress(), (7, 10));
        assert_eq!(coord.progress(), (1, 2));
    }
}

/*
    Each test run creates a fresh tokio runtime because reusing a single runtime
    across multiple MixnetClient/Tunnel lifecycles causes deadlocks. The Nym SDK's
    background tasks (retransmission, cover traffic, topology refresh) don't fully
    clean up after disconnect(), and creating a new MixnetClient while old tasks
    linger can freeze the runtime indefinitely — even tokio::time::timeout stops
    firing. Dropping the entire runtime between tests is the only reliable cleanup.

    See stress_test_deadlock.rs for the version that demonstrates this bug using a
    shared MixnetClient with open_stream() per test.
    

Sams test results.
2026-05-21T16:18:55.118045Z ERROR common/client-core/src/client/real_messages_control/real_traffic_stream.rs:301: failed to send mixnet packet due to closed channel (outside of shutdown!)
2026-05-21T16:18:55.120970Z  INFO smolmix/core/examples/udp_stress.rs:292: === UDP Summary ===
2026-05-21T16:18:55.121045Z  INFO smolmix/core/examples/udp_stress.rs:293: rate           sent     recv  success  sequence
2026-05-21T16:18:55.121074Z  INFO smolmix/core/examples/udp_stress.rs:295: 0.8              48       32    66.7%  ................................XXXXXXXXXXXXXXXX
2026-05-21T16:18:55.121104Z  INFO smolmix/core/examples/udp_stress.rs:295: 1.0              60       20    33.3%  ....................XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.121400Z  INFO smolmix/core/examples/udp_stress.rs:295: 1.1              66        0     0.0%  XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.121451Z  INFO smolmix/core/examples/udp_stress.rs:295: 1.2              72       67    93.1%  ...................................................................XXXXX
2026-05-21T16:18:55.121479Z  INFO smolmix/core/examples/udp_stress.rs:295: 1.3              78       52    66.7%  ....................................................XXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.121640Z  INFO smolmix/core/examples/udp_stress.rs:295: 1.4              84       49    58.3%  .................................................XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.121684Z  INFO smolmix/core/examples/udp_stress.rs:295: 1.5              90       72    80.0%  ........................................................................XXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.121719Z  INFO smolmix/core/examples/udp_stress.rs:295: 2.0             120        0     0.0%  XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.121747Z  INFO smolmix/core/examples/udp_stress.rs:295: 3.0             180       67    37.2%  ...................................................................XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.121774Z  INFO smolmix/core/examples/udp_stress.rs:295: 4.0             240       28    11.7%  ............................XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.121807Z  INFO smolmix/core/examples/udp_stress.rs:295: 7.0             420       71    16.9%  .......................................................................XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.121837Z  INFO smolmix/core/examples/udp_stress.rs:299: === TCP Summary ===
2026-05-21T16:18:55.121857Z  INFO smolmix/core/examples/udp_stress.rs:300: rate           sent     recv  success  sequence
2026-05-21T16:18:55.121879Z  INFO smolmix/core/examples/udp_stress.rs:302: 0.8               0        0     0.0%  
2026-05-21T16:18:55.121902Z  INFO smolmix/core/examples/udp_stress.rs:302: 1.0               0        0     0.0%  
2026-05-21T16:18:55.121925Z  INFO smolmix/core/examples/udp_stress.rs:302: 1.1              66        6     9.1%  ......XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.121947Z  INFO smolmix/core/examples/udp_stress.rs:302: 1.2              72       60    83.3%  ............................................................XXXXXXXXXXXX
2026-05-21T16:18:55.121972Z  INFO smolmix/core/examples/udp_stress.rs:302: 1.3              78       78   100.0%  ..............................................................................
2026-05-21T16:18:55.121998Z  INFO smolmix/core/examples/udp_stress.rs:302: 1.4              84       46    54.8%  ..............................................XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.122022Z  INFO smolmix/core/examples/udp_stress.rs:302: 1.5               0        0     0.0%  
2026-05-21T16:18:55.122047Z  INFO smolmix/core/examples/udp_stress.rs:302: 2.0             120        0     0.0%  XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.122074Z  INFO smolmix/core/examples/udp_stress.rs:302: 3.0             180        0     0.0%  XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.122103Z  INFO smolmix/core/examples/udp_stress.rs:302: 4.0             230        6     2.6%  ......XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.122131Z  INFO smolmix/core/examples/udp_stress.rs:302: 7.0             420       15     3.6%  ...............XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
2026-05-21T16:18:55.122161Z  INFO smolmix/core/examples/udp_stress.rs:306: === Bug Counters ===
2026-05-21T16:18:55.122181Z  INFO smolmix/core/examples/udp_stress.rs:307:   Tunnel build timeouts: 2
2026-05-21T16:18:55.122201Z  INFO smolmix/core/examples/udp_stress.rs:308:   Tunnel build errors:   0
2026-05-21T16:18:55.122221Z  INFO smolmix/core/examples/udp_stress.rs:309:   TCP connect timeouts:  9
2026-05-21T16:18:55.122245Z  INFO smolmix/core/examples/udp_stress.rs:310:   TCP connect errors:    0
*/

use smolmix::Tunnel;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tracing::info;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

#[derive(Default)]
struct BugCounters {
    tunnel_build_timeouts: u64,
    tunnel_build_errors: u64,
    tcp_connect_timeouts: u64,
    tcp_connect_errors: u64,
}

fn make_dns_query() -> Vec<u8> {
    let mut query = hickory_proto::op::Message::query();
    query.metadata.id = 1;
    query.metadata.recursion_desired = true;
    query.add_query(hickory_proto::op::Query::query(
        hickory_proto::rr::Name::from_ascii("nym.com.").unwrap(),
        hickory_proto::rr::RecordType::A,
    ));
    query.to_vec().unwrap()
}

fn format_seq(seq: &[bool]) -> String {
    seq.iter().map(|&b| if b { '.' } else { 'X' }).collect()
}

struct TestResult {
    rate: f64,
    sent: u64,
    received: u64,
    seq: Vec<bool>,
    bugs: BugCounters,
}

fn run_udp_test(rate: f64, duration_secs: u64) -> TestResult {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to create tokio runtime");

    let (sent, received, seq, bugs) = rt.block_on(async {
        use tokio::io::AsyncWriteExt;

        let target: std::net::SocketAddr = "1.1.1.1:53".parse().unwrap();
        let interval = std::time::Duration::from_secs_f64(1.0 / rate);
        let total = (rate * duration_secs as f64) as u64;
        let query_bytes = make_dns_query();
        let mut bugs = BugCounters::default();

        info!("--- UDP {rate} req/s for {duration_secs}s ({total} total) ---");

        let tunnel = loop {
            match tokio::time::timeout(std::time::Duration::from_secs(10), Tunnel::builder().build()).await {
                Ok(Ok(tunnel)) => break tunnel,
                Ok(Err(e)) => {
                    bugs.tunnel_build_errors += 1;
                    info!("  got stuck, this is a bug? Retrying... (tunnel build error: {e})");
                }
                Err(_) => {
                    bugs.tunnel_build_timeouts += 1;
                    info!("  got stuck, this is a bug? Retrying... (tunnel build timed out 10s)");
                }
            }
        };

        let udp = Arc::new(tunnel.udp_socket().await.expect("Failed to create UDP socket"));
        info!("  Tunnel ready, allocated IP: {:?}", tunnel.allocated_ips().ipv4);

        let sent = Arc::new(AtomicU64::new(0));
        let received = Arc::new(AtomicU64::new(0));
        let results = Arc::new(std::sync::Mutex::new(VecDeque::new()));

        let recv_udp = udp.clone();
        let recv_received = received.clone();
        let recv_results = results.clone();
        let recv_task = tokio::spawn(async move {
            let mut buf = vec![0u8; 1500];
            loop {
                match tokio::time::timeout(std::time::Duration::from_secs(1), recv_udp.recv_from(&mut buf)).await {
                    Ok(Ok((_n, _from))) => {
                        let count = recv_received.fetch_add(1, Ordering::Relaxed) + 1;
                        recv_results.lock().unwrap().push_back(true);
                        info!("  [UDP recv] #{count}");
                    }
                    Ok(Err(e)) => { info!("  [UDP recv] error: {e}"); }
                    Err(_) => {}
                }
            }
        });

        let start = tokio::time::Instant::now();
        let mut ticker = tokio::time::interval(interval);
        for _i in 0..total {
            ticker.tick().await;
            let _ = udp.send_to(&query_bytes, target).await;
            sent.fetch_add(1, Ordering::Relaxed);
        }

        let send_done = start.elapsed();
        info!("  Sent {total} in {send_done:?}, waiting 15s for stragglers...");
        tokio::time::sleep(std::time::Duration::from_secs(15)).await;

        recv_task.abort();
        let _ = recv_task.await;

        let s = sent.load(Ordering::Relaxed);
        let r = received.load(Ordering::Relaxed);

        let mut seq: Vec<bool> = results.lock().unwrap().drain(..).collect();
        while (seq.len() as u64) < s {
            seq.push(false);
        }

        info!("  UDP {rate}/s: {r}/{s} ({:.1}%)  {}", r as f64 / s as f64 * 100.0, format_seq(&seq));

        // Don't bother with graceful shutdown — runtime drop will clean everything up
        (s, r, seq, bugs)
    });

    // Runtime drops here, killing all tasks cleanly

    TestResult { rate, sent, received, seq, bugs }
}

fn run_tcp_test(rate: f64, duration_secs: u64) -> TestResult {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to create tokio runtime");

    let (sent, received, seq, bugs) = rt.block_on(async {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let target: std::net::SocketAddr = "1.1.1.1:53".parse().unwrap();
        let interval = std::time::Duration::from_secs_f64(1.0 / rate);
        let total = (rate * duration_secs as f64) as u64;
        let query_bytes = make_dns_query();
        let mut bugs = BugCounters::default();

        info!("--- TCP {rate} req/s for {duration_secs}s ({total} total) ---");

        let tunnel = loop {
            match tokio::time::timeout(std::time::Duration::from_secs(10), Tunnel::builder().build()).await {
                Ok(Ok(tunnel)) => break tunnel,
                Ok(Err(e)) => {
                    bugs.tunnel_build_errors += 1;
                    info!("  got stuck, this is a bug? Retrying... (tunnel build error: {e})");
                }
                Err(_) => {
                    bugs.tunnel_build_timeouts += 1;
                    info!("  got stuck, this is a bug? Retrying... (tunnel build timed out 10s)");
                }
            }
        };

        info!("  Tunnel ready, allocated IP: {:?}", tunnel.allocated_ips().ipv4);

        let tcp = {
            let mut tcp_opt = None;
            for _ in 0..3 {
                info!("  Connecting TCP to {target}...");
                match tokio::time::timeout(std::time::Duration::from_secs(30), tunnel.tcp_connect(target)).await {
                    Ok(Ok(tcp)) => {
                        info!("  TCP connected");
                        tcp_opt = Some(tcp);
                        break;
                    }
                    Ok(Err(e)) => {
                        bugs.tcp_connect_errors += 1;
                        info!("  got stuck, this is a bug? Retrying... (TCP connect error: {e})");
                    }
                    Err(_) => {
                        bugs.tcp_connect_timeouts += 1;
                        info!("  got stuck, this is a bug? Retrying... (TCP connect timed out 30s)");
                    }
                }
            }
            match tcp_opt {
                Some(tcp) => tcp,
                None => {
                    info!("  TCP connect failed after 3 retries, skipping test");
                    return (0u64, 0u64, vec![], bugs);
                }
            }
        };

        let (mut reader, mut writer) = tokio::io::split(tcp);

        let sent = Arc::new(AtomicU64::new(0));
        let received = Arc::new(AtomicU64::new(0));
        let results = Arc::new(std::sync::Mutex::new(VecDeque::new()));

        let recv_received = received.clone();
        let recv_results = results.clone();
        let recv_task = tokio::spawn(async move {
            let mut len_buf = [0u8; 2];
            let mut body_buf = vec![0u8; 1500];
            loop {
                match tokio::time::timeout(std::time::Duration::from_secs(1), reader.read_exact(&mut len_buf)).await {
                    Ok(Ok(_)) => {
                        let msg_len = u16::from_be_bytes(len_buf) as usize;
                        if msg_len > body_buf.len() { break; }
                        match reader.read_exact(&mut body_buf[..msg_len]).await {
                            Ok(_) => {
                                let count = recv_received.fetch_add(1, Ordering::Relaxed) + 1;
                                recv_results.lock().unwrap().push_back(true);
                                info!("  [TCP recv] #{count}");
                            }
                            Err(_) => break,
                        }
                    }
                    Ok(Err(_)) => break,
                    Err(_) => {}
                }
            }
        });

        let start = tokio::time::Instant::now();
        let mut ticker = tokio::time::interval(interval);
        let len_prefix = (query_bytes.len() as u16).to_be_bytes();
        for _i in 0..total {
            ticker.tick().await;
            if writer.write_all(&len_prefix).await.is_err() { break; }
            if writer.write_all(&query_bytes).await.is_err() { break; }
            sent.fetch_add(1, Ordering::Relaxed);
        }

        let send_done = start.elapsed();
        info!("  Sent {total} in {send_done:?}, waiting 15s for stragglers...");
        tokio::time::sleep(std::time::Duration::from_secs(15)).await;

        recv_task.abort();
        let _ = recv_task.await;

        let s = sent.load(Ordering::Relaxed);
        let r = received.load(Ordering::Relaxed);

        let mut seq: Vec<bool> = results.lock().unwrap().drain(..).collect();
        while (seq.len() as u64) < s {
            seq.push(false);
        }

        info!("  TCP {rate}/s: {r}/{s} ({:.1}%)  {}", if s > 0 { r as f64 / s as f64 * 100.0 } else { 0.0 }, format_seq(&seq));

        (s, r, seq, bugs)
    });

    TestResult { rate, sent, received, seq, bugs }
}

fn main() {
    nym_bin_common::logging::setup_tracing_logger();

    let rates = [0.8, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 2.0, 3.0, 4.0, 7.0];
    let duration_secs = 60;

    let mut udp_results = Vec::new();
    let mut tcp_results = Vec::new();
    let mut total_bugs = BugCounters::default();

    for &rate in &rates {
        let r = run_udp_test(rate, duration_secs);
        total_bugs.tunnel_build_timeouts += r.bugs.tunnel_build_timeouts;
        total_bugs.tunnel_build_errors += r.bugs.tunnel_build_errors;
        udp_results.push(r);

        let r = run_tcp_test(rate, duration_secs);
        total_bugs.tunnel_build_timeouts += r.bugs.tunnel_build_timeouts;
        total_bugs.tunnel_build_errors += r.bugs.tunnel_build_errors;
        total_bugs.tcp_connect_timeouts += r.bugs.tcp_connect_timeouts;
        total_bugs.tcp_connect_errors += r.bugs.tcp_connect_errors;
        tcp_results.push(r);
    }

    info!("=== UDP Summary ===");
    info!("{:<10} {:>8} {:>8} {:>8}  sequence", "rate", "sent", "recv", "success");
    for r in &udp_results {
        info!("{:<10.1} {:>8} {:>8} {:>7.1}%  {}", r.rate, r.sent, r.received,
            r.received as f64 / r.sent.max(1) as f64 * 100.0, format_seq(&r.seq));
    }

    info!("=== TCP Summary ===");
    info!("{:<10} {:>8} {:>8} {:>8}  sequence", "rate", "sent", "recv", "success");
    for r in &tcp_results {
        info!("{:<10.1} {:>8} {:>8} {:>7.1}%  {}", r.rate, r.sent, r.received,
            r.received as f64 / r.sent.max(1) as f64 * 100.0, format_seq(&r.seq));
    }

    info!("=== Bug Counters ===");
    info!("  Tunnel build timeouts: {}", total_bugs.tunnel_build_timeouts);
    info!("  Tunnel build errors:   {}", total_bugs.tunnel_build_errors);
    info!("  TCP connect timeouts:  {}", total_bugs.tcp_connect_timeouts);
    info!("  TCP connect errors:    {}", total_bugs.tcp_connect_errors);
}

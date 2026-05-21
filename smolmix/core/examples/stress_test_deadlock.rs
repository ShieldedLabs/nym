use nym_sdk::mixnet::MixnetClient;
use smolmix::Tunnel;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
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

async fn build_tunnel_with_retry(client: &mut MixnetClient, bugs: &mut BugCounters) -> Tunnel {
    use nym_sdk::ip_packet_client::discovery::{create_nym_api_client, get_best_ipr};
    use nym_ip_packet_requests::v9;
    use nym_ip_packet_requests::v9::response::IpPacketResponse;
    use nym_ip_packet_requests::response_helpers;
    use nym_sdk::ipr_wrapper::IpMixStream;
    use tokio::io::AsyncWriteExt;

    loop {
        let result = tokio::time::timeout(std::time::Duration::from_secs(10), async {
            let network_defaults = nym_sdk::NymNetworkDetails::new_mainnet();
            let api_urls = network_defaults.nym_api_urls.ok_or("No Nym API URL")?;
            let api_client = create_nym_api_client(api_urls)?;
            let ipr_address = get_best_ipr(api_client).await?;

            info!("  Connecting to IPR: {ipr_address}");
            let mut stream = client.open_stream(ipr_address, Some(10)).await?;

            let (request, request_id) = v9::new_connect_request(None);
            let request_bytes = request.to_bytes()?;
            stream.write_all(&request_bytes).await.map_err(|e| format!("send failed: {e}"))?;

            let timeout = tokio::time::sleep(std::time::Duration::from_secs(10));
            tokio::pin!(timeout);

            let allocated_ips: nym_ip_packet_requests::IpPair = loop {
                tokio::select! {
                    _ = &mut timeout => {
                        return Err("IPR connect response timeout".into());
                    }
                    result = stream.recv() => {
                        let data = result.ok_or("IPR stream closed")?;
                        if let Ok(response) = IpPacketResponse::from_bytes(&data) {
                            if response.id() == Some(request_id) {
                                let ips = response_helpers::parse_connect_response(response)
                                    .map_err(|e| format!("IPR connect failed: {e}"))?;
                                break ips;
                            }
                        }
                    }
                }
            };

            let ipr_stream = IpMixStream::from_parts(stream, allocated_ips);
            let tunnel = Tunnel::from_stream(ipr_stream).await?;
            Ok::<Tunnel, Box<dyn std::error::Error + Send + Sync>>(tunnel)
        }).await;

        match result {
            Ok(Ok(tunnel)) => return tunnel,
            Ok(Err(e)) => {
                bugs.tunnel_build_errors += 1;
                info!("  got stuck, this is a bug? Retrying... (tunnel build error: {e})");
            }
            Err(_) => {
                bugs.tunnel_build_timeouts += 1;
                info!("  got stuck, this is a bug? Retrying... (tunnel build timed out 30s)");
            }
        }
    }
}

async fn tcp_connect_with_retry(tunnel: &Tunnel, target: std::net::SocketAddr, bugs: &mut BugCounters) -> Option<smolmix::TcpStream> {
    for _ in 0..3 {
        info!("  Connecting TCP to {target}...");
        match tokio::time::timeout(
            std::time::Duration::from_secs(30),
            tunnel.tcp_connect(target),
        ).await {
            Ok(Ok(tcp)) => {
                info!("  TCP connected");
                return Some(tcp);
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
    None
}

async fn run_udp_test(client: &mut MixnetClient, rate: f64, duration_secs: u64, bugs: &mut BugCounters) -> (u64, u64, Vec<bool>) {
    let target: std::net::SocketAddr = "1.1.1.1:53".parse().unwrap();
    let interval = std::time::Duration::from_secs_f64(1.0 / rate);
    let total = (rate * duration_secs as f64) as u64;
    let query_bytes = make_dns_query();

    info!("--- UDP {rate} req/s for {duration_secs}s ({total} total) ---");

    let tunnel = build_tunnel_with_retry(client, bugs).await;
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
    if tokio::time::timeout(std::time::Duration::from_secs(5), tunnel.shutdown()).await.is_err() {
        info!("  tunnel shutdown timed out (5s), dropping");
    }
    (s, r, seq)
}

async fn run_tcp_test(client: &mut MixnetClient, rate: f64, duration_secs: u64, bugs: &mut BugCounters) -> (u64, u64, Vec<bool>) {
    let target: std::net::SocketAddr = "1.1.1.1:53".parse().unwrap();
    let interval = std::time::Duration::from_secs_f64(1.0 / rate);
    let total = (rate * duration_secs as f64) as u64;
    let query_bytes = make_dns_query();

    info!("--- TCP {rate} req/s for {duration_secs}s ({total} total) ---");

    let tunnel = build_tunnel_with_retry(client, bugs).await;
    info!("  Tunnel ready, allocated IP: {:?}", tunnel.allocated_ips().ipv4);

    let tcp = match tcp_connect_with_retry(&tunnel, target, bugs).await {
        Some(tcp) => tcp,
        None => {
            info!("  TCP connect failed after 3 retries, skipping test");
            if tokio::time::timeout(std::time::Duration::from_secs(5), tunnel.shutdown()).await.is_err() {
                info!("  tunnel shutdown timed out (5s), dropping");
            }
            return (0, 0, vec![]);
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
    if tokio::time::timeout(std::time::Duration::from_secs(5), tunnel.shutdown()).await.is_err() {
        info!("  tunnel shutdown timed out (5s), dropping");
    }
    (s, r, seq)
}

fn format_seq(seq: &[bool]) -> String {
    seq.iter().map(|&b| if b { '.' } else { 'X' }).collect()
}

#[tokio::main]
async fn main() -> Result<(), BoxError> {
    nym_bin_common::logging::setup_tracing_logger();

    info!("Initializing Nym client...");
    let mut client = MixnetClient::connect_new().await.expect("Failed to connect to Nym mixnet");
    info!("Nym client ready");

    let rates = [0.8, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 2.0, 3.0, 4.0, 7.0];
    let duration_secs = 30;
    let mut bugs = BugCounters::default();

    let mut udp_results = Vec::new();
    let mut tcp_results = Vec::new();

    for &rate in &rates {
        let (s, r, seq) = run_udp_test(&mut client, rate, duration_secs, &mut bugs).await;
        udp_results.push((rate, s, r, seq));

        let (s, r, seq) = run_tcp_test(&mut client, rate, duration_secs, &mut bugs).await;
        tcp_results.push((rate, s, r, seq));
    }

    info!("=== UDP Summary ===");
    info!("{:<10} {:>8} {:>8} {:>8}  sequence", "rate", "sent", "recv", "success");
    for (rate, s, r, seq) in &udp_results {
        info!("{:<10.1} {:>8} {:>8} {:>7.1}%  {}", rate, s, r, *r as f64 / *s as f64 * 100.0, format_seq(seq));
    }

    info!("=== TCP Summary ===");
    info!("{:<10} {:>8} {:>8} {:>8}  sequence", "rate", "sent", "recv", "success");
    for (rate, s, r, seq) in &tcp_results {
        info!("{:<10.1} {:>8} {:>8} {:>7.1}%  {}", rate, s, r, if *s > 0 { *r as f64 / *s as f64 * 100.0 } else { 0.0 }, format_seq(seq));
    }

    info!("=== Bug Counters ===");
    info!("  Tunnel build timeouts: {}", bugs.tunnel_build_timeouts);
    info!("  Tunnel build errors:   {}", bugs.tunnel_build_errors);
    info!("  TCP connect timeouts:  {}", bugs.tcp_connect_timeouts);
    info!("  TCP connect errors:    {}", bugs.tcp_connect_errors);

    client.disconnect().await;
    Ok(())
}

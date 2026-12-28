use anyhow::Result;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use tokio::net::TcpStream;
use tokio::task::JoinSet;
use tokio::time::timeout;

const REMOTE_PLAY_CONTROL_PORT: u16 = 8000;
const SCAN_TIMEOUT_MS: u64 = 700;
const MAX_CONCURRENT_SCANS: usize = 32;
const FIRST_HOST: u8 = 1;
const LAST_HOST: u8 = 254;

async fn check_device(target: Ipv4Addr) -> bool {
    let address = SocketAddr::from((target, REMOTE_PLAY_CONTROL_PORT));

    match timeout(
        Duration::from_millis(SCAN_TIMEOUT_MS),
        TcpStream::connect(address),
    )
    .await
    {
        Ok(Ok(stream)) => {
            println!("[Discovery] detected: {}", target);
            drop(stream);
            true
        }
        Ok(Err(_)) | Err(_) => false,
    }
}

pub async fn discover_devices(local_ip: Ipv4Addr) -> Result<Vec<Ipv4Addr>> {
    let octets = local_ip.octets();

    println!("[Discovery] Starting network scan...");
    println!("[Discovery] Local IP: {}", local_ip);
    println!(
        "[Discovery] Target subnet: {}.{}.{}.0/24",
        octets[0], octets[1], octets[2]
    );

    let mut devices = Vec::new();
    let mut tasks = JoinSet::new();
    let mut next_host = FIRST_HOST;

    loop {
        while tasks.len() < MAX_CONCURRENT_SCANS && next_host <= LAST_HOST {
            let target = Ipv4Addr::new(octets[0], octets[1], octets[2], next_host);
            next_host += 1;

            if target == local_ip {
                continue;
            }

            tasks.spawn(async move {
                if check_device(target).await {
                    Some(target)
                } else {
                    None
                }
            });
        }

        if tasks.is_empty() {
            break;
        }

        if let Some(result) = tasks.join_next().await {
            match result {
                Ok(Some(ip)) => {
                    if !devices.contains(&ip) {
                        devices.push(ip);
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    eprintln!("[Discovery] Scan task failed: {}", error);
                }
            }
        }
    }

    devices.sort_unstable();

    println!(
        "[Discovery] Scan completed. {} candidate(s) found.",
        devices.len()
    );
    for (index, ip) in devices.iter().enumerate() {
        println!("[Discovery] Device {}: {}", index + 1, ip);
    }

    Ok(devices)
}

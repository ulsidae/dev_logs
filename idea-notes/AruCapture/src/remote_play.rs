
use anyhow::{Context, Result};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::time::sleep;

const CONTROL_PORT: u16 = 8000;
const COMMAND_SIZE: usize = 84;

fn build_remote_play_command() -> [u8; COMMAND_SIZE] {
    let mut packet = [0u8; COMMAND_SIZE];

    packet[0..4].copy_from_slice(&[
        0x78, 0x56, 0x34, 0x12,
    ]);

    packet[4..8].copy_from_slice(&3000u32.to_le_bytes());
    packet[8..12].copy_from_slice(&0u32.to_le_bytes());
    packet[12..16].copy_from_slice(&901u32.to_le_bytes());
    packet[16] = 5;
    packet[17] = 1;
    packet[20] = 90;
    packet[26] = 40;

    packet
}

async fn connect_and_send(
    address: SocketAddr,
    packet: &[u8],
) -> Result<()> {
    let mut stream = TcpStream::connect(address)
        .await
        .context("Could not connect to the 3DS")?;

    stream.write_all(packet)
        .await
        .context("Failed to send Remote Play command")?;
    stream.shutdown().await?;

    Ok(())
}

pub async fn start_remote_play(
    device_ip: std::net::Ipv4Addr,
) -> Result<()> {
    let address = SocketAddr::from((
        device_ip,
        CONTROL_PORT,
    ));

    let packet = build_remote_play_command();

    println!("[Remote Play] Sending initialization command...");

    connect_and_send(address, &packet).await?;

    println!("[Remote Play] Waiting for initialization...");

    sleep(Duration::from_secs(3)).await;

    let stream = TcpStream::connect(address)
        .await
        .context("Could not reconnect to the 3DS")?;

    drop(stream);

    println!("[Remote Play] Initialization sequence completed.");

    Ok(())
}

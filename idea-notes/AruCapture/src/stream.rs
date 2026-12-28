use anyhow::{Context, Result};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::UdpSocket;
use tokio::time::timeout;

const STREAM_PORT: u16 = 8001;
const RECEIVE_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy)]
pub enum Screen {
    Bottom,
    Top,
}

pub struct VideoFrame {
    pub screen: Screen,
    pub jpeg_data: Vec<u8>,
}

pub async fn bind_stream_socket() -> Result<UdpSocket> {
    let socket = UdpSocket::bind(
        format!("0.0.0.0:{}", STREAM_PORT)
    )
    .await
    .context("Could not bind UDP stream port 8001")?;

    println!("[Stream] Listening on UDP {}.", STREAM_PORT);

    Ok(socket)
}

async fn receive_packet(
    socket: &UdpSocket,
    buffer: &mut [u8],
) -> Result<usize> {
    let (size, _) = timeout(
        RECEIVE_TIMEOUT,
        socket.recv_from(buffer),
    )
    .await
    .context("Timed out waiting for a video packet")?
    .context("UDP receive failed")?;

    Ok(size)
}

pub async fn receive_frame(
    socket: &UdpSocket,
) -> Result<Option<VideoFrame>> {
    let mut buffer = [0u8; 65507];

    let first_size = loop {
        let size = receive_packet(
            socket,
            &mut buffer,
        ).await?;

        if size < 5 {
            continue;
        }

        if buffer[3] == 0 {
            break size;
        }
    };

    let frame_id = buffer[0];
    let screen_byte = buffer[1];

    let screen = match screen_byte & 0x0F {
        0 => Screen::Bottom,
        1 => Screen::Top,
        _ => return Ok(None),
    };

    let mut jpeg_data = Vec::new();

    jpeg_data.extend_from_slice(
        &buffer[4..first_size]
    );

    let mut expected_packet: u8 = 0;

    loop {
        let packet_number = buffer[3];

        if packet_number != expected_packet {
            return Ok(None);
        }

        let is_last = (screen_byte & 0xF0) == 0x10;

        if is_last {
            break;
        }

        expected_packet = expected_packet.wrapping_add(1);

        let size = receive_packet(
            socket,
            &mut buffer,
        ).await?;

        if size < 5 {
            return Ok(None);
        }

        if buffer[0] != frame_id {
            return Ok(None);
        }

        if (buffer[1] & 0x0F) != (screen_byte & 0x0F) {
            return Ok(None);
        }

        if buffer[2] != 2 {
            return Ok(None);
        }

        if buffer[3] != expected_packet {
            return Ok(None);
        }

        jpeg_data.extend_from_slice(
            &buffer[4..size]
        );

        if (buffer[1] & 0xF0) == 0x10 {
            break;
        }
    }

    if !jpeg_data.starts_with(&[0xFF, 0xD8])
        || !jpeg_data.ends_with(&[0xFF, 0xD9])
    {
        return Ok(None);
    }

    Ok(Some(VideoFrame {
        screen,
        jpeg_data,
    }))
}

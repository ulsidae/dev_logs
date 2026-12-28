mod network;
mod discovery;
mod remote_play;
mod stream;

use anyhow::Result;
use stream::Screen;

#[tokio::main]
async fn main() -> Result<()> {
    println!("================================");
    println!("          あるCapture");
    println!("        3DS Remote Play Test");
    println!("================================");

    println!("\n[1] Detecting network...");

    let local_ip = network::get_local_ipv4()?;

    println!("PC IPv4: {}", local_ip);

    println!("\n[2] Searching for Nintendo 3DS...");

    let devices =
        discovery::discover_devices(local_ip).await?;

    let Some(device_ip) = devices.first().copied() else {
        println!("No candidate device found.");
        return Ok(());
    };
    println!("Device candidate: {}", device_ip);


    println!("\n[3] Preparing video receiver...");

    let socket = stream::bind_stream_socket().await?;

    println!("\n[4] Starting Remote Play...");

    remote_play::start_remote_play(device_ip).await?;

    println!("\n[5] Receiving video frames...");

    loop {
        match stream::receive_frame(&socket).await {
            Ok(Some(frame)) => {
                let screen_name = match frame.screen {
                    Screen::Top => "Top",
                    Screen::Bottom => "Bottom",
                };

                println!(
                    "[FRAME] {} screen | {} bytes",
                    screen_name,
                    frame.jpeg_data.len()
                );
            }

            Ok(None) => {

            }

            Err(error) => {
                println!(
                    "[Stream] Waiting for next frame: {}",
                    error
                );
            }
        }
    }
}

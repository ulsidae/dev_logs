use anyhow::{Context, Result};
use local_ip_address::local_ip;
use std::net::{IpAddr, Ipv4Addr};

pub fn get_local_ipv4() -> Result<Ipv4Addr> {
    let address = local_ip()
        .context("Failed to detect local network address")?;

    match address {
        IpAddr::V4(ip) => Ok(ip),
        IpAddr::V6(_) => {
            anyhow::bail!("IPv4 network is required")
        }
    }
}

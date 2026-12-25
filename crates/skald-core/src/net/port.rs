use anyhow::Result;
use skald_net::line::Line;

#[cfg(feature = "udp")]
mod udp {
    use super::*;
    use anyhow::Context;
    use skald_net::line::Udp;

    pub fn any(local: bool) -> Result<Box<dyn Line>> {
        Ok(Box::new(Udp::open(0, local).context("no UDP port can be opened")?))
    }
    pub fn serve(wanted: Option<u16>, usual: u16, local: bool) -> Result<Box<dyn Line>> {
        let port = wanted.unwrap_or(usual);
        let mut open = (port..port.saturating_add(8)).map(|p| Udp::open(p, local));
        let first = open.next().context("no port")?;
        let u = first.or_else(|e| if wanted.is_some() { Err(e) } else { open.find_map(Result::ok).ok_or(e) });
        Ok(Box::new(u.with_context(|| format!("UDP port {port} cannot be opened, another program uses it"))?))
    }
}
#[cfg(feature = "udp")]
pub(super) use udp::{any, serve};

#[cfg(not(feature = "udp"))]
mod shut {
    use super::*;
    use anyhow::bail;

    const SHUT: &str = "A browser cannot open a game for others. Start it on a computer.";

    pub fn any(_: bool) -> Result<Box<dyn Line>> {
        bail!(SHUT)
    }
    pub fn serve(_: Option<u16>, _: u16, _: bool) -> Result<Box<dyn Line>> {
        bail!(SHUT)
    }
}
#[cfg(not(feature = "udp"))]
pub(super) use shut::{any, serve};

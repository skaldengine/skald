use anyhow::{Context, Result, bail};
use skald_net::line::{MS, Quality};

#[derive(clap::Args, Clone, Debug, PartialEq)]
pub struct Weather {
    #[arg(long, default_value_t = 4, help = "How many play")]
    pub players: usize,
    #[arg(long, default_value_t = 0.0, help = "Lost packets in percent")]
    pub loss: f64,
    #[arg(long, default_value_t = 60.0, help = "Milliseconds there and back")]
    pub delay: f64,
    #[arg(
        long,
        default_value_t = 5.0,
        help = "Additional delay that changes from packet to packet, milliseconds on average"
    )]
    pub jitter: f64,
    #[arg(long, default_value_t = 0.0, help = "Packets that overtake others, percent")]
    pub reorder: f64,
    #[arg(long, default_value_t = 0.0, help = "Packets that arrive twice, percent")]
    pub duplicate: f64,
    #[arg(long, default_value_t = 0.0, help = "Most kB per second in each direction, 0: no limit")]
    pub limit: f64,
    #[arg(long, default_value_t = 1, help = "Another number: other packets get lost")]
    pub seed: u64,
}
impl Default for Weather {
    fn default() -> Self {
        Self { players: 4, loss: 0.0, delay: 60.0, jitter: 5.0, reorder: 0.0, duplicate: 0.0, limit: 0.0, seed: 1 }
    }
}
impl Weather {
    pub fn quality(&self) -> Quality {
        let part = |v: f64| (v / 100.0).clamp(0.0, 1.0);
        let time = |v: f64| (v.max(0.0) * MS as f64) as u64;
        Quality {
            loss: part(self.loss),
            reorder: part(self.reorder),
            duplicate: part(self.duplicate),
            delay: time(self.delay),
            jitter: time(self.jitter),
            limit: self.limit.max(0.0) * 1000.0,
        }
    }
    pub fn parse(t: &str) -> Result<Self> {
        let mut w = Self::default();
        for p in t.split([' ', ',']).filter(|p| !p.is_empty()) {
            let (k, v) = p.split_once('=').with_context(|| format!("-- net: '{p}' has to look like loss=5"))?;
            let n: f64 = v.parse().with_context(|| format!("-- net: {k}: '{v}' is not a number"))?;
            match k {
                "players" => w.players = n as usize,
                "seed" => w.seed = n as u64,
                "loss" => w.loss = n,
                "delay" => w.delay = n,
                "jitter" => w.jitter = n,
                "reorder" => w.reorder = n,
                "duplicate" => w.duplicate = n,
                "limit" => w.limit = n,
                _ => bail!(
                    "-- net: '{k}' is unknown. Possible: players, loss, delay, jitter, reorder, duplicate, limit, seed"
                ),
            }
        }
        Ok(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_head_of_a_bot_is_read() {
        let w = Weather::parse("players=3 loss=5, delay=80").unwrap();
        assert_eq!((w.players, w.loss, w.delay, w.jitter), (3, 5.0, 80.0, 5.0));
        assert!((w.quality().loss - 0.05).abs() < 1e-9 && w.quality().delay == 80_000);
        assert!(Weather::parse("lag=3").unwrap_err().to_string().contains("delay"));
        assert!(Weather::parse("loss=much").is_err() && Weather::parse("loss").is_err());
    }
}

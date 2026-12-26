use super::{Pack, Password};
use crate::{line::Time, secret::Key};
use std::net::SocketAddr;

#[derive(Clone)]
pub struct Wish {
    pub to: SocketAddr,
    pub key: Option<Key>,
    pub password: Password,
    pub game: u64,
    pub version: u64,
    pub packs: Vec<Pack>,
    pub name: String,
    pub token: String,
    pub rate: f64,
    pub grace: Time,
    pub meet: Option<SocketAddr>,
    pub watch: bool,
    pub known: Vec<(Key, [u8; 16])>,
    pub heir: Option<(SocketAddr, Key)>,
    pub own: Option<Key>,
    pub room: Option<Key>,
}

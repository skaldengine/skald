use std::{
    io::Read,
    sync::{Arc, Mutex},
    thread::JoinHandle,
    time::{Duration, Instant},
};

const MOST: usize = 64 << 10;

pub(super) struct Said {
    text: Arc<Mutex<Vec<u8>>>,
    reader: JoinHandle<()>,
}

impl Said {
    pub(super) fn of(from: Option<impl Read + Send + 'static>) -> Self {
        let text = Arc::new(Mutex::new(vec![]));
        let all = text.clone();
        let reader = std::thread::spawn(move || {
            let Some(mut from) = from else { return };
            let mut buffer = [0; 4096];
            while let Ok(n @ 1..) = from.read(&mut buffer) {
                let mut all = all.lock().unwrap();
                let room = MOST.saturating_sub(all.len()).min(n);
                all.extend_from_slice(&buffer[..room]);
            }
        });
        Self { text, reader }
    }
    pub(super) fn text(self) -> String {
        let end = Instant::now() + Duration::from_secs(2);
        while !self.reader.is_finished() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
        }
        String::from_utf8_lossy(&self.text.lock().unwrap()).into_owned()
    }
}

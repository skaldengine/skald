//! Misst für `--bench`, wie lange es von der Eingabe bis zum fertigen Bild dauert. Ein eigener Thread wartet auf die
//! Karte, damit das Messen nichts aufhält. Was der Bildschirm danach noch braucht, sieht kein Programm.
use skald_gpu::Gpu;
use std::{
    sync::{
        Arc, Mutex,
        mpsc::{Sender, channel},
    },
    time::Instant,
};

pub struct Watch {
    gpu: Arc<Gpu>,
    tx: Sender<(u64, Instant)>,
    /// Summe in Sekunden und Anzahl
    sum: Arc<Mutex<(f64, u32)>>,
}
impl Watch {
    pub fn new(gpu: Arc<Gpu>) -> Self {
        let (tx, rx) = channel::<(u64, Instant)>();
        let sum = Arc::new(Mutex::new((0.0, 0)));
        let (g, s) = (gpu.clone(), sum.clone());
        std::thread::spawn(move || {
            while let Ok((value, since)) = rx.recv() {
                if g.wait_for(value).is_err() {
                    return;
                }
                let mut s = s.lock().unwrap();
                *s = (s.0 + since.elapsed().as_secs_f64(), s.1 + 1);
            }
        });
        Self { gpu, tx, sum }
    }
    pub fn sender(&self) -> impl Fn(Instant) + Send + Sync + 'static {
        let (gpu, tx) = (self.gpu.clone(), self.tx.clone());
        move |since| drop(tx.send((gpu.newest(), since)))
    }
    pub fn mean(&self) -> f32 {
        let s = self.sum.lock().unwrap();
        (s.0 / s.1.max(1) as f64 * 1000.0) as f32
    }
}

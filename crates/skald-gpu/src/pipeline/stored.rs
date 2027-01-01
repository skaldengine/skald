use ash::vk;
use std::{ffi::c_void, ptr::null_mut};

const TRIES: usize = 3;
const SPARE: usize = 1 << 20;

pub fn programs(dev: &ash::Device, cache: vk::PipelineCache) -> Result<Vec<u8>, vk::Result> {
    let get = dev.fp_v1_0().get_pipeline_cache_data;
    read(|n, to| unsafe { get(dev.handle(), cache, n, to) })
}
fn read(mut ask: impl FnMut(&mut usize, *mut c_void) -> vk::Result) -> Result<Vec<u8>, vk::Result> {
    let mut room = 0;
    for _ in 0..TRIES {
        let mut said = 0;
        ask(&mut said, null_mut()).result()?;
        room = (said + said / 4 + SPARE).max(room * 2);
        let mut all = vec![];
        all.try_reserve_exact(room).map_err(|_| vk::Result::ERROR_OUT_OF_HOST_MEMORY)?;
        all.resize(room, 0);
        let mut got = room;
        match ask(&mut got, all.as_mut_ptr().cast()) {
            vk::Result::INCOMPLETE => {
                log::debug!("{said} bytes of programs are said to be there, {room} do not hold them")
            }
            r => {
                r.result()?;
                if got > said {
                    log::debug!("{said} bytes of programs were said to be there, {got} came");
                }
                all.truncate(got);
                return Ok(all);
            }
        }
    }
    Err(vk::Result::INCOMPLETE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Driver {
        says: usize,
        has: usize,
        grows: usize,
        fails: usize,
        asked: usize,
        room: Vec<usize>,
    }
    impl Driver {
        fn answer(&mut self, n: &mut usize, to: *mut c_void) -> vk::Result {
            self.asked += 1;
            if to.is_null() {
                *n = self.says;
                return vk::Result::SUCCESS;
            }
            self.room.push(*n);
            self.has += self.grows;
            let whole = self.has <= *n && self.room.len() > self.fails;
            *n = self.has.min(*n);
            unsafe { to.cast::<u8>().write_bytes(7, *n) };
            if whole { vk::Result::SUCCESS } else { vk::Result::INCOMPLETE }
        }
        fn read(&mut self) -> Result<Vec<u8>, vk::Result> {
            read(|n, to| self.answer(n, to))
        }
    }
    const MB: usize = 1 << 20;

    #[test]
    fn a_driver_that_never_gives_everything_is_asked_a_few_times_only() {
        let mut d = Driver { says: 5000, has: 5000, fails: usize::MAX, ..Driver::default() };
        assert_eq!(d.read(), Err(vk::Result::INCOMPLETE));
        assert_eq!(d.asked, 2 * TRIES);
        assert!(d.room.windows(2).all(|w| w[1] == 2 * w[0]), "{:?}", d.room);
    }
    #[test]
    fn what_comes_whole_at_the_second_time_is_taken() {
        let mut d = Driver { says: 5000, has: 5000, fails: 1, ..Driver::default() };
        assert_eq!(d.read(), Ok(vec![7; 5000]));
        assert_eq!(d.room.len(), 2);
    }
    #[test]
    fn a_driver_that_says_too_little_or_makes_more_meanwhile_still_gives_everything() {
        let mut little = Driver { says: 100, has: MB, ..Driver::default() };
        assert_eq!(little.read().map(|b| b.len()), Ok(MB));
        assert_eq!(little.room.len(), 1);
        let mut grows = Driver { says: 100, has: MB, grows: MB / 2, ..Driver::default() };
        assert_eq!(grows.read().map(|b| b.len()), Ok(2 * MB));
        assert_eq!(grows.room.len(), 2);
    }
    #[test]
    fn nothing_and_an_error_end_at_once() {
        assert_eq!(Driver::default().read(), Ok(vec![]));
        let mut asked = 0;
        let lost = read(|_, _| {
            asked += 1;
            vk::Result::ERROR_DEVICE_LOST
        });
        assert_eq!((lost, asked), (Err(vk::Result::ERROR_DEVICE_LOST), 1));
    }
}

use super::Net;
use skald_net::door::News;

pub(super) fn forget_cards(news: &mut Vec<News>) -> bool {
    let all = news.len();
    news.retain(|n| !matches!(n, News::Card { .. }));
    news.len() < all
}
impl Net {
    pub fn rest(&mut self) {
        self.clock();
        let now = self.now;
        if let Some(s) = self.role.serve() {
            s.door.pump(&mut *s.line, now);
            forget_cards(&mut s.door.news);
            s.door.flush(&mut *s.line, now);
        }
        if let Some(f) = self.role.follow() {
            f.door.pump(&mut *f.line, now);
            f.missed |= forget_cards(&mut f.door.news);
            f.door.flush(&mut *f.line, now);
        }
        self.mates.rest(now);
    }
}

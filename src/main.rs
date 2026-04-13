use std::{thread, time::Duration};

use event_manager::{Component, Event, EventHandler, EventManager};

struct Tick;
impl Event for Tick {}

struct Timer {
    count: u32,
}

impl Component for Timer {
    fn build(&mut self, _app: &mut EventManager) {}
}

impl EventHandler<Tick> for Timer {
    fn handle(&mut self, event: Tick) -> Tick {
        self.count += 1;
        println!("Tick {}/60", self.count);
        event
    }
}

fn main() {
    let mut em = EventManager::new();
    em.register_event::<Tick>();
    let timer = em.register_component(Timer { count: 0 });
    em.subscribe_event::<Tick, _>(timer);

    for _ in 0..60 {
        thread::sleep(Duration::from_secs(1));
        em.send_event(Tick);
    }
}

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Barrier, Mutex};
use std::time::Duration;

use super::{run_watched_pool, PoolEvents};

#[derive(Debug, PartialEq, Eq)]
enum Event {
    Budget(usize),
    Arrived(usize),
    Late(usize, Duration),
    Abandoned(usize, Duration),
    Take(usize, usize),
}

#[derive(Default)]
struct Events {
    log: Vec<Event>,
    zero_budget: Option<usize>,
    release_arrivals: Option<(usize, mpsc::Sender<()>)>,
    release_take: Option<(usize, mpsc::Sender<()>)>,
    stop_at: Option<usize>,
    delivered: Option<Arc<AtomicUsize>>,
}

impl PoolEvents<usize> for Events {
    fn budget(&mut self, i: usize) -> Option<Duration> {
        self.log.push(Event::Budget(i));
        (self.zero_budget == Some(i)).then_some(Duration::ZERO)
    }

    fn arrived(&mut self, i: usize) {
        self.log.push(Event::Arrived(i));
        if self.release_arrivals.as_ref().is_some_and(|(last, _)| {
            (1..=*last).all(|item| self.log.contains(&Event::Arrived(item)))
        }) {
            self.release_arrivals.take().unwrap().1.send(()).unwrap();
        }
    }

    fn late(&mut self, i: usize, budget: Duration) {
        self.log.push(Event::Late(i, budget));
    }

    fn abandoned(&mut self, i: usize, after: Duration) -> usize {
        self.log.push(Event::Abandoned(i, after));
        999
    }

    fn take(&mut self, i: usize, result: usize) -> bool {
        self.log.push(Event::Take(i, result));
        if let Some(delivered) = &self.delivered {
            delivered.store(i + 1, Ordering::SeqCst);
        }
        if self.release_take.as_ref().is_some_and(|(item, _)| *item == i) {
            self.release_take.take().unwrap().1.send(()).unwrap();
        }
        self.stop_at != Some(i)
    }
}

fn takes(events: &Events) -> Vec<(usize, usize)> {
    events.log.iter().filter_map(|event| match event {
        Event::Take(i, result) => Some((*i, *result)),
        _ => None,
    }).collect()
}

#[test]
fn hands_results_over_in_order_with_a_bounded_window() {
    let delivered = Arc::new(AtomicUsize::new(0));
    let max_ahead = Arc::new(AtomicUsize::new(0));
    let mut events = Events { delivered: Some(delivered.clone()), ..Events::default() };
    let work = Arc::new({
        let max_ahead = max_ahead.clone();
        move |i| {
            max_ahead.fetch_max(i + 1 - delivered.load(Ordering::SeqCst), Ordering::SeqCst);
            i * 10
        }
    });
    assert_eq!(run_watched_pool(60, 6, 3, work, &mut events), 60);
    assert_eq!(takes(&events), (0..60).map(|i| (i, i * 10)).collect::<Vec<_>>());
    assert!(max_ahead.load(Ordering::SeqCst) <= 4);
}

#[test]
fn arrivals_pulse_while_head_is_blocked_but_never_for_the_head() {
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let mut events = Events { release_arrivals: Some((3, release)), ..Events::default() };
    let work = Arc::new(move |i| {
        if i == 0 { wait.lock().unwrap().recv().unwrap(); }
        i * 10
    });
    assert_eq!(run_watched_pool(8, 4, 4, work, &mut events), 8);
    let mut head = 0;
    let mut arrivals = Vec::new();
    for event in &events.log {
        match event {
            Event::Arrived(i) => { assert!(*i > head); arrivals.push(*i); }
            Event::Take(i, _) => head = i + 1,
            _ => {}
        }
    }
    arrivals.sort_unstable();
    for i in 1..=3 { assert_eq!(arrivals.iter().filter(|&&n| n == i).count(), 1); }
    assert_eq!(takes(&events), (0..8).map(|i| (i, i * 10)).collect::<Vec<_>>());
}

#[test]
fn no_budget_takes_real_results_without_late_or_abandonment() {
    let mut events = Events::default();
    assert_eq!(run_watched_pool(5, 2, 3, Arc::new(|i| i + 10), &mut events), 5);
    assert_eq!(takes(&events), vec![(0, 10), (1, 11), (2, 12), (3, 13), (4, 14)]);
    assert!(!events.log.iter().any(|e| matches!(e, Event::Late(..) | Event::Abandoned(..))));
}

#[test]
fn zero_budget_abandons_blocked_work_and_drops_its_late_result() {
    let (release, wait) = mpsc::channel();
    let (finished, done) = mpsc::channel();
    let wait = Mutex::new(wait);
    let mut events = Events {
        zero_budget: Some(0), release_take: Some((0, release)), ..Events::default()
    };
    let work = Arc::new(move |i| {
        if i == 0 {
            wait.lock().unwrap().recv().unwrap();
            finished.send(()).unwrap();
        }
        i + 10
    });
    assert_eq!(run_watched_pool(5, 2, 3, work, &mut events), 5);
    done.recv().unwrap();
    assert_eq!(takes(&events), vec![(0, 999), (1, 11), (2, 12), (3, 13), (4, 14)]);
    let late = events.log.iter().position(|e| *e == Event::Late(0, Duration::ZERO)).unwrap();
    let abandoned = events.log.iter().position(|e| *e == Event::Abandoned(0, Duration::ZERO)).unwrap();
    let taken = events.log.iter().position(|e| *e == Event::Take(0, 999)).unwrap();
    assert!(late < abandoned && abandoned < taken);
    assert_eq!(events.log.iter().filter(|e| matches!(e, Event::Late(0, _) | Event::Abandoned(0, _))).count(), 2);
}

#[test]
fn a_result_received_without_a_deadline_is_taken_normally() {
    let mut events = Events::default();
    assert_eq!(run_watched_pool(1, 1, 1, Arc::new(|_| 42), &mut events), 1);
    assert_eq!(takes(&events), vec![(0, 42)]);
    assert!(!events.log.iter().any(|e| matches!(e, Event::Abandoned(..))));
}

#[test]
fn a_false_take_stops_after_that_item() {
    let mut events = Events { stop_at: Some(9), ..Events::default() };
    assert_eq!(run_watched_pool(100, 4, 4, Arc::new(|i| i), &mut events), 10);
    assert_eq!(takes(&events), (0..10).map(|i| (i, i)).collect::<Vec<_>>());
}

#[test]
fn stop_does_not_wait_for_another_item_past_its_zero_budget() {
    let started = Arc::new(Barrier::new(2));
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let mut events = Events { stop_at: Some(0), zero_budget: Some(1), ..Events::default() };
    let work = Arc::new(move |i| {
        if i < 2 { started.wait(); }
        if i == 1 { wait.lock().unwrap().recv().unwrap(); }
        i
    });
    assert_eq!(run_watched_pool(2, 2, 2, work, &mut events), 1);
    release.send(()).unwrap();
    assert_eq!(takes(&events), vec![(0, 0)]);
    assert!(!events.log.iter().any(|e| matches!(e, Event::Late(1, _) | Event::Abandoned(1, _))));
}

#[test]
fn a_worker_panic_is_raised_again() {
    let outcome = std::panic::catch_unwind(|| {
        let mut events = Events::default();
        run_watched_pool(20, 3, 4, Arc::new(|i| if i == 5 { panic!("item 5") } else { i }), &mut events)
    });
    assert!(outcome.is_err());
}

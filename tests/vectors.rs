//! `EventManager`'s ordering and removal rules as PHP 8.4.27 shows them
//! (`tests/data/event_manager.json`, `oracle/recorders/event_manager.php`):
//! a listener keeps its place when added again and goes last when removed
//! and added; an event keeps its place without listeners, and dispatching
//! it still takes the empty `EventArgs`; a missing method is PHP's `Error`; a
//! listener that throws ends the dispatch; a listener added or removed during
//! a dispatch counts from the next one on; a subscriber's events.
//!
//! Upstream: none

use std::mem;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_event_manager::{
    EmptyEventArgs, EventArgs, EventDispatcher, EventListener, EventListenerIntrospector,
    EventListenerRegistry, EventManager, EventSubscriber, EventSubscriberRegistry, ListenerError,
    undefined_method,
};
use serde_json::{Value as Json, json};

/// The recorder's `Listener`.
#[expect(
    clippy::disallowed_types,
    reason = "the listeners and the test share the call log and the listener objects"
)]
struct Listener {
    name: &'static str,
    log: Arc<Mutex<Vec<String>>>,
}

impl EventListener for Listener {
    fn call(&self, event_name: &str, _e: &dyn EventArgs) -> Result<(), ListenerError> {
        match event_name {
            "a" | "b" => {
                self.log
                    .lock()
                    .unwrap()
                    .push(format!("{}:{event_name}", self.name));
                Ok(())
            }
            _ => Err(undefined_method("Listener", event_name)),
        }
    }
}

#[expect(
    clippy::disallowed_types,
    reason = "the listeners and the test share the call log and the listener objects"
)]
fn take(log: &Arc<Mutex<Vec<String>>>) -> Json {
    json!(mem::take(&mut *log.lock().unwrap()))
}

#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the listeners and the test share the call log and the listener objects"
)]
fn ordering_and_removal_as_php() {
    let data: Json = serde_json::from_str(include_str!("data/event_manager.json")).unwrap();
    let log = Arc::new(Mutex::new(Vec::new()));
    let listener = |name| -> Arc<dyn EventListener> {
        Arc::new(Listener {
            name,
            log: log.clone(),
        })
    };
    let em = EventManager::new();
    let (x, y, z) = (listener("x"), listener("y"), listener("z"));

    em.add_event_listener(&["a"], x.clone());
    em.add_event_listener(&["a", "b"], y.clone());
    em.add_event_listener(&["a"], z.clone());
    em.add_event_listener(&["a"], x.clone());
    em.dispatch_event("a", None).unwrap();
    assert_eq!(data["first_dispatch"], take(&log));

    em.remove_event_listener(&["a"], &x);
    em.add_event_listener(&["a"], x.clone());
    em.dispatch_event("a", None).unwrap();
    assert_eq!(data["after_re_adding_x"], take(&log));

    em.remove_event_listener(&["b", "c"], &y);
    let events: Vec<String> = em
        .get_all_listeners()
        .into_iter()
        .map(|(event, _)| event)
        .collect();
    assert_eq!(data["events_after_removing_y"], json!(events));
    assert_eq!(data["has_listeners_b"], json!(em.has_listeners("b")));
    assert_eq!(
        data["count_listeners_b"],
        json!(em.get_listeners("b").len())
    );

    EmptyEventArgs::set_empty_instance_property(None);
    em.dispatch_event("b", None).unwrap();
    assert_eq!(
        data["dispatch_b_creates_empty_instance"],
        json!(EmptyEventArgs::empty_instance_property().is_some())
    );

    em.add_event_listener(&["missing"], x.clone());
    let error = em.dispatch_event("missing", None).unwrap_err();
    let thrown = error.downcast_ref::<Thrown>().unwrap();
    assert_eq!(
        data["missing_method"],
        json!([thrown.class, thrown.message.to_string_lossy()])
    );
}

/// The recorder's `Acting`: one method, `act()`.
struct Acting<F>(F);

impl<F> EventListener for Acting<F>
where
    F: 'static + Fn() -> Result<(), ListenerError> + Send + Sync,
{
    fn call(&self, event_name: &str, _e: &dyn EventArgs) -> Result<(), ListenerError> {
        match event_name {
            "act" => (self.0)(),
            _ => Err(undefined_method("Acting", event_name)),
        }
    }
}

#[expect(
    clippy::disallowed_types,
    reason = "the listeners and the test share the call log and the listener objects"
)]
fn noting(log: &Arc<Mutex<Vec<String>>>, entry: &'static str) -> Arc<dyn EventListener> {
    let log = Arc::clone(log);
    Arc::new(Acting(move || {
        log.lock().unwrap().push(entry.to_owned());
        Ok(())
    }))
}

fn data() -> Json {
    serde_json::from_str(include_str!("data/event_manager.json")).unwrap()
}

#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the listeners and the test share the call log and the listener objects"
)]
fn a_throwing_listener_ends_the_dispatch_as_php() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let em = EventManager::new();
    em.add_event_listener(&["act"], noting(&log, "first"));
    em.add_event_listener(&["act"], Arc::new(Acting(|| Err("stop".into()))));
    em.add_event_listener(&["act"], noting(&log, "last"));

    let error = em.dispatch_event("act", None).unwrap_err();
    log.lock().unwrap().push(error.to_string());
    assert_eq!(data()["throwing_listener"], take(&log));
}

#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the listeners and the test share the call log and the listener objects"
)]
fn a_change_during_a_dispatch_counts_from_the_next_as_php() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let em = Arc::new(EventManager::new());
    let (late, removed) = (noting(&log, "late"), noting(&log, "removed"));
    let (manager, gone) = (Arc::downgrade(&em), removed.clone());
    em.add_event_listener(
        &["act"],
        Arc::new(Acting(move || {
            let manager = manager.upgrade().unwrap();
            manager.add_event_listener(&["act"], late.clone());
            manager.remove_event_listener(&["act"], &gone);
            Ok(())
        })),
    );
    em.add_event_listener(&["act"], removed);

    em.dispatch_event("act", None).unwrap();
    let first = take(&log);
    em.dispatch_event("act", None).unwrap();
    assert_eq!(
        data()["changed_during_dispatch"],
        json!([first, take(&log)])
    );
}

/// The recorder's `Subscriber`: an event named twice.
struct Subscriber;

impl EventListener for Subscriber {
    fn call(&self, event_name: &str, _e: &dyn EventArgs) -> Result<(), ListenerError> {
        Err(undefined_method("Subscriber", event_name))
    }
}

impl EventSubscriber for Subscriber {
    fn get_subscribed_events(&self) -> Vec<String> {
        vec!["b".into(), "a".into(), "b".into()]
    }
}

#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the listeners and the test share the call log and the listener objects"
)]
fn a_subscriber_registers_its_events_as_php() {
    let em = EventManager::new();
    let subscriber: Arc<dyn EventSubscriber> = Arc::new(Subscriber);
    let counts = |em: &EventManager| -> Vec<(String, usize)> {
        em.get_all_listeners()
            .into_iter()
            .map(|(event, listeners)| (event, listeners.len()))
            .collect()
    };
    let recorded = |key: &str| -> Vec<(String, usize)> {
        let data = data();
        ["b", "a"]
            .iter()
            .map(|event| {
                let count = data[key][event].as_u64().unwrap();
                ((*event).to_owned(), usize::try_from(count).unwrap())
            })
            .collect()
    };

    em.add_event_subscriber(subscriber.clone());
    assert_eq!(recorded("subscriber_events"), counts(&em));
    em.remove_event_subscriber(&subscriber);
    assert_eq!(recorded("subscriber_events_removed"), counts(&em));
}

/// PHP finds the method `act()` for the event `ACT`, and gives the event
/// `12` an int key. Here the listener compares the name itself, and every
/// name is a string.
#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the listeners and the test share the call log and the listener objects"
)]
fn event_names_are_exact_strings() {
    let recorded = data();
    let log = Arc::new(Mutex::new(Vec::new()));
    let em = EventManager::new();
    em.add_event_listener(&["ACT", "12"], noting(&log, "called"));

    assert_eq!(json!(["called"]), recorded["other_case"]);
    em.dispatch_event("ACT", None).unwrap_err();
    assert_eq!(json!([]), take(&log));

    assert_eq!(json!([[12], true]), recorded["numeric_name"]);
    assert_eq!("12", em.get_all_listeners()[1].0);
    assert!(em.has_listeners("12"));
}

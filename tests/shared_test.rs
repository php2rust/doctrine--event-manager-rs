//! An event manager that several objects share, as a connection and its
//! entity managers do in PHP.
//!
//! Upstream: none (doctrine/event-manager src/EventManager.php)

#[expect(
    clippy::disallowed_types,
    reason = "the holders share the event manager, as PHP shares the object"
)]
use std::sync::{Arc, Weak};
use std::sync::atomic::{AtomicUsize, Ordering};

use php2rust_doctrine_event_manager::{
    EventArgs, EventDispatcher, EventListener, EventListenerIntrospector, EventListenerRegistry,
    EventManager, EventManagerInterface, ListenerError,
};

/// A listener that adds another one to its event manager when it is called.
#[expect(
    clippy::disallowed_types,
    reason = "the holders share the event manager, as PHP shares the object"
)]
struct Adding {
    manager: Weak<dyn EventManagerInterface>,
    added: Arc<Counting>,
}

#[derive(Default)]
struct Counting(AtomicUsize);

impl EventListener for Counting {
    fn call(&self, _event_name: &str, _e: &dyn EventArgs) -> Result<(), ListenerError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

impl EventListener for Adding {
    fn call(&self, event_name: &str, _e: &dyn EventArgs) -> Result<(), ListenerError> {
        if let Some(manager) = self.manager.upgrade() {
            manager.add_event_listener(&[event_name], self.added.clone());
        }
        Ok(())
    }
}

/// A listener added during a dispatch is called from the next one on:
/// PHP's `foreach` walks a copy.
#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the holders share the event manager, as PHP shares the object"
)]
fn a_listener_changes_the_manager_for_all_holders() {
    let manager: Arc<dyn EventManagerInterface> = Arc::new(EventManager::new());
    let other = Arc::clone(&manager);
    let counting = Arc::new(Counting::default());
    let adding: Arc<dyn EventListener> = Arc::new(Adding {
        manager: Arc::downgrade(&manager),
        added: counting.clone(),
    });
    manager.add_event_listener(&["preFoo"], adding.clone());

    other.dispatch_event("preFoo", None).unwrap();
    assert_eq!(0, counting.0.load(Ordering::SeqCst));
    assert_eq!(2, manager.get_listeners("preFoo").len());

    other.remove_event_listener(&["preFoo"], &adding);
    manager.dispatch_event("preFoo", None).unwrap();
    assert_eq!(1, counting.0.load(Ordering::SeqCst));
}

#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the holders share the event manager, as PHP shares the object"
)]
fn a_clone_is_another_manager() {
    let manager = EventManager::new();
    let listener: Arc<dyn EventListener> = Arc::new(Counting::default());
    manager.add_event_listener(&["preFoo"], listener.clone());

    let clone = manager.clone();
    manager.remove_event_listener(&["preFoo"], &listener);

    assert!(clone.has_listeners("preFoo"));
    assert!(!manager.has_listeners("preFoo"));
}

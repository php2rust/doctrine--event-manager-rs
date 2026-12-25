//! A listener's class and `__invoke` for code that lists listeners. No
//! upstream test reads them; PHP gives `$listener::class` and
//! `method_exists($listener, '__invoke')`.
//!
//! Upstream: none (doctrine/event-manager src/EventListenerRegistry.php)

use std::any::Any;
#[expect(
    clippy::disallowed_types,
    reason = "the event manager shares its listeners, as PHP shares the objects"
)]
use std::sync::Arc;

use php2rs_doctrine_event_manager::{
    EventArgs, EventListener, EventListenerIntrospector as _, EventListenerRegistry as _,
    EventManager, ListenerError,
};

/// A listener with the trait's defaults.
struct Plain;

impl EventListener for Plain {
    fn call(&self, _event_name: &str, _e: &dyn EventArgs) -> Result<(), ListenerError> {
        Ok(())
    }
}

/// A listener that stands for an invokable PHP class.
struct Invokable;

impl EventListener for Invokable {
    fn call(&self, _event_name: &str, _e: &dyn EventArgs) -> Result<(), ListenerError> {
        Ok(())
    }

    fn class(&self) -> &'static str {
        "App\\Listener\\Invokable"
    }

    fn is_invokable(&self) -> bool {
        true
    }
}

#[test]
fn listener_class_and_invoke() {
    let plain: &dyn EventListener = &Plain;
    assert!(plain.class().ends_with("Plain"));
    assert!(!plain.is_invokable());

    let invokable: &dyn EventListener = &Invokable;
    assert_eq!(invokable.class(), "App\\Listener\\Invokable");
    assert!(invokable.is_invokable());
}

/// `$listener instanceof Invokable` on the listeners of a manager.
#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the event manager shares its listeners, as PHP shares the objects"
)]
fn a_listener_is_found_by_its_type() {
    let events = EventManager::new();
    events.add_event_listener(&["flush"], Arc::new(Plain));
    events.add_event_listener(&["flush"], Arc::new(Invokable));

    let listeners = events.get_listeners("flush");
    let invokables = listeners.iter().filter(|(_, listener)| {
        let listener: &dyn Any = &**listener;
        listener.is::<Invokable>()
    });
    assert_eq!(invokables.count(), 1);
}

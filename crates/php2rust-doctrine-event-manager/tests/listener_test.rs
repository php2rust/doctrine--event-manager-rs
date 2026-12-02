//! A listener's class and `__invoke` for code that lists listeners. No
//! upstream test reads them; PHP gives `$listener::class` and
//! `method_exists($listener, '__invoke')`.
//!
//! Upstream: none (doctrine/event-manager src/EventListenerRegistry.php)

use php2rust_doctrine_event_manager::{EventArgs, EventListener, ListenerError};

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

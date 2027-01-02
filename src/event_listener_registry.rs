//! Interface for registering and unregistering event listeners, and the
//! listener objects themselves (PHP's `object $listener`, whose method named
//! after the event is called).
//!
//! Upstream: doctrine/event-manager src/EventListenerRegistry.php

use std::any::{Any, type_name};
use std::error::Error;
#[expect(
    clippy::disallowed_types,
    reason = "listeners are PHP objects, shared by the manager and the caller as in PHP"
)]
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::event_args::EventArgs;
use crate::event_dispatcher::EventDispatcher;

/// What a listener throws.
pub type ListenerError = Box<dyn Error + Send + Sync>;

/// A listener object.
///
/// `$listener instanceof T` is `(listener as &dyn Any).downcast_ref::<T>()`,
/// for example on the listeners that
/// [`get_all_listeners()`](crate::EventListenerIntrospector::get_all_listeners)
/// gives.
pub trait EventListener: Any + Send + Sync {
    /// `$listener->$eventName($eventArgs)`. A listener without such a
    /// method returns [`undefined_method()`], PHP's `Error`.
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError>;

    /// `$listener::class`. A listener that stands for a PHP class gives
    /// that class's name; the default is the Rust type's name.
    fn class(&self) -> &str {
        type_name::<Self>()
    }

    /// `method_exists($listener, '__invoke')`: the listener is an
    /// invokable object (a listener of any event). The default is false.
    fn is_invokable(&self) -> bool {
        false
    }

    /// The listener that this one calls, when it only stands for another
    /// one (a service that a container keeps). Code that looks for a
    /// listener of its own type asks for it, as PHP does with
    /// `instanceof`. The default is `None`.
    #[expect(
        clippy::disallowed_types,
        reason = "listeners are PHP objects, shared by the manager and the caller as in PHP"
    )]
    fn target(&self) -> Option<Arc<dyn EventListener>> {
        None
    }
}

/// PHP's `Error` for a call to a method the listener's class does not have.
pub fn undefined_method(class: &str, method: &str) -> ListenerError {
    Box::new(Thrown::new(
        "Error",
        format!("Call to undefined method {class}::{method}()"),
        0,
    ))
}

/// `spl_object_id($listener)`: the identity of a listener object, the same
/// for every clone of its `Arc` and unique among the objects alive at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ListenerId(usize);

impl ListenerId {
    /// The id of the object behind `listener`.
    #[expect(
        clippy::disallowed_types,
        reason = "listeners are PHP objects, shared by the manager and the caller as in PHP"
    )]
    pub fn of<T: ?Sized>(listener: &Arc<T>) -> Self {
        Self(Arc::as_ptr(listener).cast::<()>().addr())
    }
}

/// An event's listeners, keyed by their ids, in the order they were first
/// added.
#[expect(
    clippy::disallowed_types,
    reason = "listeners are PHP objects, shared by the manager and the caller as in PHP"
)]
pub type Listeners = Vec<(ListenerId, Arc<dyn EventListener>)>;

/// `Doctrine\Common\EventListenerRegistry`. The methods take `&self`: the
/// managers and connections that share a PHP event manager all change it.
#[expect(
    clippy::disallowed_types,
    reason = "listeners are PHP objects, shared by the manager and the caller as in PHP"
)]
pub trait EventListenerRegistry: EventDispatcher {
    /// Adds an event listener that listens on the specified events.
    fn add_event_listener(&self, events: &[&str], listener: Arc<dyn EventListener>);

    /// Removes an event listener from the specified events.
    fn remove_event_listener(&self, events: &[&str], listener: &Arc<dyn EventListener>);
}

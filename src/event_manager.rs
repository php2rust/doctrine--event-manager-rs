//! The `EventManager` is the central point of Doctrine's event listener system.
//! Listeners are registered on the manager and events are dispatched through the
//! manager.
//!
//! Upstream: doctrine/event-manager src/EventManager.php

use std::fmt;
#[expect(
    clippy::disallowed_types,
    reason = "listeners are PHP objects, shared by the manager and the caller as in PHP"
)]
use std::sync::Arc;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::event_args::{EmptyEventArgs, EventArgs};
use crate::event_dispatcher::EventDispatcher;
use crate::event_listener_introspector::EventListenerIntrospector;
use crate::event_listener_registry::{
    EventListener, EventListenerRegistry, ListenerError, ListenerId, Listeners,
};
use crate::event_manager_interface::EventManagerInterface;
use crate::event_subscriber::EventSubscriber;
use crate::event_subscriber_registry::EventSubscriberRegistry;

/// Map of registered listeners.
/// <event> => <listeners>
///
/// In PHP's array order: an event keeps its place once added, also
/// when its last listener is removed.
type Events = Vec<(String, Listeners)>;

fn event<'a>(events: &'a Events, event: &str) -> Option<&'a Listeners> {
    events
        .iter()
        .find(|(name, _)| name == event)
        .map(|(_, listeners)| listeners)
}

fn event_mut<'a>(events: &'a mut Events, event: &str) -> Option<&'a mut Listeners> {
    events
        .iter_mut()
        .find(|(name, _)| name == event)
        .map(|(_, listeners)| listeners)
}

/// Adds `listener` to each of the events `names`.
#[expect(
    clippy::disallowed_types,
    reason = "listeners are PHP objects, shared by the manager and the caller as in PHP"
)]
fn register(
    events: &mut Events,
    names: &[&str],
    id: ListenerId,
    listener: &Arc<dyn EventListener>,
) {
    for &name in names {
        if event(events, name).is_none() {
            events.push((name.to_owned(), Vec::new()));
        }
        let Some(listeners) = event_mut(events, name) else {
            continue;
        };
        // Overrides listener if a previous one was associated already
        // Prevents duplicate listeners on same event (same instance only)
        match listeners.iter_mut().find(|(known, _)| *known == id) {
            Some(entry) => entry.1 = Arc::clone(listener),
            None => listeners.push((id, Arc::clone(listener))),
        }
    }
}

/// `Doctrine\Common\EventManager`.
///
/// Its state is behind a lock, so a shared one (`Arc<EventManager>`, or
/// `Arc<dyn EventManagerInterface>`) changes for all who hold it, also while
/// its listeners run. A clone is PHP's `clone`: another manager with the same
/// listeners.
#[derive(Default)]
pub struct EventManager {
    listeners: RwLock<Events>,
}

impl EventManager {
    /// `new EventManager()`: no listeners.
    pub fn new() -> Self {
        Self::default()
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "a listener that panics does not run under the lock, and the list is always whole"
    )]
    fn read(&self) -> RwLockReadGuard<'_, Events> {
        self.listeners
            .read()
            .unwrap_or_else(PoisonError::into_inner)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "a listener that panics does not run under the lock, and the list is always whole"
    )]
    fn write(&self) -> RwLockWriteGuard<'_, Events> {
        self.listeners
            .write()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl Clone for EventManager {
    fn clone(&self) -> Self {
        Self {
            listeners: RwLock::new(self.read().clone()),
        }
    }
}

impl fmt::Debug for EventManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map()
            .entries(self.read().iter().map(|(event, listeners)| {
                (
                    event,
                    listeners.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
                )
            }))
            .finish()
    }
}

impl EventDispatcher for EventManager {
    fn dispatch_event(
        &self,
        event_name: &str,
        event_args: Option<&dyn EventArgs>,
    ) -> Result<(), ListenerError> {
        // The listeners as they are now: PHP's foreach walks a copy. The
        // lock is free while they run.
        let Some(listeners) = event(&self.read(), event_name).cloned() else {
            return Ok(());
        };

        let empty;
        let event_args = if let Some(event_args) = event_args {
            event_args
        } else {
            empty = EmptyEventArgs::get_empty_instance();
            &*empty
        };

        for (_, listener) in listeners {
            listener.call(event_name, event_args)?;
        }
        Ok(())
    }
}

impl EventListenerIntrospector for EventManager {
    fn get_listeners(&self, event_name: &str) -> Listeners {
        event(&self.read(), event_name).cloned().unwrap_or_default()
    }

    fn get_all_listeners(&self) -> Vec<(String, Listeners)> {
        self.read().clone()
    }

    fn has_listeners(&self, event_name: &str) -> bool {
        event(&self.read(), event_name).is_some_and(|listeners| !listeners.is_empty())
    }
}

#[expect(
    clippy::disallowed_types,
    reason = "listeners are PHP objects, shared by the manager and the caller as in PHP"
)]
impl EventListenerRegistry for EventManager {
    fn add_event_listener(&self, events: &[&str], listener: Arc<dyn EventListener>) {
        // Picks the hash code related to that listener
        let oid = ListenerId::of(&listener);

        register(&mut self.write(), events, oid, &listener);
    }

    fn remove_event_listener(&self, events: &[&str], listener: &Arc<dyn EventListener>) {
        // Picks the hash code related to that listener. The caller holds the
        // listener, so none is dropped under the lock.
        let oid = ListenerId::of(listener);

        let mut registered = self.write();
        for &name in events {
            if let Some(listeners) = event_mut(&mut registered, name) {
                listeners.retain(|(id, _)| *id != oid);
            }
        }
    }
}

#[expect(
    clippy::disallowed_types,
    reason = "listeners are PHP objects, shared by the manager and the caller as in PHP"
)]
impl EventSubscriberRegistry for EventManager {
    fn add_event_subscriber(&self, subscriber: Arc<dyn EventSubscriber>) {
        let events = subscriber.get_subscribed_events();
        let events: Vec<&str> = events.iter().map(String::as_str).collect();
        self.add_event_listener(&events, subscriber);
    }

    fn remove_event_subscriber(&self, subscriber: &Arc<dyn EventSubscriber>) {
        let events = subscriber.get_subscribed_events();
        let events: Vec<&str> = events.iter().map(String::as_str).collect();
        let listener: Arc<dyn EventListener> = subscriber.clone();
        self.remove_event_listener(&events, &listener);
    }
}

impl EventManagerInterface for EventManager {}

//! Interface for registering and unregistering event subscribers.
//!
//! Upstream: doctrine/event-manager src/EventSubscriberRegistry.php

#[expect(
    clippy::disallowed_types,
    reason = "listeners are PHP objects, shared by the manager and the caller as in PHP"
)]
use std::sync::Arc;

use crate::event_dispatcher::EventDispatcher;
use crate::event_subscriber::EventSubscriber;

/// `Doctrine\Common\EventSubscriberRegistry`.
#[expect(
    clippy::disallowed_types,
    reason = "listeners are PHP objects, shared by the manager and the caller as in PHP"
)]
pub trait EventSubscriberRegistry: EventDispatcher {
    /// Adds an `EventSubscriber`.
    ///
    /// The subscriber is asked for all the events it is interested in and added
    /// as a listener for these events.
    fn add_event_subscriber(&mut self, subscriber: Arc<dyn EventSubscriber>);

    /// Removes an `EventSubscriber`.
    ///
    /// The subscriber is asked for all the events it is interested in and removed
    /// as a listener for these events.
    fn remove_event_subscriber(&mut self, subscriber: &Arc<dyn EventSubscriber>);
}

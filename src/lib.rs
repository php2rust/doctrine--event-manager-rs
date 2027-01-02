//! An unofficial Rust port of
//! [doctrine/event-manager](https://github.com/doctrine/event-manager) 2.1.1:
//! listeners registered on a manager, and events dispatched through it.
//!
//! ```
//! use std::any::Any;
//! use std::sync::Arc;
//! use std::sync::atomic::{AtomicUsize, Ordering};
//!
//! use php2rs_doctrine_event_manager::{
//!     EventArgs, EventDispatcher, EventListener, EventListenerRegistry, EventManager,
//!     ListenerError, undefined_method,
//! };
//!
//! struct PostFlushArgs {
//!     count: usize,
//! }
//! impl EventArgs for PostFlushArgs {}
//!
//! #[derive(Default)]
//! struct Counter(AtomicUsize);
//!
//! impl EventListener for Counter {
//!     fn call(&self, event: &str, args: &dyn EventArgs) -> Result<(), ListenerError> {
//!         match event {
//!             "postFlush" => {
//!                 let args = (args as &dyn Any).downcast_ref::<PostFlushArgs>();
//!                 self.0.fetch_add(args.map_or(0, |a| a.count), Ordering::SeqCst);
//!                 Ok(())
//!             }
//!             _ => Err(undefined_method("Counter", event)),
//!         }
//!     }
//! }
//!
//! let counter = Arc::new(Counter::default());
//! let evm = EventManager::new();
//! evm.add_event_listener(&["postFlush"], counter.clone());
//! evm.dispatch_event("postFlush", Some(&PostFlushArgs { count: 3 })).unwrap();
//! assert_eq!(3, counter.0.load(Ordering::SeqCst));
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/doctrine--event-manager-rs/blob/main/docs/differences.md
//!
//! Doctrine source copyright (c) Doctrine Project; distributed under MIT.
//!
//! Upstream: none

#![forbid(unsafe_code)]

#[cfg(doctest)]
#[doc = include_str!("../docs/port.md")]
struct ReadmeExample;

mod event_args;
mod event_dispatcher;
mod event_listener_introspector;
mod event_listener_registry;
mod event_manager;
mod event_manager_interface;
mod event_subscriber;
mod event_subscriber_registry;

pub use event_args::{EmptyEventArgs, EventArgs};
pub use event_dispatcher::EventDispatcher;
pub use event_listener_introspector::EventListenerIntrospector;
pub use event_listener_registry::{
    EventListener, EventListenerRegistry, ListenerError, ListenerId, Listeners, undefined_method,
};
pub use event_manager::EventManager;
pub use event_manager_interface::EventManagerInterface;
pub use event_subscriber::EventSubscriber;
pub use event_subscriber_registry::EventSubscriberRegistry;

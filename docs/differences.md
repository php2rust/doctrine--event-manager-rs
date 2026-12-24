# Differences from PHP

This is the complete list of the known differences between `php2rs-doctrine-event-manager` and
`doctrine/event-manager` 2.1.1. Each one has its reason, and the test that fixes the behaviour
of the port. "Types" in the last column means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-24
(`parity/ported-test-audit.tsv`). Approved by the owner on 2026-12-25.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | A listener is any object. PHP calls the method that has the name of the event. | A listener implements `EventListener::call()`, and selects the method by the event name. | Rust cannot call a method by a name that is known only at run time. | `event_manager_test.rs::testDispatchEvent` |
| 2 | PHP finds a method without regard to case: the event `ACT` calls `act()`. | The listener compares the name itself, so usually only the exact name matches. | A result of No. 1. | `vectors.rs::event_names_are_exact_strings` |
| 3 | A listener method with another argument class gets a `TypeError` from PHP. | The listener converts the arguments with `downcast_ref()`, and decides what to do if the type is wrong. | A result of No. 1. | Types |
| 4 | A listener can change the public properties of the event arguments. | A listener gets `&dyn EventArgs`. Arguments that listeners change need a lock or an atomic value. | Rust borrowing. Several listeners share the arguments. | Types |
| 5 | An exception of a listener leaves `dispatchEvent()`. | `dispatch_event()` returns it as `Err`. The later listeners do not run, as in PHP. | Rust has no exceptions. | `vectors.rs::a_throwing_listener_ends_the_dispatch_as_php` |
| 6 | A numeric event name, such as `"12"`, becomes an int key in `getAllListeners()`. | Every event name stays a string. | A PHP array rule that no Doctrine event name meets. | `vectors.rs::event_names_are_exact_strings` |
| 7 | There is one empty `EventArgs` object for each request. | There is one for each thread. | One PHP request runs in one thread. | `event_manager_test.rs::testNoDispatchingForUnregisteredEvent` |
| 8 | `addEventListener()` accepts one event name or an array. | It accepts a slice of names. | Rust has no union types. | Types |

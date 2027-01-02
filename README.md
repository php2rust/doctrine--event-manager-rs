<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-doctrine-event-manager

An unofficial Rust port of
[doctrine/event-manager](https://github.com/doctrine/event-manager) 2.1.1:
listeners registered on a manager, and events dispatched through it.

[Documentation](https://docs.rs/php2rs-doctrine-event-manager) ·
[Source](https://github.com/php2rust/doctrine--event-manager-rs) ·
[Original PHP package](https://github.com/doctrine/event-manager)

```toml
[dependencies]
php2rs-doctrine-event-manager = "0.1.0"
```

- [What is ported, with an example](docs/port.md)
- [The differences from PHP](docs/differences.md)

Not affiliated with or endorsed by the Doctrine Project. See LICENSE and
LICENSE-UPSTREAM for the MIT licenses and copyright notices.

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

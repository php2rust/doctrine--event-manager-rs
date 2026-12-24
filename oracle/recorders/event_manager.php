<?php
// Records doctrine/event-manager's ordering and removal rules for the Rust
// port: tests/data/event_manager.json.
//
//   scripts/record.sh event-manager
//
// One scenario: listeners x, y, z added, re-added, removed and added again;
// after each dispatch, the methods called in order; the events listed by
// getAllListeners() once an event lost its last listener; whether
// dispatching such an event creates the empty EventArgs; what calling a
// missing listener method throws. A second scenario: a listener that throws
// ends the dispatch; a method is found whatever the case of the event's
// name; a listener added or removed during a dispatch counts from the next
// one on; a subscriber's order; a numeric event name.

declare(strict_types=1);

$src = dirname(__DIR__, 2) . '/upstream/doctrine/event-manager/src/';
foreach ([
    'EventArgs', 'EventDispatcher', 'EventListenerIntrospector', 'EventListenerRegistry',
    'EventSubscriberRegistry', 'EventManagerInterface', 'EventSubscriber', 'EventManager',
] as $file) {
    require "$src$file.php";
}

use Doctrine\Common\EventArgs;
use Doctrine\Common\EventManager;

final class Listener
{
    /** @param list<string> $log */
    public function __construct(public string $name, public array &$log)
    {
    }

    public function a(EventArgs $e): void
    {
        $this->log[] = $this->name . ':a';
    }

    public function b(EventArgs $e): void
    {
        $this->log[] = $this->name . ':b';
    }
}

$log = [];
$out = [];
$em = new EventManager();
$x = new Listener('x', $log);
$y = new Listener('y', $log);
$z = new Listener('z', $log);

$em->addEventListener(['a'], $x);
$em->addEventListener(['a', 'b'], $y);
$em->addEventListener('a', $z);
$em->addEventListener(['a'], $x);
$em->dispatchEvent('a');
$out['first_dispatch'] = $log;
$log = [];

$em->removeEventListener('a', $x);
$em->addEventListener('a', $x);
$em->dispatchEvent('a');
$out['after_re_adding_x'] = $log;
$log = [];

$em->removeEventListener(['b', 'c'], $y);
$out['events_after_removing_y'] = array_keys($em->getAllListeners());
$out['has_listeners_b'] = $em->hasListeners('b');
$out['count_listeners_b'] = count($em->getListeners('b'));

$property = new ReflectionProperty(EventArgs::class, 'emptyEventArgsInstance');
$property->setValue(null, null);
$em->dispatchEvent('b');
$out['dispatch_b_creates_empty_instance'] = $property->getValue() !== null;

try {
    $em->addEventListener('missing', $x);
    $em->dispatchEvent('missing');
    $out['missing_method'] = null;
} catch (Error $e) {
    $out['missing_method'] = [get_class($e), $e->getMessage()];
}

final class Acting
{
    /** @param array<string, callable> $methods */
    public function __construct(private array $methods)
    {
    }

    public function act(EventArgs $e): void
    {
        ($this->methods['act'])();
    }
}

final class Subscriber implements Doctrine\Common\EventSubscriber
{
    /** @return list<string> */
    public function getSubscribedEvents(): array
    {
        return ['b', 'a', 'b'];
    }
}

$log = [];
$note = static function (string $entry) use (&$log): callable {
    return static function () use (&$log, $entry): void {
        $log[] = $entry;
    };
};
$em = new EventManager();
$em->addEventListener('act', new Acting(['act' => $note('first')]));
$em->addEventListener('act', new Acting(['act' => static fn () => throw new RuntimeException('stop')]));
$em->addEventListener('act', new Acting(['act' => $note('last')]));
try {
    $em->dispatchEvent('act');
} catch (RuntimeException $e) {
    $log[] = $e->getMessage();
}
$out['throwing_listener'] = $log;
$log = [];

$em = new EventManager();
$em->addEventListener('ACT', new Acting(['act' => $note('called')]));
$em->dispatchEvent('ACT');
$em->dispatchEvent('act');
$out['other_case'] = $log;
$log = [];

$em = new EventManager();
$late = new Acting(['act' => $note('late')]);
$removed = new Acting(['act' => $note('removed')]);
$em->addEventListener('act', new Acting(['act' => static function () use ($em, $late, $removed): void {
    $em->addEventListener('act', $late);
    $em->removeEventListener('act', $removed);
}]));
$em->addEventListener('act', $removed);
$em->dispatchEvent('act');
$out['changed_during_dispatch'] = [$log];
$log = [];
$em->dispatchEvent('act');
$out['changed_during_dispatch'][] = $log;

$em = new EventManager();
$subscriber = new Subscriber();
$em->addEventSubscriber($subscriber);
$out['subscriber_events'] = array_map('count', $em->getAllListeners());
$em->removeEventSubscriber($subscriber);
$out['subscriber_events_removed'] = array_map('count', $em->getAllListeners());

$em = new EventManager();
$em->addEventListener('12', $x);
$out['numeric_name'] = [array_keys($em->getAllListeners()), $em->hasListeners('12')];

echo json_encode($out, JSON_THROW_ON_ERROR), "\n";

# `flow_framework` — Flow Framework

Rust module: [`src/flow_framework.rs`](../src/flow_framework.rs)

Source chapters: `software-engineering-metrics/locales/en-001/topics/02-01-the-flow-framework.md`, `software-engineering-metrics/locales/en-001/topics/02-03-flow-velocity-and-flow-distribution.md`, `software-engineering-metrics/locales/en-001/topics/02-04-flow-time-and-flow-load.md`, `software-engineering-metrics/locales/en-001/topics/02-05-flow-efficiency-and-work-in-process.md`

## Formula

```text
Flow time  = t(delivery) − t(entry)
Flow load  = count of items currently active or waiting in the value stream
Little's law: flow load (WIP) = arrival rate × flow time (cycle time)
Flow efficiency = active time / total elapsed time × 100%

t(entry)     = when a flow item enters the value stream
t(delivery)  = when a flow item is delivered
arrival rate = new items entering the value stream per unit time
```

## Public API

### `flow_velocity`

```rust
pub fn flow_velocity(items_completed: f64, period: f64) -> Option<f64>
```

Flow velocity: count of flow items completed per unit time.

Returns: `Some(items per unit period)`, or `None` when `period` is zero.

### `flow_distribution_percent`

```rust
pub fn flow_distribution_percent(items_of_type: f64, total_completed_items: f64) -> Option<f64>
```

Flow distribution: the percentage share of one flow item type among all completed items.

Returns: `Some(percentage)` (e.g. `45.0` for 45%), or `None` when `total_completed_items` is zero.

### `flow_time`

```rust
pub fn flow_time(entry: f64, delivery: f64) -> f64
```

Flow time: total elapsed time from a flow item entering the value stream to its delivery.

Returns: The elapsed flow time, `delivery − entry`.

### `flow_load_from_items`

```rust
pub fn flow_load_from_items(active: u32, waiting: u32) -> u32
```

Flow load: total count of flow items currently active or waiting in the value stream.

Returns: The total flow load, `active + waiting`.

### `checked_flow_load_from_items`

```rust
pub fn checked_flow_load_from_items(active: u32, waiting: u32) -> Option<u32>
```

Checked flow load: total count of active and waiting flow items, returning `None` if the sum exceeds `u32::MAX`.

Returns: `Some(active + waiting)` when the sum fits in `u32`, or `None` on overflow.

### `littles_law_wip`

```rust
pub fn littles_law_wip(arrival_rate: f64, flow_time: f64) -> f64
```

Little's law, solved for flow load (work in process): `WIP = arrival rate × flow time`.

Returns: The implied flow load (work in process).

### `littles_law_flow_time`

```rust
pub fn littles_law_flow_time(wip: f64, arrival_rate: f64) -> Option<f64>
```

Little's law, solved for flow time: `flow time = WIP / arrival rate`.

Returns: `Some(flow time)`, or `None` when `arrival_rate` is zero.

### `flow_efficiency_percent`

```rust
pub fn flow_efficiency_percent(active_time: f64, total_elapsed_time: f64) -> Option<f64>
```

Flow efficiency: the percentage of total elapsed time that was active work.

Returns: `Some(percentage)` (e.g. `10.0` for 10%), or `None` when `total_elapsed_time` is zero.

## Sources

- Kersten, Mik. *Project to Product: How to Survive and Thrive in the Age
  of Digital Disruption with the Flow Framework*. IT Revolution Press,
  2018.
- Little, John D. C. "A Proof for the Queuing Formula: L = λW." *Operations
  Research*, 1961.

Topic doc: software-engineering-metrics/locales/en-001/topics/02-01-the-flow-framework.md
Topic doc: software-engineering-metrics/locales/en-001/topics/02-03-flow-velocity-and-flow-distribution.md
Topic doc: software-engineering-metrics/locales/en-001/topics/02-04-flow-time-and-flow-load.md
Topic doc: software-engineering-metrics/locales/en-001/topics/02-05-flow-efficiency-and-work-in-process.md

//! Time (duration) units. Not in C#: there the durations are `TimeSpan`s.

crate::define_units! {
    /// Durations. Base unit: [`Millisecond`](TimeUnit::Millisecond) (the C# calculator also
    /// stores durations as milliseconds, `TimeSpan.TotalMilliseconds`).
    pub enum TimeUnit {
        /// Nanosecond.
        Nanosecond: "ns", 0 => Divide(1_000_000.0);
        /// Microsecond.
        Microsecond: "µs" | "us", 0 => Divide(1000.0);
        /// Millisecond.
        Millisecond: "ms", 1 => Base;
        /// Second.
        Second: "s", 3 => Multiply(1000.0);
        /// Minute.
        Minute: "min", 2 => Multiply(60_000.0);
        /// Hour.
        Hour: "h", 2 => Multiply(3_600_000.0);
        /// Day (24 hours).
        Day: "d", 2 => Multiply(86_400_000.0);
    }
}

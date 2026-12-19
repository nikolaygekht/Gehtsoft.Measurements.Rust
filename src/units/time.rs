//! Units of time (duration) (C# `TimeUnit.cs`).

crate::define_units! {
    /// Units of time (duration). Base unit: [`Nanosecond`](TimeUnit::Nanosecond).
    ///
    /// Every unit converts to the base with a whole-number factor. A `Measurement<TimeUnit>` is an
    /// `f64`: it holds whole nanoseconds exactly up to about 104 days, and it compares with the
    /// relative tolerance of 1e-12, so two durations longer than about 1000 seconds that differ by
    /// one nanosecond compare as equal. (The C# decimal measurement, which keeps one nanosecond at
    /// any length, is not ported.)
    ///
    /// Months and years are not included because their length is not fixed.
    pub enum TimeUnit {
        /// Nanosecond.
        Nanosecond: "ns", 0 => Base;
        /// Microsecond.
        Microsecond: "µs" | "us", 3 => Multiply(1_000.0);
        /// Millisecond.
        Millisecond: "ms", 3 => Multiply(1_000_000.0);
        /// Second.
        Second: "s" | "sec", 3 => Multiply(1_000_000_000.0);
        /// Minute.
        Minute: "min", 3 => Multiply(60_000_000_000.0);
        /// Hour.
        Hour: "h" | "hr", 3 => Multiply(3_600_000_000_000.0);
        /// Day (24 hours).
        Day: "d" | "day", 3 => Multiply(86_400_000_000_000.0);
        /// Week (7 days).
        Week: "wk" | "week", 3 => Multiply(604_800_000_000_000.0);
    }
}

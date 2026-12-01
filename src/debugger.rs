use std::{any::TypeId, collections::{HashSet}, hash::{Hash, Hasher}, sync::{LazyLock, RwLock}};

/// Main debugger struct.
///
/// Hanldes saving logging and tracked values for displaying and debugging purposes. Should never be
/// built directly as a static instance of it already exists and is publicly available through the
/// [`log!`] macro.
#[derive(Default)]
pub struct Debugger {
    log_registry: RwLock<Vec<Log>>,
    statistic_registry: RwLock<HashSet<Statistic>>
}

impl Debugger {
    /// Adds a log to the log registgry.
    ///
    /// # Panics
    /// 
    /// Panics if the log registgry cannot be write locked.
    pub fn log(
        &self,
        culprit: Option<TypeId>,
        severity: LogSeverity,
        message: String,
    ) {
        if let Ok(mut logs) = self.log_registry.write() {
            logs.push(Log {
                culprit,
                severity,
                message,
            });
        } else {
            panic!("Failed to writelock logs...");
        }
        
    }

    /// Adds or updates a statistic into the registry.
    ///
    /// # Panics
    ///
    /// Panics if statistic registry cannot be write locked.
    pub fn statistic(&self, section: String, name: String, value: String) {
        let statistic = Statistic{section, name, value};
        if let Ok(mut values) = self.statistic_registry.write() {
            values.take(&statistic);
            values.insert(statistic);
        } else {
            panic!("Failed to writelock statistics...");
        }
    }

    /// Returns the logs in the registry as [`Vec`] of [`Log`]s for displaying.
    ///
    /// # Panics
    ///
    /// Panics if the log registry cannot be read locked.
    pub fn get_logs(&self) -> Vec<Log> {
        if let Ok(logs) = self.log_registry.read() {
            logs.clone()
        } else {
            panic!("Failed to readlock logs...");
        }
    }

    /// Returns the statistics in the registry as [`HashSet`] of [`Statistic`]s for displaying.
    ///
    /// # Panics
    ///
    /// Panics if the statistic registry cannot be read locked.
    pub fn get_statistics(&self) -> HashSet<Statistic> {
        if let Ok(statistics) = self.statistic_registry.read() {
            statistics.clone().into_iter().collect()
        } else {
            panic!("Failed to readlock statistics...");
        }
    }
}

/// The struct used to categorize and store logs engine wide.
///
/// A log has an optional "culprit" which allows a developer the give the type of the struct in
/// which the error occured. Often done using "Self" but it can be other types as well.
#[derive(Clone, Debug)]
pub struct Log {
    pub culprit: Option<TypeId>,
    pub severity: LogSeverity,
    pub message: String,
}

/// The struct used to track statistics for debugging purposes engine wide.
#[derive(Clone, Debug)]
pub struct Statistic {
    pub section: String,
    pub name: String,
    pub value: String,
}

impl PartialEq for Statistic {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.section == other.section
    }
}

impl Eq for Statistic {}

impl Hash for Statistic {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.section.hash(state);
        self.name.hash(state);
    }
}

/// The enum used to describe the "severity" of a log message.
#[derive(Clone, Debug)]
pub enum LogSeverity {
    /// Any information that is generally not useful for debugging but logged regardless.
    Info,
    /// Any information that is might be useful to report in a log.
    Minor,
    /// Any information that is useful to note at all times.
    Major,
    /// Any information usually relted to panics, unintended behavior or temporary debugging information.
    Critical,
}

/// The static struct of the engine's [`Debugger`]. Prefferably not used directly, but instead used
/// through the provided macros.
pub static DEBUGGER: LazyLock<Debugger> = LazyLock::new(Debugger::default);

/// This macro can be used by any other crate to log a line of information into the [`DEBUGGER`].
///
/// The macro has 2 "modes" which it can switch between depending on the provided arguments. If a
/// type is provided, the type will be added as a "culprit" alongside the message for additional
/// information. Otherwise no culprit will be known. This is useful to track where logs and errors
/// originate from.
#[macro_export]
macro_rules! log {
    ($culprit:ty, $level:ident, $($arg:tt)+) => {
        $crate::DEBUGGER
            .log(
                Some(std::any::TypeId::of::<$culprit>()),
                $crate::LogSeverity::$level,
                format!($($arg)+),
            )
    };
    ($level:ident, $($arg:tt)+) => {
        $crate::DEBUGGER
            .log(
                None,
                $crate::LogSeverity::$level,
                format!($($arg)+),
            )
    };
}

/// This macro can be used by the engine and other services to track a statistic into the [`DEBUGGER`]
///
/// The macro takes the name, section and value for the [`Stat`] and builds one, then calls the
/// required function on the debugger to store/update it.
#[macro_export]
macro_rules! statistic {
    ($section:expr, $name:expr, $value:expr) => {
        $crate::DEBUGGER.statistic(
            $section.to_string(),
            $name.to_string(),
            $value.to_string(),
        );
    };
}

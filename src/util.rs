use asr::signature::Signature;
use asr::{Address, Process};
use bytemuck::Pod;

macro_rules! log_emit {
    ($level:literal, $scope:literal, $fmt:literal $(, $args:expr)* $(,)?) => {
        asr::print_limited::<512>(&format_args!(
            concat!("[shadowrecomp-autosplitter] ", $level, "/", $scope, ": ", $fmt),
            $($args),*
        ));
    };
    ($settings:expr, $level:literal, $scope:literal, $fmt:literal $(, $args:expr)* $(,)?) => {
        if $settings.debug_logging_enabled() {
            $crate::util::log_emit!($level, $scope, $fmt $(, $args)*);
        }
    };
}

macro_rules! log_info {
    ($scope:literal, $fmt:literal $(, $args:expr)* $(,)?) => {
        $crate::util::log_emit!("info", $scope, $fmt $(, $args)*);
    };
    ($settings:expr, $scope:literal, $fmt:literal $(, $args:expr)* $(,)?) => {
        $crate::util::log_emit!($settings, "info", $scope, $fmt $(, $args)*);
    };
}

macro_rules! log_debug {
    ($scope:literal, $fmt:literal $(, $args:expr)* $(,)?) => {
        $crate::util::log_emit!("debug", $scope, $fmt $(, $args)*);
    };
    ($settings:expr, $scope:literal, $fmt:literal $(, $args:expr)* $(,)?) => {
        $crate::util::log_emit!($settings, "debug", $scope, $fmt $(, $args)*);
    };
}

macro_rules! log_error {
    ($scope:literal, $fmt:literal $(, $args:expr)* $(,)?) => {
        $crate::util::log_emit!("error", $scope, $fmt $(, $args)*);
    };
    ($settings:expr, $scope:literal, $fmt:literal $(, $args:expr)* $(,)?) => {
        $crate::util::log_emit!($settings, "error", $scope, $fmt $(, $args)*);
    };
}

macro_rules! define_sig_init {
    (
        $(#[$meta:meta])*
        $fn_name:ident,
        $sig:ident,
        $sig_len:literal,
        $sig_pattern:literal,
        $sig_off:literal,
        $raw_ty:ty,
        $ret_ty:ty,
        $map:expr
    ) => {
        $(#[$meta])*
        pub static $sig: asr::signature::Signature<$sig_len> =
            asr::signature::Signature::new($sig_pattern);

        fn $fn_name(
            process: &Process,
            module: (Address, u64),
            settings: &Settings,
        ) -> Option<$ret_ty> {
            let raw: $raw_ty =
                read_sig_value(process, module, &$sig, $sig_off, settings, stringify!($sig))?;

            $crate::util::log_info!(settings, "memory", "Resolved {}: {:#X?}", stringify!($sig), raw);

            Some(($map)(raw))
        }
    };
}

/// Reads a value of type `T` from the supplied memory address.
pub(crate) fn read_value_safe<T: Pod>(process: &Process, address: Address) -> Option<T> {
    process.read::<T>(address).ok()
}

pub(crate) use define_sig_init;
pub(crate) use log_debug;
#[allow(unused_imports)]
pub(crate) use log_emit;
pub(crate) use log_error;
pub(crate) use log_info;

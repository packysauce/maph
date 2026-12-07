//! The four submission helpers `#[maph]` and `#[derive(Refs)]` call.
//!
//! A proc macro writes code into **the caller's** crate, so a `#[cfg(feature = "registry")]` in its output tests the
//! *caller's* features -- which is `unexpected cfg condition value: registry` in every crate that uses this library,
//! and a silent no-op if the caller happens to define a feature by that name. The `cfg` has to be evaluated where the
//! feature actually lives, and the expansion has to be unconditional.
//!
//! A `macro_rules!` body is resolved at **definition** time, so these are the one construct that can carry the gate.
//! Each has two definitions: one that submits when the feature is on, and one that accepts the same arguments and
//! expands to nothing when it is off. The caller's `#[maph]` never mentions a feature, and never warns.
//!
//! This module is compiled unconditionally -- only the `on` halves are gated -- because a macro that does not exist
//! in the core build is a compile error in the caller rather than a no-op.

#[cfg(feature = "registry")]
#[doc(hidden)]
#[macro_export]
macro_rules! __product_spec {
    ($left:expr, $right:expr, $output:expr, $refused:expr) => {
        $crate::registry::inventory::submit! {
            $crate::registry::ProductSpec {
                left: $left,
                right: $right,
                output: $output,
                refused: $refused,
            }
        }
    };
}

#[cfg(feature = "registry")]
#[doc(hidden)]
#[macro_export]
macro_rules! __marker_spec {
    ($name:expr, $dim:expr) => {
        $crate::registry::inventory::submit! {
            $crate::registry::MarkerSpec {
                name: $name,
                dim: $dim,
            }
        }
    };
}

#[cfg(not(feature = "registry"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __product_spec {
    ($($tokens:tt)*) => {};
}

#[cfg(not(feature = "registry"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __marker_spec {
    ($($tokens:tt)*) => {};
}

#[cfg(feature = "registry")]
#[doc(hidden)]
#[macro_export]
macro_rules! __claim_spec {
    ($name:expr, $says:expr, $module:expr, $lean:expr, $subject:expr, $citation:expr, $needs:expr, $is_claim:expr, $evaluate:expr) => {
        $crate::registry::inventory::submit! {
            $crate::registry::ClaimSpec {
                name: $name,
                says: $says,
                module: $module,
                lean: $lean,
                subject: $subject,
                citation: $citation,
                needs: $needs,
                is_claim: $is_claim,
                evaluate: $evaluate,
            }
        }
    };
}

/// A function claim with at least one damaged sibling.
///
/// This row exists whether or not the `fuzz` feature is on, and that is the point: `carry claims` must give the same
/// verdict count in both builds. With `fuzz` on it is the same population as the `FuzzSpec` rows.
#[cfg(feature = "registry")]
#[doc(hidden)]
#[macro_export]
macro_rules! __fault_spec {
    ($name:expr) => {
        $crate::registry::inventory::submit! {
            $crate::registry::FaultSpec { name: $name }
        }
    };
}

#[cfg(feature = "registry")]
#[doc(hidden)]
#[macro_export]
macro_rules! __function_spec {
    ($name:expr, $module:expr, $signature:expr, $args:expr, $returns:expr, $tex:expr, $typst:expr, $definition:expr, $definition_typst:expr, $subject:expr, $calls:expr, $bounds:expr, $laws:expr, $rules:expr, $refs:expr) => {
        $crate::registry::inventory::submit! {
            $crate::registry::FunctionSpec {
                name: $name,
                module: $module,
                signature: $signature,
                args: $args,
                returns: $returns,
                tex: $tex,
                typst: $typst,
                definition: $definition,
                definition_typst: $definition_typst,
                subject: $subject,
                calls: $calls,
                bounds: $bounds,
                laws: $laws,
                rules: $rules,
                refs: $refs,
            }
        }
    };
}

#[cfg(feature = "registry")]
#[doc(hidden)]
#[macro_export]
macro_rules! __tool_spec {
    ($name:expr, $have:expr, $needs:expr, $unnamed:expr, $citation:expr) => {
        $crate::registry::inventory::submit! {
            $crate::registry::ToolSpec {
                name: $name,
                have: $have,
                needs: $needs,
                unnamed: $unnamed,
                citation: $citation,
            }
        }
    };
}

#[cfg(feature = "registry")]
#[doc(hidden)]
#[macro_export]
macro_rules! __type_spec {
    ($name:expr, $says:expr, $refs:expr, $fields:expr, $module:expr) => {
        $crate::registry::inventory::submit! {
            $crate::registry::TypeSpec {
                name: $name,
                says: $says,
                refs: $refs,
                fields: $fields,
                module: $module,
            }
        }
    };
}

#[cfg(feature = "fuzz")]
#[doc(hidden)]
#[macro_export]
macro_rules! __fuzz_spec {
    ($name:expr, $faults:expr, $run:expr) => {
        $crate::registry::inventory::submit! {
            $crate::registry::FuzzSpec {
                name: $name,
                faults: $faults,
                run: $run,
            }
        }
    };
}

/// Emit these tokens only when the tactic crate is on.
///
/// `#[maph]` expands in the **caller's** crate, so a `#[cfg(feature = "fuzz")]` written by the macro tests the caller's
/// features, not this crate's. This is the passthrough half of [`__fuzz_spec`]: the tokens are accepted either way and
/// re-emitted unchanged when `fuzz` is on, which keeps every identifier in them -- including a parameter named `case` --
/// in one hygiene context.
#[cfg(feature = "fuzz")]
#[doc(hidden)]
#[macro_export]
macro_rules! __if_fuzz {
    ($($tokens:tt)*) => {
        $($tokens)*
    };
}

#[cfg(not(feature = "fuzz"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __if_fuzz {
    ($($tokens:tt)*) => {};
}

#[cfg(not(feature = "registry"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __claim_spec {
    ($($tokens:tt)*) => {};
}

#[cfg(not(feature = "registry"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __fault_spec {
    ($($tokens:tt)*) => {};
}

#[cfg(not(feature = "registry"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __function_spec {
    ($($tokens:tt)*) => {};
}

#[cfg(not(feature = "registry"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __tool_spec {
    ($($tokens:tt)*) => {};
}

#[cfg(not(feature = "registry"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __type_spec {
    ($($tokens:tt)*) => {};
}

#[cfg(not(feature = "fuzz"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __fuzz_spec {
    ($($tokens:tt)*) => {};
}

/// File a conservation law beside the claim that states it.
#[macro_export]
macro_rules! __conserved_spec {
    ($claim:expr, $quantity:expr, $over:expr, $equals:expr) => {
        #[cfg(feature = "registry")]
        $crate::registry::inventory::submit! {
            $crate::registry::ConservedSpec {
                claim: $claim,
                quantity: $quantity,
                over: $over,
                equals: $equals,
            }
        }
    };
}

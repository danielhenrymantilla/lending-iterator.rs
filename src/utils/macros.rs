macro_rules! match_ {(
    ( $($input:tt)* ) $rules:tt
) => (
    macro_rules! __recurse__ $rules
    __recurse__! { $($input)* }
)}

#[allow(unused)]
macro_rules! cfg_match {
    ({ $($tt:tt)* }) => ({ cfg_match! { $($tt)* } });
    (_ => { $($expansion:tt)* } $(,)?) => ( $($expansion)* );
    (
        $cfg:meta => $expansion:tt $(,
        $($($rest:tt)+)? )?
    ) => (
        #[cfg($cfg)] cfg_match! { _ => $expansion } $($(
        #[cfg(not($cfg))] cfg_match! { $($rest)+ } )?)?
    );
}

macro_rules! public_macro {(
    $(#$attr:tt)*
    macro_rules! $macro_name:ident $macro_rules:tt
) => (
    ::pastey::paste! {
        $(#$attr)*
        #[doc(hidden)] #[macro_export]
        macro_rules! [< ඩ $macro_name >] $macro_rules

        #[doc(inline)]
        pub use [< ඩ $macro_name >] as $macro_name;
    }
)}

attribute_alias! {
    #[apply(cfg_alloc)] =
        #[cfg(feature = "alloc")]
        #[cfg_attr(feature = "better-docs",
            doc(cfg(feature = "alloc")),
        )]
    ;
}

attribute_alias! {
    #[apply(cfg_futures)] =
        #[cfg(feature = "futures")]
        #[cfg_attr(feature = "better-docs",
            doc(cfg(feature = "futures")),
        )]
    ;
}

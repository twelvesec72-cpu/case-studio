//! The settings of a tab that has no OpenSCAD twin: their starting values and
//! limits, and how they are saved. The type needs a `tidy` of its own, for
//! anything that must hold after loading.
macro_rules! settings {
    ($Name:ident num { $($n:ident = $nv:expr, $lo:expr, $hi:expr;)* } flag { $($b:ident = $bv:expr;)* } pick { $($c:ident = $cv:expr, $all:expr;)* } text { $($t:ident = $tv:expr;)* }) => {
        #[derive(Clone, Debug, PartialEq)]
        pub struct $Name { $(pub $n: f64,)* $(pub $b: bool,)* $(pub $c: String,)* $(pub $t: String,)* }
        impl Default for $Name {
            fn default() -> Self { $Name { $($n: $nv,)* $($b: $bv,)* $($c: $cv.into(),)* $($t: $tv.into(),)* } }
        }
        impl $Name {
            pub fn to_json(&self) -> serde_json::Value {
                let mut m = serde_json::Map::new();
                $(m.insert(stringify!($n).into(), serde_json::json!(self.$n));)* $(m.insert(stringify!($b).into(), serde_json::json!(self.$b));)*
                $(m.insert(stringify!($c).into(), serde_json::json!(self.$c));)* $(m.insert(stringify!($t).into(), serde_json::json!(self.$t));)*
                serde_json::Value::Object(m)
            }
            /// Anything missing or not valid keeps its starting value.
            pub fn from_json(j: &serde_json::Value) -> Self {
                let mut s = $Name::default();
                $(if let Some(x) = j[stringify!($n)].as_f64().filter(|x| ($lo..=$hi).contains(x)) { s.$n = x; })*
                $(if let Some(x) = j[stringify!($b)].as_bool() { s.$b = x; })*
                $(if let Some(x) = j[stringify!($c)].as_str().filter(|x| $all.contains(x)) { s.$c = x.into(); })*
                $(if let Some(x) = j[stringify!($t)].as_str().filter(|x| x.chars().count() <= 200) { s.$t = x.into(); })*
                s.tidy();
                s
            }
            pub const NUMBERS: &[&str] = &[$(stringify!($n)),*];
            pub fn num(&self, name: &str) -> f64 { match name { $(stringify!($n) => self.$n,)* _ => panic!("no number called {name}") } }
            pub fn set_num(&mut self, name: &str, v: f64) { match name { $(stringify!($n) => self.$n = v,)* _ => panic!("no number called {name}") } }
            /// The one setting that differs from `old`, if it is only one and a number.
            pub fn one_number(&self, old: &Self) -> Option<&'static str> {
                let mut all = Self::NUMBERS.iter().filter(|n| self.num(n) != old.num(n));
                let n = *all.next().filter(|_| all.next().is_none())?;
                let mut same = old.clone();
                same.set_num(n, self.num(n));
                (same == *self).then_some(n)
            }
            /// Smallest and largest value of a number.
            pub fn range(name: &str) -> std::ops::RangeInclusive<f64> {
                match name { $(stringify!($n) => $lo..=$hi,)* _ => 0.0..=0.0 }
            }
        }
    };
}

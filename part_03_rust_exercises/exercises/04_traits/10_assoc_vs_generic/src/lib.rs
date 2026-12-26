// TODO: Define a new trait, `Power`, that has a method `power` that raises `self`
//  to the power of `n`.
//  The trait definition and its implementations should be enough to get
//  the tests to compile and pass.
//
// Recommendation: you may be tempted to write a generic implementation to handle
// all cases at once. However, this is fairly complicated and requires the use of
// additional crates (i.e. `num-traits`).
// Even then, it might be preferable to use a simple macro instead to avoid
// the complexity of a highly generic implementation. Check out the
// "Little book of Rust macros" (https://veykril.github.io/tlborm/) if you're
// interested in learning more about it.
// You don't have to though: it's perfectly okay to write three separate
// implementations manually. Venture further only if you're curious.

pub trait Power<RHS = Self> {
    type Output;

    fn power(self, rhs: RHS) -> Self::Output;
}

// -------------------- Implement 3 times separately for u16, u32 and &u32 -------------------- //

// impl Power<u16> for u32 { // RHS as u16
//     type Output = u32;
//     fn power(self, rhs: u16) -> u32 {
//         self.pow(rhs as u32) // cast to u32 first before powering
//     }
// }

// impl Power<u32> for u32 { // RHS as u32
//     type Output = u32;
//     fn power(self, rhs: u32) -> u32 {
//         self.pow(rhs) // keep as original
//     }
// }

// impl Power<&u32> for u32 { // RHS as &u32
//     type Output = u32;
//     fn power(self, rhs: &u32) -> u32 {
//         self.pow(*rhs) // deref to get u32
//     }
// }

// ------------------------------------------ Using macro ------------------------------------------ //

macro_rules! implement_power {
    ($lhs:ty, &$rhs:ty) => { // the &$rhs:ty to capture the &u32
        impl Power<&$rhs> for $lhs {
            type Output = $lhs;
            fn power(self, rhs: &$rhs) -> $lhs {
                self.pow(*rhs as $lhs) // deref then cast to Type of lhs
            }
        }
    };

    ($lhs:ty, $rhs:ty) => { // $lhs:ty means capturing the Type of the lhs
        impl Power<$rhs> for $lhs {
            type Output = $lhs;
            fn power(self, rhs: $rhs) -> $lhs {
                self.pow(rhs as $lhs) // cast to type of lhs
            }
        }
    };

    // NOTE: the branch &$rhs:ty must come first, then $rhs:ty
    // because arms are tried top to bottom, and $rhs:ty also matches &u32 (a reference is a type too)
}

implement_power!(u32, u16);
implement_power!(u32, u32);
implement_power!(u32, &u32);

// -------------------- Test -------------------- //

#[cfg(test)]
mod tests {
    use super::Power;

    #[test]
    fn test_power_u16() {
        let x: u32 = 2_u32.power(3u16);
        assert_eq!(x, 8);
    }

    #[test]
    fn test_power_u32() {
        let x: u32 = 2_u32.power(3u32);
        assert_eq!(x, 8);
    }

    #[test]
    fn test_power_ref_u32() {
        let x: u32 = 2_u32.power(&3u32);
        assert_eq!(x, 8);
    }
}

// -------------------- Original Problem -------------------- //
/*
// TODO: Define a new trait, `Power`, that has a method `power` that raises `self`
//  to the power of `n`.
//  The trait definition and its implementations should be enough to get
//  the tests to compile and pass.
//
// Recommendation: you may be tempted to write a generic implementation to handle
// all cases at once. However, this is fairly complicated and requires the use of
// additional crates (i.e. `num-traits`).
// Even then, it might be preferable to use a simple macro instead to avoid
// the complexity of a highly generic implementation. Check out the
// "Little book of Rust macros" (https://veykril.github.io/tlborm/) if you're
// interested in learning more about it.
// You don't have to though: it's perfectly okay to write three separate
// implementations manually. Venture further only if you're curious.
*/

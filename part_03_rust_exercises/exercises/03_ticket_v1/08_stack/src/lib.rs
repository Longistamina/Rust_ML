// TODO: based on what you learned in this section, replace `todo!()` with
//  the correct **stack size** for the respective type.
#[cfg(test)]
mod tests {
    use std::mem::size_of;

    #[test]
    fn u16_size() {
        assert_eq!(size_of::<u16>(), 2); // 2 bytes = 16 bits
    }

    #[test]
    fn i32_size() {
        assert_eq!(size_of::<i32>(), 4); // 4 bytes = 32 bits
    }

    #[test]
    fn bool_size() {
        assert_eq!(size_of::<bool>(), 1); // 1 byte = 2 bits
    }
}

// -------------------- Original Problem -------------------- //
/*
// TODO: based on what you learned in this section, replace `todo!()` with
//  the correct **stack size** for the respective type.
#[cfg(test)]
mod tests {
    use std::mem::size_of;

    #[test]
    fn u16_size() {
        assert_eq!(size_of::<u16>(), todo!());
    }

    #[test]
    fn i32_size() {
        assert_eq!(size_of::<i32>(), todo!());
    }

    #[test]
    fn bool_size() {
        assert_eq!(size_of::<bool>(), todo!());
    }
}
*/

pub trait F64Ext {
    fn rounded(self) -> i32;
}

impl F64Ext for f64 {
    fn rounded(self) -> i32 {
        self.round().to_string().parse().unwrap_or_default()
    }
}

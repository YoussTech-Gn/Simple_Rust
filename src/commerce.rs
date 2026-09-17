
    pub enum Status {
        Pending,
        Shipped(String),
        Cancelled(String),
    }

    pub struct Order {
        pub product: String,
        pub status: Status,
        pub phone: Option<String>,
    }

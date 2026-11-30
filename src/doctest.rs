pub mod val {
    use crate::{Database, migrate::config::Config, migration};

    #[migration::schema(M)]
    pub mod vN {
        pub struct Val {
            pub x: i64,
        }
    }
    pub use v0::*;

    #[cfg_attr(false, mutants::skip)]
    pub fn get_txn(f: impl Send + FnOnce(&mut crate::Transaction<M>)) {
        Database::new(Config::open_in_memory()).transaction_mut_ok(f)
    }
}

pub mod chinook {
    use crate::{Database, Transaction, migrate::config::Config, migration};

    #[migration::schema(Chinook)]
    pub mod vN {
        use crate::TableRow;

        pub struct Album {
            pub title: String,
            #[index]
            pub artist: TableRow<Artist>,
        }
        pub struct Artist {
            #[unique]
            pub name: String,
        }
        pub struct Customer {
            pub first_name: String,
            pub last_name: String,
            pub city: String,
            pub country: String,
            #[unique]
            pub email: String,
        }
        pub struct Genre {
            #[unique]
            pub name: String,
        }
        pub struct Invoice {
            #[index]
            pub customer: TableRow<Customer>,
            pub total: f64,
        }
        pub struct InvoiceLine {
            pub invoice: TableRow<Invoice>,
            pub track: TableRow<Track>,
            pub unit_price: f64,
            pub quantity: i64,
        }
        pub struct Track {
            pub name: String,
            #[index]
            pub album: TableRow<Album>,
            #[index]
            pub genre: TableRow<Genre>,
            pub composer: Option<String>,
            pub milliseconds: i64,
            pub bytes: i64,
            pub unit_price: f64,
        }
    }
    pub use v0::*;

    #[cfg_attr(false, mutants::skip)]
    pub fn get_txn(f: impl Send + FnOnce(&'static Transaction<Chinook>)) {
        Database::new(Config::open_in_memory()).transaction(f)
    }
}

pub mod user {
    use crate::{Database, Transaction, migrate::config::Config, migration};

    #[migration::schema(Empty)]
    pub mod vN {
        pub struct User {
            #[unique]
            pub name: String,
        }
    }
    pub use v0::*;

    #[cfg_attr(false, mutants::skip)]
    pub fn get_txn(f: impl Send + FnOnce(&'static mut Transaction<Empty>)) {
        let db = Database::new(Config::open_in_memory());
        db.transaction_mut_ok(|txn| {
            txn.insert(User {
                name: "Alice".to_owned(),
            })
            .unwrap();
            f(txn)
        })
    }
}

pub mod account {
    use crate::migration;

    #[migration::schema(MySchema)]
    pub mod vN {
        pub struct User {
            pub name: String,
            #[unique]
            pub email: String,
            pub score: i64,
        }
    }
    pub use v0::*;
}

use rust_query::{
    Database,
    migration::{Config, schema},
};

use crate::v0::{Item, Schema};

#[schema(Schema)]
pub mod vN {
    pub struct Item {
        #[index]
        pub optional: Option<i64>,
    }
}

#[test]
fn test() {
    let db = Database::<Schema>::new(Config::open_in_memory());
    db.transaction_mut_ok(|txn| {
        txn.insert_ok(Item { optional: None });
        txn.insert_ok(Item { optional: Some(1) });

        assert_eq!(txn.lazy_iter(Item.optional(None::<i64>)).count(), 1);
        assert_eq!(txn.lazy_iter(Item.optional(Some(1))).count(), 1);
        assert_eq!(txn.lazy_iter(Item.optional(Some(2))).count(), 0);
    });
}
